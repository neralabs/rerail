//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cd86a9471946ccf(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = id8df326d953993b2(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wave_map_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cdcfd5b00bf805d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = id8df326d953993b2(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = i66e97e4abdc83e73(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `choice_const`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d1adebf2919b2fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: i64) {
	let mut v3: R<1>;
	let mut v17: u64;
	v3 = k;
	v17 = (fp as u64).wrapping_add(2560);
	(((v17.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v17.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v17.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v17.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `wave_join_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d22fac1c8bbd867(cx: Cx) {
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
	ieeaae947d697a638(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_join_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d4116db1ecf90bb(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = id8df326d953993b2(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = i66e97e4abdc83e73(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d4f6c3549a7980e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d8b60a8a361cf53(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<1>;
	v3 = k;
	v17 = add64(a2, splat64(220u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v18); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = ia4e0d2f3ca153a14(cx, fp.wrapping_add(25088), v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(232u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = i1937e07db1d0b193(cx, fp.wrapping_add(25088), v3, v32, v33, v22, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
			v37 = i7fed760ccd6e7ad1(cx, fp.wrapping_add(25088), v3, 0u64, splat(0u32 as u32), v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<1, 2>(shr64(v36, (32u64 as u32) % 64));
			v45 = i0e0916cb3a066627(cx, fp.wrapping_add(25088), v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<1, 2>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 1])))); let xs = words1(v46); let ys = [0; 8]; let b = bits(&v49); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<1, 2>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(4u64 as u64))); let xs = words1(v68); let ys = [0; 8]; let b = bits(&v71); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d92d17e372f0584(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v46: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v115: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u64;
	let mut v151: R<2>;
	let mut v195: R<1>;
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
				v54 = mul_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
				v55 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v52, v54, 4u32);
				v56 = lo::<1, 2>(v55);
				v58 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v52, add_r(v54, splat(4u32 as u32)), 4u32);
				v59 = lo::<1, 2>(v58);
				v64 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v67 = sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v64, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v54);
				v69 = clt_r(splat(4u32 as u32), v67);
				v70 = bic_r(v5, v69);
				v71 = bsl_r(v70, v67, splat(4u32 as u32));
				v73 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v75 = ceq_r(v73, splat(0u32 as u32));
				v76 = bic_r(v5, v75);
				v77 = any(&v76);
				if v77 {
					v85 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v73, splat(1u32 as u32))));
					v87 = clt_r(v85, v59);
					v88 = bic_r(v76, v87);
					v90 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v76, a0, v46, bsl_r(v88, v59, v85), 2u32);
					v92 = bsl_r(v76, (lo::<1, 2>(v90)), splat(0u32 as u32));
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
			v102 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v46, bsl_r(v100, v59, v97), 2u32);
			v103 = lo::<1, 2>(v102);
			v105 = add_r(v56, mul_r(splat(2u32 as u32), v71));
			v108 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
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
							v164 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v155, a0, v46, bsl_r(v162, v59, v159), 8u32);
							v165 = orr_r(v164, splat64(9259542123273814144u64 as u64));
							v168 = sub64(v165, and_r(v108, splat64(((!9259542123273814144u64)) as u64)));
							v170 = and_r(mvn_r(v164), v108);
							v172 = mvn_r(eor_r(v164, v108));
							v176 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v170, and_r(v172, mvn_r(v168))));
							v177 = sub_r(v103, v111);
							v179 = cge_r(v177, splat(8u32 as u32));
							v180 = bic_r(v155, v179);
							v188 = bsl_w(v180, and_r(v176, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v177), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v176);
							v189 = { let w0 = l64(v188); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v192 = bsl_r(v155, add_r(v112, (lo::<1, 2>(v189))), v112);
							if v156 {
								v195 = add_r(v111, splat(8u32 as u32));
								(v110, v111, v112) = (v155, v195, v192);
								continue 'l7;
							} else {
								v115 = v192;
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
				v124 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-(((v122 as u32) % 32) as i32))))), splat(15u32 as u32));
				v127 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v71, splat(1u32 as u32))));
				v129 = clt_r(v127, v59);
				v130 = bic_r(v5, v129);
				v132 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v46, bsl_r(v130, v59, v127), 2u32);
				v134 = add_r(v105, (lo::<1, 2>(v132)));
				v136 = add_r(v134, mul_r(v115, v124));
				v138 = clt_r(v136, v59);
				v139 = bic_r(v5, v138);
				v141 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v46, bsl_r(v139, v59, v136), 8u32);
				v143 = cge_r(v124, splat(8u32 as u32));
				v144 = bic_r(v5, v143);
				v145 = (!0u64);
				v151 = and_r(v141, bsl_w(v144, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v124, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v145 as u64)));
				v81 = v151;
				break 'b5;
			}
		} else {
			v79 = ibaf4023f3acc3e70(cx, fp.wrapping_add(0), v5, v24, v28, v33, a3, a4);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5de3ee91cc82606d(cx: Cx) {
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
	if88ae92897afa7c6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5de40be6cc891f42(cx: Cx) {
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
	i5d4116db1ecf90bb(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_group_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e1da99c3bdc8d3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v248: u64;
	let mut v38: R<2>;
	let mut v249: u64;
	let mut v40: R<2>;
	let mut v250: u64;
	let mut v42: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v60: R<1>;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v246: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v113: R<1>;
	let mut v114: u32;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v221: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v118: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v196: R<2>;
	let mut v251: u64;
	let mut v198: R<2>;
	let mut v253: u64;
	let mut v200: R<2>;
	let mut v252: u64;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: u32;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = i6e5e1c132d15774a(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v19 = id8499de857029a3e(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, splat64(1u64.wrapping_shl(((a2 as u64)) as u32) as u64));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla((fp as u64).wrapping_add(11264), 4);
								v248 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v22, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v38 = fla((fp as u64).wrapping_add(11520), 4);
								v249 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v22, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v40 = fla((fp as u64).wrapping_add(11776), 4);
								v250 = (fp as u64).wrapping_add(11776);
								{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v22, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v42 = (v32 == a2);
								if v42 {
									v60 = splat(if v42 { u32::MAX } else { 0 });
									break 'b16;
								} else {
									v54 = (v32 as u64);
									v58 = bsl_r(v22, ne64(and_r(shr64(a3, (v54 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if v42 { u32::MAX } else { 0 }));
									v60 = v58;
									break 'b16;
								}
							}
							'b20: {
								v61 = v60;
								v62 = bic_r(v22, v61);
								v63 = any(&v62);
								if v63 {
									v65 = i1b264141923bd7b2(cx, fp.wrapping_add(14848), v62, a0, a1, v32);
									v67 = bsl_r(v62, ceq_r(v65, R([vdupq_n_u32(0); 1])), v60);
									v70 = v67;
									break 'b20;
								} else {
									v70 = v60;
									break 'b20;
								}
							}
							'b23: {
								v71 = v70;
								v72 = bic_r(v22, v71);
								v73 = any(&v72);
								if v73 {
									v75 = id8499de857029a3e(cx, fp.wrapping_add(14848), v72, a0, a1, v32);
									v76 = bsl_r(v72, v75, v70);
									v79 = v76;
									break 'b23;
								} else {
									v79 = v70;
									break 'b23;
								}
							}
							'b26: {
								v80 = v79;
								v81 = bic_r(v22, v80);
								v82 = any(&v81);
								if v82 {
									v84 = i5b4f51fedabac604(cx, fp.wrapping_add(14848), v81, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v248, v249);
									v86 = bsl_r(v81, ceq_r(v84, splat(4294967295u32 as u32)), v79);
									v89 = v86;
									break 'b26;
								} else {
									v89 = v79;
									break 'b26;
								}
							}
							'b31: {
								v90 = v89;
								v91 = and_r(v22, v90);
								v92 = bic_r(v22, v91);
								v93 = bic_r(v92, v21);
								v94 = any(&v93);
								if v94 {
									v96 = iff23712d875b90dd(cx, fp.wrapping_add(14848), v93, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v250);
									v97 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r))));
									v99 = ceq_r(v97, splat(0u32 as u32));
									v100 = and_r(v93, v99);
									v101 = orr_r(v91, v100);
									v102 = bic_r(v93, v101);
									v103 = bic_r(v102, v21);
									v104 = any(&v103);
									if v104 {
										(v113, v114, v115) = (v103, 0u32, splat(0u32 as u32));
										'l32: loop {
											'b41: {
												v116 = any(&v113);
												if v116 {
													v128 = clt_r(splat(v114 as u32), v18);
													v129 = and_r(v113, v128);
													v130 = any(&v129);
													if v130 {
														'b48: {
															v133 = fla((fp as u64).wrapping_add(12544), 8);
															{ let o = ld64n((fp as u64).wrapping_add(12544) as u64); st64n((fp as u64).wrapping_add(12544) as u64, bsl_w(v129, splat64((0i64 as i64) as u64), o)); }
															v135 = i011b73e4a91fd558(cx, fp.wrapping_add(14848), v129, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v114, v133);
															v136 = ceq_r(v135, splat(1u32 as u32));
															v137 = v136;
															v138 = and_r(v129, v137);
															v139 = any(&v138);
															if v139 {
																v142 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v143 = iddae85ba8279b4a6(cx, fp.wrapping_add(14848), v138, a0, a1, v142, a3);
																v145 = bsl_r(v138, ceq_r(v143, R([vdupq_n_u32(0); 1])), v136);
																v148 = v145;
																break 'b48;
															} else {
																v148 = v136;
																break 'b48;
															}
														}
														'b55: {
															v149 = v148;
															v150 = and_r(v129, v149);
															v151 = any(&v150);
															if v151 {
																v153 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v154 = i5fa90b5ac85d19e5(cx, fp.wrapping_add(14848), v150, a0, a1, v32, v153);
																v156 = bsl_r(v150, ceq_r(v154, R([vdupq_n_u32(0); 1])), v148);
																v159 = v156;
																break 'b55;
															} else {
																v159 = v148;
																break 'b55;
															}
														}
														v160 = v159;
														v161 = and_r(v129, v160);
														v162 = bsl_r(v161, splat(1u32 as u32), v115);
														v163 = bic_r(v129, v21);
														v164 = any(&v163);
														if v164 {
															v166 = v114.wrapping_add(1u32);
															(v113, v114, v115) = (v163, v166, v162);
															continue 'l32;
														} else {
															v118 = v162;
															break 'b41;
														}
													} else {
														v118 = v115;
														break 'b41;
													}
												} else {
													v118 = v115;
													break 'b41;
												}
											}
											v120 = cne_r(v118, splat(0u32 as u32));
											v121 = and_r(v103, v120);
											v122 = orr_r(v101, v121);
											v123 = bic_r(v103, v122);
											v124 = bic_r(v123, v21);
											v125 = any(&v124);
											if v125 {
												v169 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r))));
												v171 = cne_r(v169, splat(4294967295u32 as u32));
												v172 = and_r(v124, v171);
												v173 = bic_r(v124, v171);
												v174 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r))));
												v175 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r))));
												v176 = bsl_r(v173, v175, v174);
												v178 = ceq_r(v176, splat(4294967295u32 as u32));
												v179 = and_r(v124, v178);
												v180 = orr_r(v122, v179);
												v181 = bic_r(v124, v180);
												v182 = bic_r(v181, v21);
												v183 = any(&v182);
												if v183 {
													v186 = iff23712d875b90dd(cx, fp.wrapping_add(14848), v182, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v250);
													v188 = ceq_r(v186, splat(0u32 as u32));
													v189 = and_r(v182, v188);
													v190 = orr_r(v180, v189);
													v191 = bic_r(v182, v190);
													v192 = bic_r(v191, v21);
													v193 = any(&v192);
													if v193 {
														v196 = fla((fp as u64).wrapping_add(12800), 4);
														v251 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v192, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v198 = fla((fp as u64).wrapping_add(13056), 4);
														v253 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v192, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v200 = fla((fp as u64).wrapping_add(13312), 4);
														v252 = (fp as u64).wrapping_add(13312);
														{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v192, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v192, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
														v202 = i6e5e1c132d15774a(cx, fp.wrapping_add(14848), v192, a0, a1, v32);
														v203 = i8841965ccc990e68(cx, fp.wrapping_add(14848), v192, v202, v186, v251);
														v204 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r))));
														v205 = i3425470ae91f811e(cx, fp.wrapping_add(14848), v192, splat64(a0 as u64), v176, v203, v204, v252);
														v206 = i6a930554ba8a5950(cx, fp.wrapping_add(14848), v192, a0, v176, 0u64, 0u32);
														v207 = i23a7bbb1ea70b2a3(cx, fp.wrapping_add(14848), v192, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v176, v186, v206, v253);
														v209 = lt64(v207, v33);
														v210 = and_r(v192, v209);
														v211 = bsl_w(v210, v207, v33);
														v212 = add64(v34, v205);
														v214 = lt64(v212, v34);
														v215 = bic_r(v192, v214);
														v217 = bsl_w(v192, bsl_w(v215, v212, splat64(18446744073709551615u64 as u64)), v34);
														v218 = bsl_r(v192, splat(1u32 as u32), v35);
														(v107, v108, v109) = (v211, v217, v218);
														break 'b31;
													} else {
														(v107, v108, v109) = (v33, v34, v35);
														break 'b31;
													}
												} else {
													(v107, v108, v109) = (v33, v34, v35);
													break 'b31;
												}
											} else {
												(v107, v108, v109) = (v33, v34, v35);
												break 'b31;
											}
										}
									} else {
										(v107, v108, v109) = (v33, v34, v35);
										break 'b31;
									}
								} else {
									(v107, v108, v109) = (v33, v34, v35);
									break 'b31;
								}
							}
							if v23 {
								v221 = v32.wrapping_add(1u32);
								if v23 {
									if ((v221 < v17)) {
										(v32, v33, v34, v35) = (v221, v107, v108, v109);
										continue 'l9;
									} else {
										(v44, v45, v46) = (v109, v107, v108);
										break 'b8;
									}
								} else {
									(v44, v45, v46) = (v109, v107, v108);
									break 'b8;
								}
							} else {
								(v44, v45, v46) = (v109, v107, v108);
								break 'b8;
							}
						}
					} else {
						(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v230 = cne_r(v44, splat(0u32 as u32));
					v231 = and_r(v22, v230);
					v232 = bic_r(v22, v230);
					v233 = any(&v231);
					if v233 {
						v236 = i83e385296a72f8ab(cx, fp.wrapping_add(14848), v231, v46, 65536u64);
						v237 = add64(v45, v236);
						v239 = lt64(v237, v45);
						v240 = bic_r(v231, v239);
						v241 = bsl_w(v240, v237, splat64(18446744073709551615u64 as u64));
						v244 = v241;
						break 'b17;
					} else {
						v244 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v246 = bsl_w(v22, bsl_w(v232, splat64(18446744073709551615u64 as u64), v244), splat64(18446744073709551615u64 as u64));
				v30 = v246;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e350d6714fbcb56(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (fp as u64).wrapping_add(3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					id4078b907252201d(cx, fp.wrapping_add(3072), v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					id4078b907252201d(cx, fp.wrapping_add(3072), v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						id4078b907252201d(cx, fp.wrapping_add(3072), v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						id4078b907252201d(cx, fp.wrapping_add(3072), v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						id4078b907252201d(cx, fp.wrapping_add(3072), v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						id4078b907252201d(cx, fp.wrapping_add(3072), v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i325cc0618e540c10(cx, fp.wrapping_add(4608), v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ecbf4afd31ac423(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ibe78dd4dfd13c9a5(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i8a892e6e8e711046(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5edf2be0f7e3db98(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = icf5578f9fe48a0ad(cx, fp.wrapping_add(2048), v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = ia5e13871d112bfa4(cx, fp.wrapping_add(0), v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f073065c204a7db(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ldg_u32_o((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ldg_u32_o((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ldg_u32_o((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = i22209de595ed0998(cx, fp.wrapping_add(11264), v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = i22209de595ed0998(cx, fp.wrapping_add(11264), v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, splat(a3 as u32)), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `row_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f680cecf3c2987d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v26: R<1>;
	let mut v46: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32_o(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(splat(v19 as u32), v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i807e0ae184dc55f4(cx, fp.wrapping_add(11264), v31, a1, a2, splat(v19 as u32));
					v36 = i514503664c38752b(cx, fp.wrapping_add(11264), v31, a0, a3, splat(v19 as u32));
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v19.wrapping_add(1u32);
						(v18, v19, v20, v21) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f904caf982d3e3f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `po_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fa90b5ac85d19e5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v11: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v22: R<1>;
	let mut v48: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	v12 = i6e5e1c132d15774a(cx, fp.wrapping_add(10752), v3, a0, a1, a2);
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((fp as u64).wrapping_add(9984), 8);
					{ let o = ld64n((fp as u64).wrapping_add(9984) as u64); st64n((fp as u64).wrapping_add(9984) as u64, bsl_w(v27, splat64((0i64 as i64) as u64), o)); }
					v33 = i011b73e4a91fd558(cx, fp.wrapping_add(10752), v27, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v15, v31);
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = ld64n((fp as u64).wrapping_add(9984) as u64);
					v40 = and_r(v34, eq64(v37, a3));
					v41 = and_r(v27, v40);
					v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v16);
					v43 = orr_r(v17, v41);
					v44 = bic_r(v27, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v20, v21) = (v43, v42);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fa95d506b5b21c7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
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
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: R<1>;
	let mut v159: u32;
	let mut v163: R<1>;
	let mut v165: R<2>;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(25088), v11);
	v60 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v11, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v11, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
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
			v105 = and_r(v11, v104);
			v106 = bic_r(v11, v105);
			v107 = any(&v106);
			if v107 {
				v110 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v111 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v106, v57, v110);
				v113 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v114 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v106, v57, v113);
				v115 = v71.wrapping_add(20u64);
				v116 = (((v115 as u64)) as *const u32).read_unaligned();
				v117 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v106, v57, v116);
				v118 = (((v74 as u64)) as *const u32).read_unaligned();
				v119 = i7c474adf47cf33d5(cx, fp.wrapping_add(25088), v106, splat64(v111 as u64), v117, splat64(v114 as u64), v97, v118, 3u32);
				v121 = ceq_r(v119, splat(4294967295u32 as u32));
				v122 = and_r(v106, v121);
				v123 = orr_r(v105, v122);
				v124 = bic_r(v106, v123);
				v125 = any(&v124);
				if v125 {
					v128 = (fp as u64).wrapping_add(20736);
					v129 = v71.wrapping_add(24u64);
					v130 = (((v129 as u64)) as *const u32).read_unaligned();
					v131 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v130);
					v133 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v134 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v133);
					v136 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v138 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v140 = (((v71.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
					v141 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v140);
					v142 = (fp as u64).wrapping_add(22528);
					i6ae44a80434143d0(cx, fp.wrapping_add(25088), v124, v71, v131, v134, 8u32, v136, v138, v141);
					v144 = (fp as u64).wrapping_add(28672);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 56);
					core::ptr::copy((v142 as u64) as *const u8, (v128 as u64) as *mut u8, 56);
					v148 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v149 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v148);
					v151 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v152 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v151);
					v153 = (((v115 as u64)) as *const u32).read_unaligned();
					v154 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v153);
					v155 = (((v129 as u64)) as *const u32).read_unaligned();
					v156 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v57, v155);
					v157 = i7ced0cbebf8a6051(cx, fp.wrapping_add(25088), v124, v57, v111, v149, v152, v154, v156, v128, v114, v97, v119, 3u32);
					v159 = (((v114.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v97), splat(3u32 as u32))));
					v165 = add64(splat64(v114 as u64), cat_w(v163, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((v114 as u64))) as *mut u8, v163, 1, v124, orr_r(splat(805306368u32 as u32), v157));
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

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i600bb9e55d85615f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v25: u32;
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
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = i64f98241c5359661(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v19 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<1, 2>(v17);
		v25 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v25)) as u32), v20);
		v29 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5632), v2, a0, v19, v28, 1u32);
		v30 = lo::<1, 2>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5632), v2, a0, v19, sub_r(v28, v37), 1u32);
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
					v68 = (words1(v38)[first(&v67) & 7] as u32);
					v69 = i75292d8800a24250(cx, fp.wrapping_add(3584), v67, a0, a1, a2, 4u32, v68);
					v70 = bsl_r(v67, splat(v69 as u32), v60);
					v71 = bic_r(v58, v67);
					(v58, v59, v60) = (v71, v67, v70);
					continue 'l3;
				} else {
					v73 = bsl_r(v44, v60, v41);
					v49 = v73;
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

/// `ungiven_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60225b90aa45ea92(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: u32;
	let mut v46: R<1>;
	let mut v50: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v57: u64;
	let mut v63: i32;
	let mut v64: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v101: R<1>;
	let mut v88: u32;
	let mut v103: u32;
	let mut v112: u32;
	let mut v114: u64;
	let mut v115: R<1>;
	let mut v119: R<2>;
	let mut v120: i32;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v129: u32;
	'b3: {
		v4 = k;
		v18 = ic71a5fbcc59c987a(cx, fp.wrapping_add(17920), v4, a0, a1, a2);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			v24 = fla((fp as u64).wrapping_add(14592), 80);
			id0c556777846919c(cx, fp.wrapping_add(17920), v21, a0, v18);
			v26 = fla((fp as u64).wrapping_add(26624), 80);
			cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v21, 80);
			v28 = i81d5af49652fed98(cx, fp.wrapping_add(17920), v21, splat64(a0 as u64), splat(a1 as u32), v18, v24, a2);
			v29 = bsl_r(v21, v28, v19);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v19;
			break 'b3;
		}
	}
	'b8: {
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 1]));
		v35 = and_r(v4, v34);
		v36 = bic_r(v4, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v42 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v40 < v42)) {
					v50 = v40;
					break 'b9;
				} else {
					v50 = v42;
					break 'b9;
				}
			}
			'b14: {
				if v37 {
					if ((0u32 < v50)) {
						(v52, v53, v54, v55) = (v36, 0u32, splat(0u32 as u32), v35);
						'l15: loop {
							'b22: {
								v57 = (((base_on(&v52, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v63 = (((base_on(&v52, (a3.wrapping_add(((v57.wrapping_add(((4u32.wrapping_mul(v53) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v64 = (v63 > (0i64 as i32));
								if v64 {
									v76 = ic0b25a97983a61b2(cx, fp.wrapping_add(8192), v52, a0, a1, a2, a3, v53, a4);
									v77 = bsl_r(v52, v76, splat(if v64 { u32::MAX } else { 0 }));
									v80 = v77;
									break 'b22;
								} else {
									v80 = splat(if v64 { u32::MAX } else { 0 });
									break 'b22;
								}
							}
							v81 = v80;
							v82 = and_r(v52, v81);
							v83 = bsl_r(v82, splat(0u32 as u32), v54);
							v84 = orr_r(v55, v82);
							v85 = bic_r(v52, v84);
							v86 = any(&v85);
							if v86 {
								v88 = v53.wrapping_add(1u32);
								if v86 {
									if ((v88 < v50)) {
										(v52, v53, v54, v55) = (v85, v88, v83, v84);
										continue 'l15;
									} else {
										(v66, v67) = (v84, v83);
										break 'b14;
									}
								} else {
									(v66, v67) = (v84, v83);
									break 'b14;
								}
							} else {
								(v66, v67) = (v84, v83);
								break 'b14;
							}
						}
					} else {
						(v66, v67) = (v35, splat(0u32 as u32));
						break 'b14;
					}
				} else {
					(v66, v67) = (v35, splat(0u32 as u32));
					break 'b14;
				}
			}
			v68 = bic_r(v36, v66);
			v69 = any(&v68);
			if v69 {
				'b25: {
					if ((a5 != 0u64)) {
						'b30: {
							if v69 {
								if ((0u32 < a4)) {
									v103 = 0u32;
									'l33: loop {
										v104 = ic71a5fbcc59c987a(cx, fp.wrapping_add(17920), v68, a0, a1, a2);
										v105 = fla((fp as u64).wrapping_add(14592), 80);
										id0c556777846919c(cx, fp.wrapping_add(17920), v68, a0, v104);
										v107 = fla((fp as u64).wrapping_add(26624), 80);
										cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v68, 80);
										v109 = i807e0ae184dc55f4(cx, fp.wrapping_add(17920), v68, v105, a2, splat(v103 as u32));
										i4b3e2dc016be659d(cx, fp.wrapping_add(8192), v68, a5, a6, v103, v109);
										if v69 {
											v129 = v103.wrapping_add(1u32);
											if v69 {
												if ((v129 < a4)) {
													v103 = v129;
													continue 'l33;
												} else {
													break 'b30;
												}
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									}
								} else {
									break 'b30;
								}
							} else {
								break 'b30;
							}
						}
						v112 = ((-1i64 as i32) as u32);
						v114 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v115 = mul_r(splat(4u32 as u32), a6);
						v119 = add64(splat64(a5 as u64), add64(splat64(v114 as u64), cat_w(v115, R([vdupq_n_u32(0); 1]))));
						v120 = (v112 as i32);
						stg_u32_o((0u64.wrapping_add((v114 as u64)).wrapping_add((a5 as u64))) as *mut u8, v115, 1, v68, splat(v120 as u32));
						i11e8c0eae021cfad(cx, fp.wrapping_add(9728), v68, a5, a6, v120);
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v101 = bsl_r(v68, splat(1u32 as u32), v67);
				v46 = v101;
				break 'b8;
			} else {
				v46 = v67;
				break 'b8;
			}
		} else {
			v46 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v46;
}

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i606017b647c4ca8d(cx: Cx) {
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
	i99b27fd593b380e9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i609097d932781f3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v7: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: u64;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	'b3: {
		v7 = k;
		v51 = fla((fp as u64).wrapping_add(17664), 216);
		v52 = (l64(a1)[first(&v7) & 7] as u64);
		v54 = eq64(a1, splat64(v52 as u64));
		v55 = bic_r(v7, v54);
		v56 = any(&v55);
		if v56 {
			i538abe46fb2bd718(cx, fp.wrapping_add(29696), v7, a1);
			v59 = fla((fp as u64).wrapping_add(45568), 216);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(45568), &v7, 216);
			break 'b3;
		} else {
			i51982775fbd0472d(cx, fp.wrapping_add(29696), v7, v52);
			v63 = (fp as u64).wrapping_add(45568);
			cpy(at((fp as u64).wrapping_add(17664), iota(0), 216), [(v63 as u64); 8], &v7, 216);
			break 'b3;
		}
	}
	v67 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(0u64)) as *const u8, iota(0), 216);
	v69 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(8u64)) as *const u8, iota(0), 216);
	v71 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(12u64)) as *const u8, iota(0), 216);
	v73 = lda_u32(add64(a1, splat64(212u64 as u64)), v7);
	v75 = mul_r(add_r(v67, v69), a2);
	v76 = (!63u32);
	v78 = ((383u32 & v76)).wrapping_add(4194304u32);
	v81 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(sub_r(add_r(v73, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v85 = and_r(add_r(add_r(splat(v78 as u32), mul_r(splat(8u32 as u32), v73)), splat(63u32 as u32)), splat(v76 as u32));
	v90 = and_r(add_r(add_r(v85, mul_r(splat(8u32 as u32), add_r(v81, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v97 = and_r(add_r(add_r(v90, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v73.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v76 as u32));
	v101 = and_r(add_r(add_r(v97, mul_r(splat(8u32 as u32), v75)), splat(63u32 as u32)), splat(v76 as u32));
	v102 = mul_r(splat(4u32 as u32), v75);
	v105 = and_r(add_r(add_r(v101, v102), splat(63u32 as u32)), splat(v76 as u32));
	v108 = and_r(add_r(add_r(v105, v102), splat(63u32 as u32)), splat(v76 as u32));
	v109 = add64(a1, splat64(184u64 as u64));
	v110 = lda_u64(v109, v7);
	v112 = lda_u32_o(add64(v110, splat64(0u64 as u64)), v7);
	v113 = lda_u64(v109, v7);
	v115 = lda_u32_o(add64(v113, splat64(12u64 as u64)), v7);
	v116 = add_r(a2, splat(128u32 as u32));
	v118 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(sub_r(v116, splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	v119 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v116.0[r], vdupq_n_s32(-7))));
	v121 = ceq_r(v115, splat(2u32 as u32));
	v122 = bic_r(v7, v121);
	v126 = bsl_r(v122, splat(1u32 as u32), R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
	v128 = ceq_r(v115, splat(0u32 as u32));
	v129 = bic_r(v7, v128);
	v132 = bsl_r(v129, add_r(v112, mul_r(splat(2u32 as u32), v69)), splat(0u32 as u32));
	v134 = mul_r(mul_r(splat(2u32 as u32), v112), v126);
	v135 = mul_r(splat(4u32 as u32), v112);
	v138 = bsl_r(v122, add_r(v135, mul_r(splat(6u32 as u32), v71)), v134);
	v143 = and_r(add_r(add_r(v108, mul_r(mul_r(splat(384u32 as u32), v132), v118)), splat(63u32 as u32)), splat(v76 as u32));
	v148 = and_r(add_r(add_r(v143, mul_r(mul_r(splat(768u32 as u32), v132), v126)), splat(63u32 as u32)), splat(v76 as u32));
	v153 = and_r(add_r(add_r(v148, mul_r(mul_r(splat(128u32 as u32), v71), v119)), splat(63u32 as u32)), splat(v76 as u32));
	v157 = and_r(add_r(add_r(v153, mul_r(splat(256u32 as u32), v71)), splat(63u32 as u32)), splat(v76 as u32));
	v158 = mul_r(splat(4u32 as u32), v69);
	v163 = and_r(add_r(add_r(v157, mul_r(v158, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v168 = and_r(add_r(add_r(v163, mul_r(mul_r(splat(8u32 as u32), v69), a2)), splat(63u32 as u32)), splat(v76 as u32));
	v169 = add_r(v168, splat(64u32 as u32));
	v173 = and_r(add_r(add_r(v169, mul_r(splat(32u32 as u32), v138)), splat(63u32 as u32)), splat(v76 as u32));
	v174 = fla((fp as u64).wrapping_add(26112), 104);
	stj_u64(v7, a0, |j| (((fp as u64).wrapping_add(26112).wrapping_add(0u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v78 as u32), |j| (((fp as u64).wrapping_add(26112).wrapping_add(8u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v85, |j| (((fp as u64).wrapping_add(26112).wrapping_add(12u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v90, |j| (((fp as u64).wrapping_add(26112).wrapping_add(16u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v97, |j| (((fp as u64).wrapping_add(26112).wrapping_add(20u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v101, |j| (((fp as u64).wrapping_add(26112).wrapping_add(24u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v105, |j| (((fp as u64).wrapping_add(26112).wrapping_add(28u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v173, |j| (((fp as u64).wrapping_add(26112).wrapping_add(32u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v108, |j| (((fp as u64).wrapping_add(26112).wrapping_add(36u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v143, |j| (((fp as u64).wrapping_add(26112).wrapping_add(40u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v148, |j| (((fp as u64).wrapping_add(26112).wrapping_add(44u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v153, |j| (((fp as u64).wrapping_add(26112).wrapping_add(48u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v157, |j| (((fp as u64).wrapping_add(26112).wrapping_add(52u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v163, |j| (((fp as u64).wrapping_add(26112).wrapping_add(56u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v168, |j| (((fp as u64).wrapping_add(26112).wrapping_add(60u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, a2, |j| (((fp as u64).wrapping_add(26112).wrapping_add(64u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v112, |j| (((fp as u64).wrapping_add(26112).wrapping_add(68u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v115, |j| (((fp as u64).wrapping_add(26112).wrapping_add(72u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v71, |j| (((fp as u64).wrapping_add(26112).wrapping_add(76u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v69, |j| (((fp as u64).wrapping_add(26112).wrapping_add(80u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v67, |j| (((fp as u64).wrapping_add(26112).wrapping_add(84u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v118, |j| (((fp as u64).wrapping_add(26112).wrapping_add(88u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v119, |j| (((fp as u64).wrapping_add(26112).wrapping_add(92u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v126, |j| (((fp as u64).wrapping_add(26112).wrapping_add(96u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v132, |j| (((fp as u64).wrapping_add(26112).wrapping_add(100u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	return ;
}

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60950d29d995e9b1(cx: Cx) {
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
	i4f31853abf59a39a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_run_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61667ed595ef8ed2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v99: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v71: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v72: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	'b5: {
		v0 = k;
		v12 = add64(a0, splat64(208u64 as u64));
		v13 = fla((fp as u64).wrapping_add(11776), 56);
		cpy(at((fp as u64).wrapping_add(11776), iota(0), 56), l64(v12), &v0, 56);
		v15 = fla((fp as u64).wrapping_add(11828), 56);
		v16 = ld_u32(((fp as u64).wrapping_add(11828)) as *const u8, iota(0), 56);
		v17 = ceq_r(v16, splat(2u32 as u32));
		v18 = v17;
		v19 = and_r(v0, v18);
		v20 = fla((fp as u64).wrapping_add(11820), 56);
		v21 = ld_u32(((fp as u64).wrapping_add(11820)) as *const u8, iota(0), 56);
		v23 = and_r(v17, ceq_r(v21, splat(1u32 as u32)));
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = fla((fp as u64).wrapping_add(11816), 56);
		v27 = ld_u32(((fp as u64).wrapping_add(11816)) as *const u8, iota(0), 56);
		v30 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
		v31 = and_r(v0, v30);
		v32 = bic_r(v0, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((fp as u64).wrapping_add(9728), 4);
			v99 = (fp as u64).wrapping_add(9728);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v32, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v37 = ib47b624077750185(cx, fp.wrapping_add(11776), v32, a0, a1, a2, v99);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v32, v39);
			v41 = orr_r(v31, v40);
			v42 = bic_r(v32, v41);
			v43 = any(&v42);
			if v43 {
				v48 = fla((fp as u64).wrapping_add(17408), 56);
				cpy(at((fp as u64).wrapping_add(17408), iota(0), 56), l64(v12), &v42, 56);
				v50 = ld_u64(((fp as u64).wrapping_add(17408)) as *const u8, iota(0), 56);
				v51 = fla((fp as u64).wrapping_add(17440), 56);
				v52 = ld_u32(((fp as u64).wrapping_add(17440)) as *const u8, iota(0), 56);
				v57 = lda_u32_o(add64(v50, mul64(cat_w(add_r(v52, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v42);
				v58 = i53d719770e619f85(cx, fp.wrapping_add(19968), v42, a0, v57);
				v59 = add64(a0, splat64(224u64 as u64));
				v60 = lda_u64(v59, v42);
				v63 = lda_u32_o(add64(v60, cat_w(v37, R([vdupq_n_u32(0); 1]))), v42);
				(v66, v67, v68) = (v42, v63, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v69 = any(&v66);
						if v69 {
							v75 = cne_r(v67, splat(0u32 as u32));
							v76 = and_r(v66, v75);
							v77 = any(&v76);
							if v77 {
								v80 = sub_r(v67, splat(1u32 as u32));
								v81 = iad75d749889dfb69(cx, fp.wrapping_add(11776), v76, a0, a1, v58, v80);
								v82 = v81;
								v83 = and_r(v76, v82);
								v85 = bsl_r(v83, add_r(v68, splat(1u32 as u32)), v68);
								v86 = bic_r(v76, v41);
								v87 = any(&v86);
								if v87 {
									v90 = lda_u64(v59, v86);
									v91 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r))));
									v96 = lda_u32(add64(v90, cat_w(add_r(v91, mul_r(splat(4u32 as u32), v80)), R([vdupq_n_u32(0); 1]))), v86);
									(v66, v67, v68) = (v86, v96, v85);
									continue 'l6;
								} else {
									v71 = v85;
									break 'b11;
								}
							} else {
								v71 = v68;
								break 'b11;
							}
						} else {
							v71 = v68;
							break 'b11;
						}
					}
					v72 = bsl_r(v42, v71, splat(0u32 as u32));
					v46 = v72;
					break 'b5;
				}
			} else {
				v46 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v46 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v46;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i618d16d72f6a325b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v83: u64;
	let mut v34: u64;
	let mut v82: u64;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v44: bool;
	let mut v61: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v84: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	'b3: {
		v1 = k;
		v18 = i03b0c6e547881bbf(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = iacb4ae480e6e4b41(cx, fp.wrapping_add(18944), v1, a0, a3, a4);
			v22 = (fp as u64).wrapping_add(15616);
			i22c48b6107e9efa0(cx, fp.wrapping_add(18944), v1, a0, v21);
			v24 = (fp as u64).wrapping_add(27648);
			core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 80);
			v26 = ied6136f360e44d06(cx, fp.wrapping_add(18944), v1, v22, a4, v18);
			v29 = v26;
			break 'b3;
		} else {
			v31 = 0u32;
			'l4: loop {
				'b9: {
					v32 = fla((fp as u64).wrapping_add(7168), 4);
					v83 = (fp as u64).wrapping_add(7168);
					v34 = ((v31 as u64)).wrapping_mul(8u64);
					v82 = v34.wrapping_shl(5u64 as u32);
					v35 = add64(v32, splat64(v82 as u64));
					v36 = 11u32.wrapping_add(v31);
					v37 = iacb4ae480e6e4b41(cx, fp.wrapping_add(18944), v1, a0, a3, a4);
					v38 = (fp as u64).wrapping_add(15616);
					i22c48b6107e9efa0(cx, fp.wrapping_add(18944), v1, a0, v37);
					v40 = (fp as u64).wrapping_add(27648);
					core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 80);
					v42 = ied6136f360e44d06(cx, fp.wrapping_add(18944), v1, v38, a4, v36);
					{ let v: R<2> = v42; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v44 = any(&v1);
					if v44 {
						v61 = v31.wrapping_add(1u32);
						if v44 {
							if ((v61 < 4u32)) {
								v31 = v61;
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
				v52 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v53 = fla((fp as u64).wrapping_add(8192), 4);
				v84 = (fp as u64).wrapping_add(8192);
				v54 = ia4e4c933c8233f7b(cx, fp.wrapping_add(9216), v1, splat64(a0 as u64), splat(v52 as u32), v83, v84);
				v56 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v57 = and_r(v1, v56);
				v58 = bic_r(v1, v57);
				v59 = any(&v58);
				if v59 {
					v69 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r))));
					v70 = i1901fc0ceec05509(cx, fp.wrapping_add(9216), v58, a0, v69);
					v71 = fla((fp as u64).wrapping_add(8320), 4);
					v72 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(8 * r))));
					v76 = lda_u32_o(add64(v70, cat_w(add_r(v72, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v58);
					v78 = bsl_w(v58, cat_w(v76, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v29 = v78;
					break 'b3;
				} else {
					v29 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v29;
}

