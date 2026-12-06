//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia70d12906d735359(cx: Cx) {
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
	i788a189ad5f4f40e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7948beccbf4fbba(cx: Cx) {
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
	i3f8c07acb4c71b1d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_places_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia797aa80d61fec81(cx: Cx) {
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
	i910448c118580381(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia829758db938282a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(39936), v6);
	v54 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(39936), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(39936), v6, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((fp as u64).wrapping_add(20992), 216);
			v121 = fla((fp as u64).wrapping_add(27904), 216);
			i6a5ae260fc68c8cd(cx, fp.wrapping_add(39936), v6, v51, v65, v68, false);
			v123 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = i3da52405010071fc(cx, fp.wrapping_add(39936), v6, v51, v130);
			v132 = fla((fp as u64).wrapping_add(36864), 64);
			i111923976bd307b7(cx, fp.wrapping_add(39936), v6, v131, v127);
			v134 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = i3da52405010071fc(cx, fp.wrapping_add(39936), v6, v51, v137);
			i089b97fd01cc4e39(cx, fp.wrapping_add(39936), v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia83b393dc9d52f56(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v14 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32_o(add64(a2, splat64(220u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = i0e0916cb3a066627(cx, fp.wrapping_add(23552), v1, a1, v14, v22, a3);
		sta_u64_o(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 1]))), v1, splat64(0u64 as u64));
		return ;
	}
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia83bed7800e953e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v11: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = lda_u64(a1, v0);
	v11 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	v16 = lda_u32_o(add64(v9, mul64(cat_w(add_r(v11, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v0);
	v17 = idc409084c52b5dc6(cx, fp.wrapping_add(16896), v0, a0, v16);
	v19 = ic3769cb257134eb6(cx, fp.wrapping_add(8704), v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `wave_gate_pick`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia83e019d80d6603a(cx: Cx) {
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
	i40f4826fffebf510(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia87d29969a2e0819(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v247: R<1>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v244: u32;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v208: R<1>;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u64;
	let mut v278: u32;
	let mut v280: u32;
	let mut v281: u32;
	let mut v291: u32;
	let mut v292: u64;
	let mut v294: u64;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v301: u32;
	let mut v302: bool;
	let mut v304: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v308: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v349: u64;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u64;
	let mut v367: i64;
	let mut v369: i64;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v229: u32;
	let mut v377: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v721: R<1>;
	let mut v722: u32;
	let mut v723: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v312: u32;
	let mut v380: R<2>;
	let mut v384: bool;
	let mut v433: bool;
	let mut v711: u32;
	let mut v725: u32;
	let mut v726: u32;
	let mut v727: u64;
	let mut v729: u64;
	let mut v730: u32;
	let mut v731: u32;
	let mut v734: u32;
	let mut v735: u64;
	let mut v737: u64;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: u64;
	let mut v751: bool;
	let mut v221: u32;
	let mut v313: bool;
	let mut v387: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u32;
	let mut v409: u32;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u64;
	let mut v416: u64;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v758: R<1>;
	let mut v762: R<1>;
	let mut v760: bool;
	let mut v316: R<1>;
	let mut v443: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u64;
	let mut v441: u64;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v766: u32;
	let mut v768: u32;
	let mut v779: u64;
	let mut v781: bool;
	let mut v444: u64;
	let mut v445: bool;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<1>;
	let mut v703: R<1>;
	let mut v706: R<1>;
	let mut v818: u32;
	let mut v785: R<1>;
	let mut v447: bool;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v788: u32;
	let mut v790: u32;
	let mut v792: u64;
	let mut v793: u32;
	let mut v794: u64;
	let mut v795: u32;
	let mut v809: u64;
	let mut v811: bool;
	let mut v815: R<1>;
	let mut v453: R<1>;
	let mut v454: u32;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v457: bool;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v566: u32;
	let mut v567: u32;
	let mut v577: u32;
	let mut v578: bool;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v591: u64;
	let mut v594: R<2>;
	let mut v595: R<1>;
	let mut v597: u32;
	let mut v598: u32;
	let mut v605: u32;
	let mut v613: u64;
	let mut v616: u64;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v475: R<1>;
	let mut v478: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v625: u32;
	let mut v626: u32;
	let mut v633: u32;
	let mut v641: u64;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v649: bool;
	let mut v650: u64;
	let mut v651: u64;
	let mut v488: u64;
	let mut v490: u32;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v657: u32;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v663: u32;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v529: u64;
	let mut v530: u32;
	let mut v522: u64;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v498: u32;
	let mut v499: u64;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v557: u32;
	let mut v501: u32;
	let mut v502: u32;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u64;
	let mut v515: u64;
	let mut v519: u32;
	let mut v544: u64;
	let mut v537: u64;
	let mut v538: u64;
	let mut v539: u64;
	let mut v540: u64;
	let mut v542: u64;
	let mut v546: u64;
	let mut v548: u32;
	let mut v551: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (fp as u64).wrapping_add(12800);
						i48fdbecfec9eb30a(cx, fp.wrapping_add(57856), v9, v51, v76, v86);
						v89 = (fp as u64).wrapping_add(62976);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (fp as u64).wrapping_add(57856);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (fp as u64).wrapping_add(57904);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						i0134f821e7a60bad(cx, fp.wrapping_add(57856), v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
									continue 'l5;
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
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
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
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (fp as u64).wrapping_add(57856);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (fp as u64).wrapping_add(57896);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (fp as u64).wrapping_add(57952);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (fp as u64).wrapping_add(68352);
								i738380096a4887aa(cx, fp.wrapping_add(73216), v9, v52, v188);
								v191 = (fp as u64).wrapping_add(76800);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (fp as u64).wrapping_add(60416);
								i85df6a295651c561(cx, fp.wrapping_add(73216), v9, v189, 4294967295u32);
								v195 = (fp as u64).wrapping_add(88576);
								core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 248);
								v197 = (fp as u64).wrapping_add(58368);
								id586348c5f4f7791(cx, fp.wrapping_add(73216), v9, v193);
								v199 = (fp as u64).wrapping_add(86016);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (fp as u64).wrapping_add(71168);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v201 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = i6d32aec9905b0df9(cx, fp.wrapping_add(57856), v9, a1, v51, v176, v203, 0u32, v154, 0u32, v173, a2);
								if ((!v205)) {
									v214 = orr_r(v174, v9);
									v217 = v214;
									break 'b52;
								} else {
									v217 = v174;
									break 'b52;
								}
							}
							v218 = bic_r(v9, v217);
							v219 = any(&v218);
							if v219 {
								v221 = v173.wrapping_add(1u32);
								if v219 {
									if ((v221 < v62)) {
										(v173, v174) = (v221, v217);
										continue 'l32;
									} else {
										v208 = v217;
										break 'b33;
									}
								} else {
									v208 = v217;
									break 'b33;
								}
							} else {
								v208 = v217;
								break 'b33;
							}
						}
					} else {
						v208 = v155;
						break 'b33;
					}
				}
				v209 = bic_r(v9, v208);
				v210 = any(&v209);
				if v210 {
					v229 = v154.wrapping_add(1u32);
					if v210 {
						if ((v229 < v60)) {
							(v154, v155) = (v229, v208);
							continue 'l17;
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
	} else {
		'b19: {
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v237, v238, v239, v240, v241, v242) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v244 = v141.wrapping_add(v238.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v260 = v56.wrapping_add(v238);
								v261 = (fp as u64).wrapping_add(13824);
								v262 = (fp as u64).wrapping_add(57856);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v264 = (fp as u64).wrapping_add(57896);
								v265 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v266 = (fp as u64).wrapping_add(57952);
								v267 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v273 = v265.wrapping_add(v238.wrapping_mul(v267).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v274 = (fp as u64).wrapping_add(17920);
								i738380096a4887aa(cx, fp.wrapping_add(57856), v237, v52, v273);
								v276 = (fp as u64).wrapping_add(61440);
								if any(&v237) { core::ptr::copy((v276 as u64) as *const u8, (v274 as u64) as *mut u8, 88); }
								v278 = v60.wrapping_add(v260);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v280 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v281 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v291 = (((base_on(&v237, (v52.wrapping_add(((v280.wrapping_add(v278.wrapping_mul(v281).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v292 = (fp as u64).wrapping_add(15872);
								ib736d01b88de2652(cx, fp.wrapping_add(57856), v237, v274, v291);
								v294 = (fp as u64).wrapping_add(81408);
								if any(&v237) { core::ptr::copy((v294 as u64) as *const u8, (v292 as u64) as *mut u8, 64); }
								if any(&v237) { core::ptr::copy((v292 as u64) as *const u8, (v261 as u64) as *mut u8, 64); }
								v298 = (((base_on(&v237, (v292.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v299 = bsl_r(v237, splat(v298 as u32), v239);
								v300 = v244.wrapping_add(8u32);
								v301 = v298;
								v302 = (v301 == 5u32);
								if v302 {
									v308 = 2u32;
									break 'b46;
								} else {
									v308 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v302 {
									v312 = v260;
									break 'b67;
								} else {
									v312 = 0u32;
									break 'b67;
								}
							}
							v313 = i6d32aec9905b0df9(cx, fp.wrapping_add(57856), v237, a1, v51, v300, v261, v308, v238, v312, 0u32, a2);
							if ((!v313)) {
								v316 = orr_r(v240, v237);
								(v253, v254, v255, v256) = (v316, v299, v241, v242);
								break 'b49;
							} else {
								(v253, v254, v255, v256) = (v240, v299, v241, v242);
								break 'b49;
							}
						} else {
							v304 = any(&v237);
							if v304 {
								'b59: {
									v319 = (fp as u64).wrapping_add(13568);
									v320 = (fp as u64).wrapping_add(57856);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v322 = (fp as u64).wrapping_add(57896);
									v323 = (((v322 as u64)) as *const u32).read_unaligned();
									v324 = (fp as u64).wrapping_add(57952);
									v325 = (((v324 as u64)) as *const u32).read_unaligned();
									v331 = v323.wrapping_add(v238.wrapping_mul(v325).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v332 = (fp as u64).wrapping_add(68352);
									i738380096a4887aa(cx, fp.wrapping_add(73216), v237, v52, v331);
									v334 = (fp as u64).wrapping_add(76800);
									core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
									v336 = (fp as u64).wrapping_add(60416);
									i85df6a295651c561(cx, fp.wrapping_add(73216), v237, v332, 4294967295u32);
									v338 = (fp as u64).wrapping_add(88576);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
									v340 = (fp as u64).wrapping_add(58368);
									id586348c5f4f7791(cx, fp.wrapping_add(73216), v237, v336);
									v342 = (fp as u64).wrapping_add(86016);
									core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
									v344 = (fp as u64).wrapping_add(71168);
									core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v346 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v344 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
									core::ptr::copy((v346 as u64) as *const u8, (v319 as u64) as *mut u8, 64);
									v349 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v319 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
									v351 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v319 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v354 = (((v322 as u64)) as *const u32).read_unaligned();
									v355 = (((v324 as u64)) as *const u32).read_unaligned();
									v361 = v354.wrapping_add(v238.wrapping_mul(v355).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v362 = (fp as u64).wrapping_add(25600);
									i738380096a4887aa(cx, fp.wrapping_add(57856), v237, v52, v361);
									v364 = (fp as u64).wrapping_add(61440);
									core::ptr::copy((v364 as u64) as *const u8, (v362 as u64) as *mut u8, 88);
									v367 = (((v362.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v369 = (((v362.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v370 = bsl_w(v237, splat64(v367 as u64), v241);
									v371 = bsl_w(v237, splat64(v369 as u64), v242);
									v372 = ie2dff35391d317a7(cx, fp.wrapping_add(57856), v237, v50, v60, v238);
									if ((v64 > 16u32)) {
										v377 = (words1(ge64s(v371, v370))[first(&v237) & 7] != 0);
										if v377 {
											v380 = v371;
											v384 = (words1(ge64(sub64(v380, v370), splat64(262144u64 as u64)))[first(&v237) & 7] != 0);
											if v384 {
												'b91: {
													v387 = (fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v387 as u64) as *mut u8, 0, 12);
													(((v387 as u64)) as *mut u32).write_unaligned(1u32);
													v390 = (fp as u64).wrapping_add(29188);
													(((v390 as u64)) as *mut u32).write_unaligned(3u32);
													v392 = (fp as u64).wrapping_add(29192);
													(((v392 as u64)) as *mut u32).write_unaligned(4u32);
													v394 = (fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v394 as u64) as *mut u8, 0, 12);
													(((v394 as u64)) as *mut u32).write_unaligned(3u32);
													v397 = (fp as u64).wrapping_add(29700);
													(((v397 as u64)) as *mut u32).write_unaligned(4u32);
													v399 = (fp as u64).wrapping_add(29704);
													(((v399 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v402 = (((v322 as u64)) as *const u32).read_unaligned();
													v403 = (((v324 as u64)) as *const u32).read_unaligned();
													v409 = v402.wrapping_add(v238.wrapping_mul(v403).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v410 = (fp as u64).wrapping_add(40448);
													i84b6d2a421dac0d4(cx, fp.wrapping_add(57856), v237, a0, v238, 0u32, v64, v409);
													v412 = (fp as u64).wrapping_add(80896);
													core::ptr::copy((v412 as u64) as *const u8, (v410 as u64) as *mut u8, 88);
													v414 = (fp as u64).wrapping_add(32512);
													i85df6a295651c561(cx, fp.wrapping_add(57856), v237, v410, 4294967295u32);
													v416 = (fp as u64).wrapping_add(73216);
													core::ptr::copy((v416 as u64) as *const u8, (v414 as u64) as *mut u8, 248);
													v418 = (fp as u64).wrapping_add(30464);
													id586348c5f4f7791(cx, fp.wrapping_add(57856), v237, v414);
													v420 = (fp as u64).wrapping_add(70656);
													core::ptr::copy((v420 as u64) as *const u8, (v418 as u64) as *mut u8, 64);
													v422 = (fp as u64).wrapping_add(57856);
													core::ptr::copy((v418 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
													v424 = (((v422 as u64)) as *const u32).read_unaligned();
													if ((v424 == 0u32)) {
														v443 = 0u64;
														break 'b91;
													} else {
														v436 = (fp as u64).wrapping_add(57904);
														v437 = (((v436 as u64)) as *const u64).read_unaligned();
														v438 = (fp as u64).wrapping_add(57912);
														v439 = (((v438 as u64)) as *const u64).read_unaligned();
														v441 = 8u64.wrapping_mul(v437.wrapping_add(v439));
														v443 = v441;
														break 'b91;
													}
												}
												'b105: {
													v444 = v443.wrapping_add(128u64);
													v445 = (v372 != 0u32);
													if v445 {
														v447 = i0a4a66e4fbd00dfe(cx, fp.wrapping_add(57856), v237, a0, v238, v64);
														v448 = bsl_r(v237, splat(if v447 { u32::MAX } else { 0 }), splat(if v445 { u32::MAX } else { 0 }));
														v451 = v448;
														break 'b105;
													} else {
														v451 = splat(if v445 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v304 {
														(v453, v454, v455, v456) = (v237, 0u32, splat64(v444 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v457 = (v454 > 0u32);
																if v457 {
																	v466 = bsl_r(v453, splat(if ((v372 == 0u32)) { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
																	v469 = v466;
																	break 'b118;
																} else {
																	v469 = splat(if v457 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v470 = v469;
																v471 = bic_r(v453, v470);
																v472 = (v454 == 1u32);
																if v472 {
																	v475 = bsl_r(v471, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 }), splat(if v472 { u32::MAX } else { 0 }));
																	v478 = v475;
																	break 'b125;
																} else {
																	v478 = splat(if v472 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v481 = orr_r(v469, and_r(v478, v451));
																v482 = and_r(v453, v481);
																v483 = bic_r(v453, v482);
																v484 = bic_r(v483, v240);
																v485 = any(&v484);
																if v485 {
																	'b136: {
																		v488 = ((v454 as u64)).wrapping_mul(4u64);
																		v490 = (((v387.wrapping_add(v488) as u64)) as *const u32).read_unaligned();
																		if v485 {
																			v529 = v394.wrapping_add(v488);
																			v530 = (((v529 as u64)) as *const u32).read_unaligned();
																			if ((v490 < v530)) {
																				(v498, v499) = (v490, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																						v501 = (((v322 as u64)) as *const u32).read_unaligned();
																						v502 = (((v324 as u64)) as *const u32).read_unaligned();
																						v508 = v501.wrapping_add(v238.wrapping_mul(v502).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v498).wrapping_mul(128u32));
																						v509 = (fp as u64).wrapping_add(54272);
																						i84b6d2a421dac0d4(cx, fp.wrapping_add(57856), v484, a0, v238, v498, v64, v508);
																						core::ptr::copy((v412 as u64) as *const u8, (v509 as u64) as *mut u8, 88);
																						v512 = (fp as u64).wrapping_add(46336);
																						i85df6a295651c561(cx, fp.wrapping_add(57856), v484, v509, 4294967295u32);
																						core::ptr::copy((v416 as u64) as *const u8, (v512 as u64) as *mut u8, 248);
																						v515 = (fp as u64).wrapping_add(44288);
																						id586348c5f4f7791(cx, fp.wrapping_add(57856), v484, v512);
																						core::ptr::copy((v420 as u64) as *const u8, (v515 as u64) as *mut u8, 64);
																						core::ptr::copy((v515 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
																						v519 = (((v422 as u64)) as *const u32).read_unaligned();
																						if ((v519 == 0u32)) {
																							v544 = 0u64;
																							break 'b146;
																						} else {
																							v537 = (fp as u64).wrapping_add(57904);
																							v538 = (((v537 as u64)) as *const u64).read_unaligned();
																							v539 = (fp as u64).wrapping_add(57912);
																							v540 = (((v539 as u64)) as *const u64).read_unaligned();
																							v542 = 8u64.wrapping_mul(v538.wrapping_add(v540));
																							v544 = v542;
																							break 'b146;
																						}
																					}
																					v546 = v499.wrapping_add(v544.wrapping_add(128u64));
																					if v485 {
																						v548 = v498.wrapping_add(1u32);
																						if v485 {
																							v551 = (((v529 as u64)) as *const u32).read_unaligned();
																							if ((v548 < v551)) {
																								(v498, v499) = (v548, v546);
																								continue 'l139;
																							} else {
																								v522 = v546;
																								break 'b136;
																							}
																						} else {
																							v522 = v546;
																							break 'b136;
																						}
																					} else {
																						v522 = v546;
																						break 'b136;
																					}
																				}
																			} else {
																				v522 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v522 = 0u64;
																			break 'b136;
																		}
																	}
																	v524 = lt64(splat64(v522 as u64), v455);
																	v525 = and_r(v484, v524);
																	v526 = bsl_w(v525, splat64(v522 as u64), v455);
																	v527 = bsl_r(v525, splat(v454 as u32), v456);
																	(v493, v494) = (v526, v527);
																	break 'b133;
																} else {
																	(v493, v494) = (v455, v456);
																	break 'b133;
																}
															}
															v495 = bic_r(v453, v240);
															v496 = any(&v495);
															if v496 {
																v557 = v454.wrapping_add(1u32);
																if v496 {
																	if ((v557 < 3u32)) {
																		(v453, v454, v455, v456) = (v495, v557, v493, v494);
																		continue 'l112;
																	} else {
																		v459 = v494;
																		break 'b113;
																	}
																} else {
																	v459 = v494;
																	break 'b113;
																}
															} else {
																v459 = v494;
																break 'b113;
															}
														}
													} else {
														v459 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v460 = bic_r(v237, v240);
												v461 = any(&v460);
												if v461 {
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v566 = (((v322 as u64)) as *const u32).read_unaligned();
													v567 = (((v324 as u64)) as *const u32).read_unaligned();
													v577 = (((v52.wrapping_add(((v566.wrapping_add(v238.wrapping_mul(v567).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v578 = (v577 != 0u32);
													v579 = clt_r(v459, splat(3u32 as u32));
													v580 = ceq_r(v459, splat(1u32 as u32));
													v586 = and_r(v579, ceq_r(and_r(and_r(v580, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 })), splat(if v578 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v587 = and_r(v460, v586);
													v588 = any(&v587);
													if v588 {
														'b126: {
															v591 = (fp as u64).wrapping_add(43776);
															v594 = add64(splat64(v387 as u64), mul64(cat_w(v459, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v595 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v587.0[r])));
															core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
															v597 = (((v322 as u64)) as *const u32).read_unaligned();
															v598 = (((v324 as u64)) as *const u32).read_unaligned();
															v605 = (words1(add_r(splat(v597 as u32), mul_r(add_r(splat(v238.wrapping_mul(v598).wrapping_add(0u32).wrapping_mul(6u32) as u32), v595), splat(128u32 as u32))))[first(&v587) & 7] as u32);
															i738380096a4887aa(cx, fp.wrapping_add(73216), v587, v52, v605);
															core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
															i85df6a295651c561(cx, fp.wrapping_add(73216), v587, v332, 4294967295u32);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
															id586348c5f4f7791(cx, fp.wrapping_add(73216), v587, v336);
															core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															v613 = (fp as u64).wrapping_add(45824);
															core::ptr::copy((v344 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
															core::ptr::copy((v613 as u64) as *const u8, (v591 as u64) as *mut u8, 64);
															v616 = (fp as u64).wrapping_add(47872);
															v617 = v580;
															v618 = bic_r(v587, v617);
															v619 = any(&v618);
															if v619 {
																v622 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v618.0[r])));
																v623 = add_r(v622, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																v625 = (((v322 as u64)) as *const u32).read_unaligned();
																v626 = (((v324 as u64)) as *const u32).read_unaligned();
																v633 = (words1(add_r(splat(v625 as u32), mul_r(add_r(splat(v238.wrapping_mul(v626).wrapping_add(0u32).wrapping_mul(6u32) as u32), v623), splat(128u32 as u32))))[first(&v618) & 7] as u32);
																i738380096a4887aa(cx, fp.wrapping_add(73216), v618, v52, v633);
																core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
																i85df6a295651c561(cx, fp.wrapping_add(73216), v618, v332, 4294967295u32);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
																id586348c5f4f7791(cx, fp.wrapping_add(73216), v618, v336);
																core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																v641 = (fp as u64).wrapping_add(49920);
																core::ptr::copy((v344 as u64) as *const u8, (v641 as u64) as *mut u8, 64);
																v643 = bsl_w(v618, splat64(v641 as u64), splat64(v591 as u64));
																v646 = v643;
																break 'b126;
															} else {
																v646 = splat64(v591 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v646); core::ptr::copy(f[first(&v587) & 7] as *const u8, (v616 as u64) as *mut u8, 64); }
														v649 = (words1(cne_r(v459, splat(1u32 as u32)))[first(&v587) & 7] != 0);
														v650 = i690f108a04510f03(cx, fp.wrapping_add(57856), v587, v591, v616, v649);
														v651 = i690f108a04510f03(cx, fp.wrapping_add(57856), v587, v319, v319, false);
														if ((v650 < v651)) {
															core::ptr::copy((v591 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
															core::ptr::copy((v616 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
															v657 = (words1(bsl_r(v618, splat(18u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v658 = bsl_r(v587, splat(v657 as u32), splat(0u32 as u32));
															v660 = ceq_r(v459, splat(0u32 as u32));
															v661 = bic_r(v587, v660);
															v663 = (words1(bsl_r(v661, splat(1u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v664 = bsl_r(v587, splat(v663 as u32), splat(0u32 as u32));
															v665 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v587.0[r])));
															v666 = bsl_r(v587, v665, splat(0u32 as u32));
															v667 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v618.0[r])));
															v670 = (words1(bsl_r(v618, add_r(v667, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v671 = bsl_r(v587, splat(v670 as u32), splat(0u32 as u32));
															(v428, v429, v430, v431, v432) = (v460, v658, v664, v666, v671);
															break 'b59;
														} else {
															(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v433 = any(&v428);
								if v433 {
									(((a1.wrapping_add(((v244.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v428)] as u32));
									(((a1.wrapping_add(((v244.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v428)] as u32));
									v682 = v244.wrapping_add(8u32);
									v683 = (words1(v431)[first(&v428) & 7] as u32);
									v684 = i8dbd070089b2dcc7(cx, fp.wrapping_add(57856), v428, a1, v51, v682, v349, 0u32, v238, v683, 0u32, a2);
									v686 = ceq_r(v684, R([vdupq_n_u32(0); 1]));
									v687 = and_r(v428, v686);
									v688 = orr_r(v240, v687);
									v689 = bic_r(v428, v688);
									v690 = any(&v689);
									if v690 {
										'b100: {
											v693 = cne_r(v429, splat(0u32 as u32));
											v694 = v693;
											v695 = and_r(v689, v694);
											v696 = any(&v695);
											if v696 {
												v699 = v244.wrapping_add(72u32);
												v700 = (words1(v432)[first(&v695) & 7] as u32);
												v701 = i8dbd070089b2dcc7(cx, fp.wrapping_add(57856), v695, a1, v51, v699, v351, 0u32, v238, v700, 0u32, a2);
												v703 = bsl_r(v695, ceq_r(v701, R([vdupq_n_u32(0); 1])), v693);
												v706 = v703;
												break 'b100;
											} else {
												v706 = v693;
												break 'b100;
											}
										}
										v707 = v706;
										v708 = and_r(v689, v707);
										v709 = orr_r(v688, v708);
										(v253, v254, v255, v256) = (v709, v239, v370, v371);
										break 'b49;
									} else {
										(v253, v254, v255, v256) = (v688, v239, v370, v371);
										break 'b49;
									}
								} else {
									(v253, v254, v255, v256) = (v240, v239, v370, v371);
									break 'b49;
								}
							} else {
								(v253, v254, v255, v256) = (v240, v239, v241, v242);
								break 'b49;
							}
						}
					}
					v257 = bic_r(v237, v253);
					v258 = any(&v257);
					if v258 {
						v711 = v238.wrapping_add(1u32);
						if v258 {
							if ((v711 < v60)) {
								(v237, v238, v239, v240, v241, v242) = (v257, v711, v254, v253, v255, v256);
								continue 'l18;
							} else {
								v247 = v253;
								break 'b19;
							}
						} else {
							v247 = v253;
							break 'b19;
						}
					} else {
						v247 = v253;
						break 'b19;
					}
				}
			} else {
				v247 = v18;
				break 'b19;
			}
		}
		v248 = bic_r(v9, v247);
		v249 = any(&v248);
		if v249 {
			if v249 {
				if v74 {
					(v721, v722, v723) = (v248, 0u32, v247);
					'l62: loop {
						'b86: {
							v725 = v151.wrapping_add(v722.wrapping_mul(200u32));
							v726 = v725.wrapping_add(8u32);
							v727 = (fp as u64).wrapping_add(57856);
							if any(&v721) { core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104); }
							v729 = (fp as u64).wrapping_add(57904);
							v730 = (((base_on(&v721, (v729 as u64)) as u64)) as *const u32).read_unaligned();
							v731 = 2u32.wrapping_mul(v722);
							v734 = v730.wrapping_add(v731.wrapping_add(0u32).wrapping_mul(128u32));
							v735 = (fp as u64).wrapping_add(68352);
							i738380096a4887aa(cx, fp.wrapping_add(73216), v721, v52, v734);
							v737 = (fp as u64).wrapping_add(76800);
							if any(&v721) { core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88); }
							v739 = (fp as u64).wrapping_add(60416);
							i85df6a295651c561(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
							v741 = (fp as u64).wrapping_add(88576);
							if any(&v721) { core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248); }
							v743 = (fp as u64).wrapping_add(58368);
							id586348c5f4f7791(cx, fp.wrapping_add(73216), v721, v739);
							v745 = (fp as u64).wrapping_add(86016);
							if any(&v721) { core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64); }
							v747 = (fp as u64).wrapping_add(71168);
							if any(&v721) { core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v749 = (fp as u64).wrapping_add(13568);
							if any(&v721) { core::ptr::copy((v747 as u64) as *const u8, (v749 as u64) as *mut u8, 64); }
							v751 = i6d32aec9905b0df9(cx, fp.wrapping_add(57856), v721, a1, v51, v726, v749, 1u32, v722, 0u32, 0u32, a2);
							if ((!v751)) {
								v758 = orr_r(v723, v721);
								v762 = v758;
								break 'b86;
							} else {
								v760 = any(&v721);
								if v760 {
									v766 = v725.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
									v768 = (((v729 as u64)) as *const u32).read_unaligned();
									i738380096a4887aa(cx, fp.wrapping_add(73216), v721, v52, v768.wrapping_add(v731.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
									i85df6a295651c561(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
									core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
									id586348c5f4f7791(cx, fp.wrapping_add(73216), v721, v739);
									core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
									core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
									v779 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v747 as u64) as *const u8, (v779 as u64) as *mut u8, 64);
									v781 = i6d32aec9905b0df9(cx, fp.wrapping_add(57856), v721, a1, v51, v766, v779, 1u32, v722, 1u32, 0u32, a2);
									if ((!v781)) {
										v785 = orr_r(v723, v721);
										v762 = v785;
										break 'b86;
									} else {
										if v760 {
											v788 = v725.wrapping_add(136u32);
											v790 = v60.wrapping_add(v66).wrapping_add(v722);
											core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
											v792 = (fp as u64).wrapping_add(57896);
											v793 = (((v792 as u64)) as *const u32).read_unaligned();
											v794 = (fp as u64).wrapping_add(57952);
											v795 = (((v794 as u64)) as *const u32).read_unaligned();
											i738380096a4887aa(cx, fp.wrapping_add(73216), v721, v52, v793.wrapping_add(v790.wrapping_mul(v795).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
											i85df6a295651c561(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
											core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
											id586348c5f4f7791(cx, fp.wrapping_add(73216), v721, v739);
											core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
											core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
											v809 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v747 as u64) as *const u8, (v809 as u64) as *mut u8, 64);
											v811 = i6d32aec9905b0df9(cx, fp.wrapping_add(57856), v721, a1, v51, v788, v809, 0u32, v790, 0u32, 0u32, a2);
											if ((!v811)) {
												v815 = orr_r(v723, v721);
												v762 = v815;
												break 'b86;
											} else {
												v762 = v723;
												break 'b86;
											}
										} else {
											v762 = v723;
											break 'b86;
										}
									}
								} else {
									v762 = v723;
									break 'b86;
								}
							}
						}
						v763 = bic_r(v721, v762);
						v764 = any(&v763);
						if v764 {
							v818 = v722.wrapping_add(1u32);
							if v764 {
								if ((v818 < v56)) {
									(v721, v722, v723) = (v763, v818, v762);
									continue 'l62;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia88cc6a7b36d0529(cx: Cx) {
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
	i797946e2dd209ede(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8df127440206fec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia908c71f9efa494e(cx: Cx) {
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
	i5247964409ebd798(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia94aa0a3d16e6c9c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u64, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v35: R<1>;
	let mut v40: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v42: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v78: u32;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	'b4: {
		v1 = k;
		v101 = fla((fp as u64).wrapping_add(0), 4);
		v102 = (fp as u64).wrapping_add(0);
		v103 = a3.wrapping_sub(v102);
		v104 = add64(v101, splat64(v103 as u64));
		v105 = fla((fp as u64).wrapping_add(0), 4);
		v106 = (fp as u64).wrapping_add(0);
		v107 = a4.wrapping_sub(v106);
		v108 = add64(v105, splat64(v107 as u64));
		v16 = ie6c50ee2c47e8d83(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v19 = lda_u64(a1, v1);
		v20 = i38678610cf2e20f6(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v21 = i367b1137230b68c8(cx, fp.wrapping_add(13824), v1, v19, v16, v20);
		v23 = cne_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			v28 = lo::<1, 2>(v16);
			v29 = add64(a1, splat64(8u64 as u64));
			v30 = lda_u64(v29, v25);
			v32 = lda_u32_o(add64(v30, splat64(320u64 as u64)), v25);
			(v37, v38, v39) = (v25, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v40 = any(&v37);
					if v40 {
						v50 = clt_r(splat(v38 as u32), v32);
						v53 = and_r(v50, ceq_r(v39, splat(4294967295u32 as u32)));
						v54 = and_r(v37, v53);
						v55 = any(&v54);
						if v55 {
							v58 = cne_r(v28, splat(0u32 as u32));
							v59 = v58;
							v60 = and_r(v54, v59);
							v61 = lda_u64(v29, v60);
							v68 = lda_u32(add64(v61, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v38).wrapping_add(0u32))) as u64)) as u64)), v60);
							v71 = and_r(v58, ceq_r(v68, v28));
							v72 = and_r(v54, v71);
							v73 = bsl_r(v72, splat(v38 as u32), v39);
							v74 = bic_r(v54, v24);
							v75 = any(&v74);
							if v75 {
								v78 = v38.wrapping_add(1u32);
								(v37, v38, v39) = (v74, v78, v73);
								continue 'l3;
							} else {
								v42 = v73;
								break 'b9;
							}
						} else {
							v42 = v39;
							break 'b9;
						}
					} else {
						v42 = v39;
						break 'b9;
					}
				}
				v44 = ceq_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v25, v44);
				v46 = orr_r(v24, v45);
				v47 = bic_r(v25, v46);
				v48 = any(&v47);
				if v48 {
					v81 = lda_u64(v29, v47);
					v82 = mul_r(splat(8u32 as u32), v42);
					v88 = lda_u32_o(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v82, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v47);
					{ let v = v88; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v47, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v90 = lda_u64(v29, v47);
					v96 = lda_u32_o(add64(v90, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v82, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v47);
					{ let v = v96; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v47, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v98 = bsl_r(v47, v42, splat(4294967295u32 as u32));
					v35 = v98;
					break 'b4;
				} else {
					v35 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v35;
}

/// `ic_data`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a5453c250ede59(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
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
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i7250e5a171c370d9(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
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

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa1474435cd9a6da(cx: Cx) {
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
	i76dbfa47eced65c3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa34f110c2937702(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = iddffae253df1861e(cx, fp.wrapping_add(9728), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `intern_made_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa39b3c3b843ce18(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v8: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v8);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v139 = v136.wrapping_add(0u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v144 = (((v139 as u64)) as *const u32).read_unaligned();
								v145 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v144);
								v147 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v148 = v143.wrapping_sub(v147);
								v151 = v148;
								break 'b25;
							} else {
								v151 = v43;
								break 'b25;
							}
						}
						v153 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v151 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v153);
						if v59 {
							v156 = v79.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									v79 = v156;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa5fa631decf4259(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v5);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v5, v54);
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
				v101 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v102 = i3da52405010071fc(cx, fp.wrapping_add(20480), v97, v48, v101);
				i83043dc7b5b1af72(cx, fp.wrapping_add(20480), v97, v102, v65.wrapping_add(0u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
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

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa9ce19ddc0dcbc8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i8b77583a537568f0(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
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

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaae54562543d8415(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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

