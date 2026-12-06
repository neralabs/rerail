//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i82ab2a0f857f1590(cx: Cx) {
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
	i16d22bd26aa76016(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `reach`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i82b155760a7a5560(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words2(splat(v31 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `ch_negates_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i82ee502eaa09d725(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: bool;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v64: R<2>;
	let mut v86: u32;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v79: bool;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v69: R<2>;
	let mut v98: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v22 = a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49) = (v39, v8, 0u32, v18);
			'l3: loop {
				'b12: {
					'b9: {
						v53 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v57 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v57.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v57 & 255u32)) == 255u32)) {
								'b13: {
									if ((v53 == v32)) {
										break 'b13;
									} else {
										v79 = i0c1d066585f8bdbd(cx, fp.wrapping_add(3584), v3, a0, a1, a2, v53, v32);
										if v79 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v69 = orr_r(v47, v3);
								(v92, v93, v94) = (v69, v46, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v86 = (((a0.wrapping_add(((v46.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v90 = v46.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v86))));
					(v92, v93, v94) = (v47, v90, v49);
					break 'b12;
				}
				v95 = bic_r(v3, v92);
				v96 = any(&v95);
				if v96 {
					v98 = v48.wrapping_add(1u32);
					if v96 {
						if ((v98 < v43)) {
							(v46, v47, v48, v49) = (v93, v92, v98, v94);
							continue 'l3;
						} else {
							(v62, v63) = (v92, v94);
							break 'b4;
						}
					} else {
						(v62, v63) = (v92, v94);
						break 'b4;
					}
				} else {
					(v62, v63) = (v92, v94);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v8, v18);
			break 'b4;
		}
	}
	v64 = bic_r(v3, v62);
	return (if any(&v64) { false } else { v63 });
}

/// `chains_place`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i82f7dacbb7ed33ef(cx: Cx) {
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
	i6c85a3c99fe0cc79(cx, fp.wrapping_add(8192), v1, splat64(v5 as u64), v64, v65);
	return;
}

/// `wave_map_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i830d422af9d94e69(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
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
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `sha_block`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8352ecb0137cea8f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v11: R<2>;
	let mut v472: R<4>;
	let mut v473: u64;
	let mut v474: u64;
	let mut v475: R<4>;
	let mut v89: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v221: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u64;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v252: u32;
	let mut v255: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v277: R<4>;
	let mut v279: u64;
	let mut v477: u64;
	let mut v285: u32;
	let mut v293: u32;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v309: u32;
	let mut v312: u64;
	let mut v479: u64;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: u64;
	let mut v481: u64;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: u64;
	let mut v483: u64;
	let mut v344: R<4>;
	let mut v347: u64;
	let mut v485: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: u64;
	let mut v487: u64;
	let mut v355: R<2>;
	let mut v377: u32;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v367: R<2>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v374: R<4>;
	let mut v375: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v497: u64;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v464: u32;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	v11 = k;
	v472 = fla((fp as u64).wrapping_add(0), 4);
	v473 = (fp as u64).wrapping_add(0);
	v474 = a0.wrapping_sub(v473);
	v475 = add64(v472, splat64(v474 as u64));
	v89 = 0u32;
	v106 = (fp as u64).wrapping_add(1280);
	core::ptr::write_bytes((v106 as u64) as *mut u8, 0, 256);
	(((v106 as u64)) as *mut u32).write_unaligned(1116352408u32);
	v109 = (fp as u64).wrapping_add(1284);
	(((v109 as u64)) as *mut u32).write_unaligned(1899447441u32);
	v111 = (fp as u64).wrapping_add(1288);
	(((v111 as u64)) as *mut u32).write_unaligned(3049323471u32);
	v113 = (fp as u64).wrapping_add(1292);
	(((v113 as u64)) as *mut u32).write_unaligned(3921009573u32);
	v115 = (fp as u64).wrapping_add(1296);
	(((v115 as u64)) as *mut u32).write_unaligned(961987163u32);
	v117 = (fp as u64).wrapping_add(1300);
	(((v117 as u64)) as *mut u32).write_unaligned(1508970993u32);
	v119 = (fp as u64).wrapping_add(1304);
	(((v119 as u64)) as *mut u32).write_unaligned(2453635748u32);
	v121 = (fp as u64).wrapping_add(1308);
	(((v121 as u64)) as *mut u32).write_unaligned(2870763221u32);
	v123 = (fp as u64).wrapping_add(1312);
	(((v123 as u64)) as *mut u32).write_unaligned(3624381080u32);
	v125 = (fp as u64).wrapping_add(1316);
	(((v125 as u64)) as *mut u32).write_unaligned(310598401u32);
	v127 = (fp as u64).wrapping_add(1320);
	(((v127 as u64)) as *mut u32).write_unaligned(607225278u32);
	v129 = (fp as u64).wrapping_add(1324);
	(((v129 as u64)) as *mut u32).write_unaligned(1426881987u32);
	v131 = (fp as u64).wrapping_add(1328);
	(((v131 as u64)) as *mut u32).write_unaligned(1925078388u32);
	v133 = (fp as u64).wrapping_add(1332);
	(((v133 as u64)) as *mut u32).write_unaligned(2162078206u32);
	v135 = (fp as u64).wrapping_add(1336);
	(((v135 as u64)) as *mut u32).write_unaligned(2614888103u32);
	v137 = (fp as u64).wrapping_add(1340);
	(((v137 as u64)) as *mut u32).write_unaligned(3248222580u32);
	v139 = (fp as u64).wrapping_add(1344);
	(((v139 as u64)) as *mut u32).write_unaligned(3835390401u32);
	v141 = (fp as u64).wrapping_add(1348);
	(((v141 as u64)) as *mut u32).write_unaligned(4022224774u32);
	v143 = (fp as u64).wrapping_add(1352);
	(((v143 as u64)) as *mut u32).write_unaligned(264347078u32);
	v145 = (fp as u64).wrapping_add(1356);
	(((v145 as u64)) as *mut u32).write_unaligned(604807628u32);
	v147 = (fp as u64).wrapping_add(1360);
	(((v147 as u64)) as *mut u32).write_unaligned(770255983u32);
	v149 = (fp as u64).wrapping_add(1364);
	(((v149 as u64)) as *mut u32).write_unaligned(1249150122u32);
	v151 = (fp as u64).wrapping_add(1368);
	(((v151 as u64)) as *mut u32).write_unaligned(1555081692u32);
	v153 = (fp as u64).wrapping_add(1372);
	(((v153 as u64)) as *mut u32).write_unaligned(1996064986u32);
	v155 = (fp as u64).wrapping_add(1376);
	(((v155 as u64)) as *mut u32).write_unaligned(2554220882u32);
	v157 = (fp as u64).wrapping_add(1380);
	(((v157 as u64)) as *mut u32).write_unaligned(2821834349u32);
	v159 = (fp as u64).wrapping_add(1384);
	(((v159 as u64)) as *mut u32).write_unaligned(2952996808u32);
	v161 = (fp as u64).wrapping_add(1388);
	(((v161 as u64)) as *mut u32).write_unaligned(3210313671u32);
	v163 = (fp as u64).wrapping_add(1392);
	(((v163 as u64)) as *mut u32).write_unaligned(3336571891u32);
	v165 = (fp as u64).wrapping_add(1396);
	(((v165 as u64)) as *mut u32).write_unaligned(3584528711u32);
	v167 = (fp as u64).wrapping_add(1400);
	(((v167 as u64)) as *mut u32).write_unaligned(113926993u32);
	v169 = (fp as u64).wrapping_add(1404);
	(((v169 as u64)) as *mut u32).write_unaligned(338241895u32);
	v171 = (fp as u64).wrapping_add(1408);
	(((v171 as u64)) as *mut u32).write_unaligned(666307205u32);
	v173 = (fp as u64).wrapping_add(1412);
	(((v173 as u64)) as *mut u32).write_unaligned(773529912u32);
	v175 = (fp as u64).wrapping_add(1416);
	(((v175 as u64)) as *mut u32).write_unaligned(1294757372u32);
	v177 = (fp as u64).wrapping_add(1420);
	(((v177 as u64)) as *mut u32).write_unaligned(1396182291u32);
	v179 = (fp as u64).wrapping_add(1424);
	(((v179 as u64)) as *mut u32).write_unaligned(1695183700u32);
	v181 = (fp as u64).wrapping_add(1428);
	(((v181 as u64)) as *mut u32).write_unaligned(1986661051u32);
	v183 = (fp as u64).wrapping_add(1432);
	(((v183 as u64)) as *mut u32).write_unaligned(2177026350u32);
	v185 = (fp as u64).wrapping_add(1436);
	(((v185 as u64)) as *mut u32).write_unaligned(2456956037u32);
	v187 = (fp as u64).wrapping_add(1440);
	(((v187 as u64)) as *mut u32).write_unaligned(2730485921u32);
	v189 = (fp as u64).wrapping_add(1444);
	(((v189 as u64)) as *mut u32).write_unaligned(2820302411u32);
	v191 = (fp as u64).wrapping_add(1448);
	(((v191 as u64)) as *mut u32).write_unaligned(3259730800u32);
	v193 = (fp as u64).wrapping_add(1452);
	(((v193 as u64)) as *mut u32).write_unaligned(3345764771u32);
	v195 = (fp as u64).wrapping_add(1456);
	(((v195 as u64)) as *mut u32).write_unaligned(3516065817u32);
	v197 = (fp as u64).wrapping_add(1460);
	(((v197 as u64)) as *mut u32).write_unaligned(3600352804u32);
	v199 = (fp as u64).wrapping_add(1464);
	(((v199 as u64)) as *mut u32).write_unaligned(4094571909u32);
	v201 = (fp as u64).wrapping_add(1468);
	(((v201 as u64)) as *mut u32).write_unaligned(275423344u32);
	v203 = (fp as u64).wrapping_add(1472);
	(((v203 as u64)) as *mut u32).write_unaligned(430227734u32);
	v205 = (fp as u64).wrapping_add(1476);
	(((v205 as u64)) as *mut u32).write_unaligned(506948616u32);
	v207 = (fp as u64).wrapping_add(1480);
	(((v207 as u64)) as *mut u32).write_unaligned(659060556u32);
	v209 = (fp as u64).wrapping_add(1484);
	(((v209 as u64)) as *mut u32).write_unaligned(883997877u32);
	v211 = (fp as u64).wrapping_add(1488);
	(((v211 as u64)) as *mut u32).write_unaligned(958139571u32);
	v213 = (fp as u64).wrapping_add(1492);
	(((v213 as u64)) as *mut u32).write_unaligned(1322822218u32);
	v215 = (fp as u64).wrapping_add(1496);
	(((v215 as u64)) as *mut u32).write_unaligned(1537002063u32);
	v217 = (fp as u64).wrapping_add(1500);
	(((v217 as u64)) as *mut u32).write_unaligned(1747873779u32);
	v219 = (fp as u64).wrapping_add(1504);
	(((v219 as u64)) as *mut u32).write_unaligned(1955562222u32);
	v221 = (fp as u64).wrapping_add(1508);
	(((v221 as u64)) as *mut u32).write_unaligned(2024104815u32);
	v223 = (fp as u64).wrapping_add(1512);
	(((v223 as u64)) as *mut u32).write_unaligned(2227730452u32);
	v225 = (fp as u64).wrapping_add(1516);
	(((v225 as u64)) as *mut u32).write_unaligned(2361852424u32);
	v227 = (fp as u64).wrapping_add(1520);
	(((v227 as u64)) as *mut u32).write_unaligned(2428436474u32);
	v229 = (fp as u64).wrapping_add(1524);
	(((v229 as u64)) as *mut u32).write_unaligned(2756734187u32);
	v231 = (fp as u64).wrapping_add(1528);
	(((v231 as u64)) as *mut u32).write_unaligned(3204031479u32);
	v233 = (fp as u64).wrapping_add(1532);
	(((v233 as u64)) as *mut u32).write_unaligned(3329325298u32);
	(v236, v237) = (0u32, splat(v89 as u32));
	'l1: loop {
		'b5: {
			v238 = any(&v11);
			if v238 {
				(v249, v250, v251) = (0u32, v237, splat(0u32 as u32));
				'l4: loop {
					v252 = 64u32.wrapping_mul(a4);
					v255 = v252.wrapping_add(4u32.wrapping_mul(v236)).wrapping_add(v249);
					v257 = clt_r(splat(v255 as u32), a3);
					v258 = and_r(v11, v257);
					v259 = bic_r(v11, v257);
					v263 = lda_u8(add64(a1, cat_w(add_r(a2, splat(v255 as u32)), R([vdupq_n_u32(0); 2]))), v258);
					v265 = bsl_r(v258, v263, v250);
					v267 = ceq_r(splat(v255 as u32), a3);
					v268 = and_r(v259, v267);
					v269 = bic_r(v259, v267);
					v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(128u32 as u32), v265));
					v273 = orr_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v251.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v271);
					if v238 {
						v285 = v249.wrapping_add(1u32);
						if v238 {
							if ((v285 < 4u32)) {
								(v249, v250, v251) = (v285, v271, v273);
								continue 'l4;
							} else {
								(v275, v276) = (v273, v271);
								break 'b5;
							}
						} else {
							(v275, v276) = (v273, v271);
							break 'b5;
						}
					} else {
						(v275, v276) = (v273, v271);
						break 'b5;
					}
				}
			} else {
				(v275, v276) = (splat(0u32 as u32), v237);
				break 'b5;
			}
		}
		'b14: {
			v277 = fla((fp as u64).wrapping_add(9472), 4);
			v279 = ((v236 as u64)).wrapping_mul(4u64);
			v477 = v279.wrapping_shl(5u64 as u32);
			{ let v = v275; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v477 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v477 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			if v238 {
				v293 = v236.wrapping_add(1u32);
				if v238 {
					if ((v293 < 16u32)) {
						(v236, v237) = (v293, v276);
						continue 'l1;
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		'b21: {
			v242 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
			v245 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v242);
			v246 = and_r(v11, v245);
			v247 = any(&v246);
			if v247 {
				v301 = fla((fp as u64).wrapping_add(11264), 4);
				{ let v = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))); r += 1; } R(_o) }); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v246, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v304 = fla((fp as u64).wrapping_add(11392), 4);
				{ let v = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11392)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v246, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11392)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v309 = 16u32;
				break 'b21;
			} else {
				v309 = 16u32;
				break 'b21;
			}
		}
		'l21: loop {
			'b26: {
				v312 = ((v309.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
				v479 = v312.wrapping_shl(5u64 as u32);
				v313 = add64(v277, splat64(v479 as u64));
				v314 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v479 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v315 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v314.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v317 = orr_r(v315, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v314.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v318 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v479 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v319 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v318.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v322 = eor_r(v317, orr_r(v319, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v318.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
				v323 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v479 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v325 = eor_r(v322, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v323.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v328 = ((v309.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
				v481 = v328.wrapping_shl(5u64 as u32);
				v329 = add64(v277, splat64(v481 as u64));
				v330 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v481 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v331 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v330.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v333 = orr_r(v331, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v330.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v334 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v481 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v335 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v334.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v338 = eor_r(v333, orr_r(v335, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v334.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
				v339 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v481 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v341 = eor_r(v338, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v339.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v343 = ((v309 as u64)).wrapping_mul(4u64);
				v483 = v343.wrapping_shl(5u64 as u32);
				v344 = add64(v277, splat64(v483 as u64));
				v347 = ((v309.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
				v485 = v347.wrapping_shl(5u64 as u32);
				v349 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v485 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v350 = add_r(v349, v325);
				v353 = ((v309.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
				v487 = v353.wrapping_shl(5u64 as u32);
				v355 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v487 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(add_r(v350, v355), v341); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v483 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v483 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if v238 {
					v377 = v309.wrapping_add(1u32);
					if v238 {
						if ((v377 < 64u32)) {
							v309 = v377;
							continue 'l21;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					break 'b26;
				}
			}
			v360 = add64(v475, splat64(0u64 as u64));
			v361 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v362 = add64(v475, splat64(128u64 as u64));
			v363 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v364 = add64(v475, splat64(256u64 as u64));
			v365 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v366 = add64(v475, splat64(384u64 as u64));
			v367 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v368 = add64(v475, splat64(512u64 as u64));
			v369 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v370 = add64(v475, splat64(640u64 as u64));
			v371 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v372 = add64(v475, splat64(768u64 as u64));
			v373 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v374 = add64(v475, splat64(896u64 as u64));
			v375 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v369, v371, v373, v375, 0u32, v361, v363, v365, v367);
			'l29: loop {
				'b34: {
					v394 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v396 = orr_r(v394, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v397 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v400 = eor_r(v396, orr_r(v397, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
					v401 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v404 = eor_r(v400, orr_r(v401, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
					v405 = and_r(v385, v386);
					v408 = eor_r(v405, and_r(mvn_r(v385), v387));
					v410 = add_r(add_r(v388, v404), v408);
					v412 = ((v389 as u64)).wrapping_mul(4u64);
					v414 = (((v106.wrapping_add(v412) as u64)) as *const u32).read_unaligned();
					v415 = add_r(v410, splat(v414 as u32));
					v497 = v412.wrapping_shl(5u64 as u32);
					v417 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v497 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v418 = add_r(v415, v417);
					v419 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v421 = orr_r(v419, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v422 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v425 = eor_r(v421, orr_r(v422, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
					v426 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v429 = eor_r(v425, orr_r(v426, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
					v430 = and_r(v390, v391);
					v432 = eor_r(v430, and_r(v390, v392));
					v434 = eor_r(v432, and_r(v391, v392));
					v435 = add_r(v393, v418);
					v437 = add_r(add_r(v418, v429), v434);
					if v238 {
						v464 = v389.wrapping_add(1u32);
						if v238 {
							if ((v464 < 64u32)) {
								(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v435, v385, v386, v387, v464, v437, v390, v391, v392);
								continue 'l29;
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					} else {
						break 'b34;
					}
				}
				v439 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v439, v437); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v442 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v442, v390); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v445 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v445, v391); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v448 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v448, v392); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v451 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v451, v435); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v454 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v454, v385); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v457 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v457, v386); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v460 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v460, v387); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				return ;
			}
		}
	}
}

/// `wv_rbound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8394e9324fca47c0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v59: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v69: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v116: u32;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v95: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v108: R<2>;
	let mut v103: u64;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v210: R<4>;
	let mut v212: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v228: u64;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v255: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v273: R<2>;
	let mut v284: R<4>;
	let mut v286: R<4>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v294: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<4>;
	let mut v321: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v347: R<4>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v336: R<2>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v33 = add_r(a1, splat(4u32 as u32));
		v36 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v1, v33), 1);
		v37 = i99181a855574700e(cx, fp.wrapping_add(36352), v1, v26, v36);
		v38 = add_r(a1, splat(12u32 as u32));
		v40 = add64(splat64(v28 as u64), cat_w(v38, R([vdupq_n_u32(0); 2])));
		v41 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v1, v38), 1);
		v43 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v41.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v45 = ceq_r(v37, splat(4294967295u32 as u32));
		v46 = and_r(v1, v45);
		v47 = bic_r(v1, v46);
		v48 = any(&v47);
		if v48 {
			'b8: {
				v51 = ceq_r(v43, splat(2u32 as u32));
				v52 = and_r(v47, v51);
				v53 = bic_r(v47, v51);
				v54 = any(&v52);
				if v54 {
					'b9: {
						v59 = a0.wrapping_add(208u64);
						v60 = i34d4f18d5acc9d2f(cx, fp.wrapping_add(36352), v52, v26, v59, v37);
						v62 = cne_r(v60, splat(4294967295u32 as u32));
						v63 = and_r(v52, v62);
						v64 = any(&v63);
						if v64 {
							v71 = (fp as u64).wrapping_add(36352);
							core::ptr::copy((v59 as u64) as *const u8, (v71 as u64) as *mut u8, 56);
							v73 = (fp as u64).wrapping_add(36360);
							v74 = (((v73 as u64)) as *const u64).read_unaligned();
							v76 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v60));
							v79 = ldg_u32_o((0u64.wrapping_add((v74 as u64))) as *const u8, ix_on(v63, v76), 1);
							v80 = i274addb51d01e067(cx, fp.wrapping_add(36352), v63, v59, v60);
							v82 = clt_r(v79, v80);
							v83 = bic_r(v63, v82);
							v86 = bsl_r(v63, bsl_r(v83, splat(0u32 as u32), sub_r(v80, v79)), splat(0u32 as u32));
							v87 = orr_r(v46, v63);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v46, splat(0u32 as u32));
							break 'b9;
						}
					}
					v92 = bic_r(v52, v90);
					v93 = any(&v92);
					if v93 {
						'b22: {
							v95 = (fp as u64).wrapping_add(36352);
							core::ptr::copy((v59 as u64) as *const u8, (v95 as u64) as *mut u8, 56);
							v97 = (fp as u64).wrapping_add(36392);
							v98 = (((v97 as u64)) as *const u32).read_unaligned();
							v99 = (v98 <= 1u32);
							if v99 {
								v108 = splat(if v99 { u32::MAX } else { 0 });
								break 'b22;
							} else {
								v103 = (fp as u64).wrapping_add(36396);
								v104 = (((v103 as u64)) as *const u32).read_unaligned();
								v106 = bsl_r(v92, splat(if ((v104 == 2u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v108 = v106;
								break 'b22;
							}
						}
						v110 = ceq_r(v108, R([vdupq_n_u32(0); 2]));
						v111 = and_r(v92, v110);
						v112 = bsl_r(v111, splat(0u32 as u32), v91);
						v113 = orr_r(v90, v111);
						(v67, v68) = (v112, v113);
						break 'b8;
					} else {
						(v67, v68) = (v91, v90);
						break 'b8;
					}
				} else {
					(v67, v68) = (splat(0u32 as u32), v46);
					break 'b8;
				}
			}
			'b16: {
				v69 = any(&v53);
				if v69 {
					'b19: {
						v116 = (((v30.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v123 = (((v30.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v116.wrapping_mul(v32).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v125 = i529b1eebd93d36b4(cx, fp.wrapping_add(36352), v53, a0, v37, v43, ((v123 as i32)));
						v127 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(36352), v53, v26, a0.wrapping_add(208u64), v37);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v53, v129);
						v131 = bic_r(v53, v129);
						v132 = any(&v130);
						if v132 {
							v140 = ia58d5371c149d4c1(cx, fp.wrapping_add(36352), v130, a0, a1, v127);
							v143 = v140;
							break 'b19;
						} else {
							v143 = splat(v12 as u32);
							break 'b19;
						}
					}
					v144 = bsl_r(v131, splat(0u32 as u32), v143);
					v146 = ceq_r(v125, splat(4294967295u32 as u32));
					v147 = and_r(v53, v146);
					v148 = bsl_r(v147, v144, v67);
					v149 = orr_r(v68, v147);
					v150 = bic_r(v53, v149);
					v151 = any(&v150);
					if v151 {
						'b30: {
							v153 = ceq_r(v43, splat(4u32 as u32));
							v154 = v153;
							v155 = and_r(v150, v154);
							v156 = any(&v155);
							if v156 {
								v162 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v37), splat(2u32 as u32))));
								v165 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v155, v162), 1);
								v167 = bsl_r(v155, ceq_r(v165, splat(4294967295u32 as u32)), v153);
								v170 = v167;
								break 'b30;
							} else {
								v170 = v153;
								break 'b30;
							}
						}
						v171 = v170;
						v172 = and_r(v150, v171);
						v173 = bsl_r(v172, splat(0u32 as u32), v148);
						v174 = orr_r(v149, v172);
						v175 = bic_r(v150, v174);
						v176 = any(&v175);
						if v176 {
							v178 = fla((fp as u64).wrapping_add(10752), 376);
							v179 = fla((fp as u64).wrapping_add(22784), 376);
							i01191e7421984b0f(cx, fp.wrapping_add(36352), v175, a0, a1, v37, v125);
							v181 = fla((fp as u64).wrapping_add(71680), 376);
							cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(71680), &v175, 376);
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(22784), &v175, 376);
							i78b9330e3936dd61(cx, fp.wrapping_add(36352), v175, splat64(a0 as u64), v178, a1, v37, v127);
							v185 = i68ad18fdf305cc0e(cx, fp.wrapping_add(36352), v175, v178);
							v187 = bsl_r(v175, add_r(v185, v144), v173);
							v188 = orr_r(v174, v175);
							(v135, v136) = (v188, v187);
							break 'b16;
						} else {
							(v135, v136) = (v174, v173);
							break 'b16;
						}
					} else {
						(v135, v136) = (v149, v148);
						break 'b16;
					}
				} else {
					(v135, v136) = (v68, v67);
					break 'b16;
				}
			}
			v137 = bic_r(v47, v135);
			v138 = any(&v137);
			if v138 {
				'b29: {
					v191 = mul_r(splat(8u32 as u32), v37);
					v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v191, splat(2u32 as u32))));
					v197 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v137, v194), 1);
					v200 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v191, splat(3u32 as u32))));
					v203 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v137, v200), 1);
					v204 = ceq_r(v197, splat(4294967295u32 as u32));
					v205 = v204;
					v206 = bic_r(v137, v205);
					v207 = any(&v206);
					if v207 {
						v210 = fla((fp as u64).wrapping_add(42240), 80);
						ib456cca0e4dcbdbf(cx, fp.wrapping_add(45568), v206, a0, v197);
						v212 = fla((fp as u64).wrapping_add(54272), 80);
						cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v206, 80);
						v215 = ld_u32(((fp as u64).wrapping_add(42240).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v216 = bsl_r(v206, v215, splat(0u32 as u32));
						v219 = v216;
						break 'b29;
					} else {
						v219 = splat(0u32 as u32);
						break 'b29;
					}
				}
				'b37: {
					v220 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v137, v38), 1);
					v224 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v220.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
					v225 = bic_r(v137, v224);
					v226 = bsl_r(v225, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v227 = if6f653ea3f293055(cx, fp.wrapping_add(36352), v137, a0);
					v228 = a0.wrapping_add(208u64);
					v229 = i4c87dfcee3c71876(cx, fp.wrapping_add(36352), v137, v228, v226, v227);
					v231 = i4c87dfcee3c71876(cx, fp.wrapping_add(36352), v137, v228, sub_r(R([vdupq_n_u32(0); 2]), v226), v227);
					v233 = ceq_r(v203, splat(4294967295u32 as u32));
					v234 = and_r(v137, v233);
					v235 = any(&v234);
					if v235 {
						v239 = orr_r(v204, ceq_r(v231, R([vdupq_n_u32(0); 2])));
						v240 = and_r(v234, v239);
						v241 = bsl_r(v240, splat(0u32 as u32), v136);
						v242 = orr_r(v135, v240);
						v243 = bic_r(v234, v242);
						v244 = any(&v243);
						if v244 {
							v252 = fla((fp as u64).wrapping_add(11776), 376);
							v253 = fla((fp as u64).wrapping_add(23808), 376);
							i7888dccf5d0f6cd9(cx, fp.wrapping_add(36352), v243, a0, v197);
							v255 = fla((fp as u64).wrapping_add(54272), 376);
							cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(54272), &v243, 376);
							cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23808), &v243, 376);
							v258 = i68ad18fdf305cc0e(cx, fp.wrapping_add(36352), v243, v252);
							v259 = bsl_r(v243, v258, v241);
							v260 = orr_r(v242, v243);
							(v247, v248) = (v260, v259);
							break 'b37;
						} else {
							(v247, v248) = (v242, v241);
							break 'b37;
						}
					} else {
						(v247, v248) = (v135, v136);
						break 'b37;
					}
				}
				v249 = bic_r(v137, v247);
				v250 = any(&v249);
				if v250 {
					'b44: {
						v263 = v229;
						v264 = and_r(v249, v263);
						v265 = bic_r(v249, v263);
						v266 = any(&v264);
						if v266 {
							'b45: {
								v269 = bic_r(v264, v233);
								v270 = any(&v269);
								if v270 {
									v284 = fla((fp as u64).wrapping_add(42240), 80);
									ib456cca0e4dcbdbf(cx, fp.wrapping_add(45568), v269, a0, v203);
									v286 = fla((fp as u64).wrapping_add(54272), 80);
									cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v269, 80);
									v289 = ld_u32(((fp as u64).wrapping_add(42240).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v290 = bsl_r(v269, v289, splat(0u32 as u32));
									v293 = v290;
									break 'b45;
								} else {
									v293 = splat(0u32 as u32);
									break 'b45;
								}
							}
							v294 = sub_r(v293, v219);
							v273 = v294;
							break 'b44;
						} else {
							v273 = splat(v12 as u32);
							break 'b44;
						}
					}
					v274 = bsl_r(v265, splat(0u32 as u32), v273);
					v277 = orr_r(v204, ceq_r(v231, R([vdupq_n_u32(0); 2])));
					v278 = and_r(v249, v277);
					v279 = bsl_r(v278, v274, v248);
					v280 = orr_r(v247, v278);
					v281 = bic_r(v249, v280);
					v282 = any(&v281);
					if v282 {
						(v298, v299) = (v281, v203);
						'l48: loop {
							'b53: {
								v300 = any(&v298);
								if v300 {
									v311 = cne_r(v299, splat(4294967295u32 as u32));
									v314 = and_r(v311, cne_r(v299, v197));
									v315 = and_r(v298, v314);
									v316 = any(&v315);
									if v316 {
										v319 = fla((fp as u64).wrapping_add(12288), 80);
										ib456cca0e4dcbdbf(cx, fp.wrapping_add(36352), v315, a0, v299);
										v321 = fla((fp as u64).wrapping_add(45056), 80);
										cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(45056), &v315, 80);
										v324 = ld_u32(((fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v325 = bsl_r(v315, v324, v299);
										v326 = bic_r(v315, v280);
										(v298, v299) = (v326, v325);
										continue 'l48;
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v303 = cne_r(v299, v197);
							v304 = and_r(v281, v303);
							v306 = bsl_r(v304, add_r(v274, v219), v279);
							v307 = orr_r(v280, v304);
							v308 = bic_r(v281, v307);
							v309 = any(&v308);
							if v309 {
								(v331, v332, v333) = (v308, v203, v274);
								'l56: loop {
									'b61: {
										v334 = any(&v331);
										if v334 {
											v339 = cne_r(v332, v197);
											v340 = and_r(v331, v339);
											v341 = any(&v340);
											if v341 {
												v344 = fla((fp as u64).wrapping_add(12288), 80);
												v345 = fla((fp as u64).wrapping_add(14848), 80);
												ib456cca0e4dcbdbf(cx, fp.wrapping_add(36352), v340, a0, v332);
												v347 = fla((fp as u64).wrapping_add(45056), 80);
												cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(45056), &v340, 80);
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(14848), &v340, 80);
												v351 = ld_u32(((fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v352 = ib43c08829b080cd1(cx, fp.wrapping_add(36352), v340, v344);
												v354 = bsl_r(v340, add_r(v333, v352), v333);
												v355 = bsl_r(v340, v351, v332);
												v356 = bic_r(v340, v307);
												(v331, v332, v333) = (v356, v355, v354);
												continue 'l56;
											} else {
												break 'b61;
											}
										} else {
											break 'b61;
										}
									}
									v336 = bsl_r(v308, v333, v306);
									v57 = v336;
									break 'b5;
								}
							} else {
								v57 = v306;
								break 'b5;
							}
						}
					} else {
						v57 = v279;
						break 'b5;
					}
				} else {
					v57 = v248;
					break 'b5;
				}
			} else {
				v57 = v136;
				break 'b5;
			}
		} else {
			v57 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v57;
}

/// `po_arity`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i83c73b4413236a68(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = iaeb3cc5c5793133b(cx, fp.wrapping_add(11776), v0, a0, v5, v6, a2);
	v8 = id1b79f185dfcb2f9(cx, fp.wrapping_add(11776), v0, splat64(a0 as u64), v5, v6, v7);
	return v8;
}

/// `rr_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i83e4ebfbbb0d2230(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<4>;
	let mut v135: bool;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v148: R<2>;
	'b5: {
		v5 = k;
		v151 = fla((fp as u64).wrapping_add(0), 4);
		v152 = (fp as u64).wrapping_add(0);
		v153 = a2.wrapping_sub(v152);
		v154 = add64(v151, splat64(v153 as u64));
		v21 = i37095b1c0b0ad295(cx, fp.wrapping_add(5120), v5, a0, a1);
		v24 = cne_r(and_r(v21, splat(65535u32 as u32)), splat(44u32 as u32));
		v25 = and_r(v5, v24);
		v26 = bic_r(v5, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla((fp as u64).wrapping_add(4608), 4);
			zrow((fp as u64).wrapping_add(4608), &v26, 24);
			v31 = lda_u64(a0, v26);
			{ let v: R<4> = v31; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v26, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v26, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v33 = fla((fp as u64).wrapping_add(4864), 4);
			v34 = add64(a0, splat64(8u64 as u64));
			v35 = lda_u64(v34, v26);
			v36 = add64(a0, splat64(40u64 as u64));
			v37 = lda_u64(v34, v26);
			v38 = i106d41b403b7ff9e(cx, fp.wrapping_add(6656), v26, v35, v36, v37, a1);
			{ let v = v38; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4864)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v26, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4864)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v40 = fla((fp as u64).wrapping_add(4992), 4);
			v41 = lda_u64(v34, v26);
			v42 = lda_u64(v34, v26);
			v43 = i6eec3df48527a644(cx, fp.wrapping_add(6656), v26, v41, v36, v42, a1);
			{ let v = v43; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4992)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v26, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4992)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v45 = fla((fp as u64).wrapping_add(5120), 4);
			{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v26, v, |j| (((fp as u64).wrapping_add(5120)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
			v47 = fla((fp as u64).wrapping_add(5632), 4);
			cpyw((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(4608), &v26, 24);
			v49 = fla((fp as u64).wrapping_add(1536), 4);
			cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(5632), &v26, 24);
			v52 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v54 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v56 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v57 = clt_r(v54, v56);
			v58 = v57;
			v59 = and_r(v26, v58);
			v61 = add64(v52, cat_w(v54, R([vdupq_n_u32(0); 2])));
			v62 = lda_u8(v61, v59);
			v65 = and_r(v57, ceq_r(v62, splat((45i64 as i32) as u32)));
			v66 = lda_u8(v61, v59);
			v68 = ceq_r(v66, splat((45i64 as i32) as u32));
			v69 = v68;
			v70 = bic_r(v59, v69);
			v71 = lda_u8(v61, v70);
			v76 = and_r(v57, orr_r(v68, ceq_r(v71, splat((43i64 as i32) as u32))));
			v77 = and_r(v26, v76);
			v79 = bsl_r(v77, add_r(v54, splat(1u32 as u32)), v54);
			v81 = ceq_r(v79, v56);
			v82 = and_r(v26, v81);
			v83 = orr_r(v25, v82);
			v84 = bic_r(v26, v83);
			v85 = any(&v84);
			if v85 {
				v90 = v65;
				v91 = bic_r(v84, v90);
				v92 = bsl_w(v91, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v95, v96, v97, v98, v99) = (v84, v79, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v83);
				'l6: loop {
					'b11: {
						v100 = any(&v95);
						if v100 {
							v109 = clt_r(v96, v56);
							v110 = and_r(v95, v109);
							v111 = any(&v110);
							if v111 {
								v116 = lda_u8(add64(v52, cat_w(v96, R([vdupq_n_u32(0); 2]))), v110);
								v118 = sub_r(v116, splat(48u32 as u32));
								v119 = cgt_r(v118, splat(9u32 as u32));
								v120 = v119;
								v121 = bic_r(v110, v120);
								v122 = cat_w(v118, R([vdupq_n_u32(0); 2]));
								v123 = sub64(v92, v122);
								v127 = orr_r(v119, lt64(({ let w0 = l64(v123); let w1 = l64(splat64(10u64 as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)) / ((w1[j] as u64))) as u64); j += 1; } _o }) }), v97));
								v128 = and_r(v110, v127);
								v129 = bsl_r(v128, splat(if false { u32::MAX } else { 0 }), v98);
								v130 = orr_r(v99, v128);
								v131 = bic_r(v110, v130);
								v134 = bsl_w(v131, add64(mul64(v97, splat64(10u64 as u64)), v122), v97);
								v135 = any(&v131);
								if v135 {
									v139 = bsl_r(v131, add_r(v96, splat(1u32 as u32)), v96);
									(v95, v96, v97, v98, v99) = (v131, v139, v134, v129, v130);
									continue 'l6;
								} else {
									(v102, v103, v104) = (v130, v134, v129);
									break 'b11;
								}
							} else {
								(v102, v103, v104) = (v99, v97, v98);
								break 'b11;
							}
						} else {
							(v102, v103, v104) = (v99, v97, v98);
							break 'b11;
						}
					}
					v105 = bic_r(v84, v102);
					v106 = any(&v105);
					if v106 {
						v142 = bic_r(v105, v90);
						v144 = sub64(splat64(0u64 as u64), v103);
						{ let v: R<4> = bsl_w(v142, v103, v144); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v148 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v104);
						v88 = v148;
						break 'b5;
					} else {
						v88 = v104;
						break 'b5;
					}
				}
			} else {
				v88 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v88 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v88;
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84059288daa0d5e7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v23: i32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v128: bool;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v23 = 0i32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
		v33 = lda_u32_o(add64(v29, v31), v3);
		v36 = ceq_r(and_r(v33, splat(536870912u32 as u32)), splat(0u32 as u32));
		v37 = and_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			v40 = i176ccc56a720a5b9(cx, fp.wrapping_add(11776), v37, a0, a1, a2, a3, a4, false);
			(v43, v44) = (v37, v40);
			break 'b3;
		} else {
			(v43, v44) = (v13, splat(v14 as u32));
			break 'b3;
		}
	}
	'b8: {
		v45 = bic_r(v3, v43);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u64(v28, v45);
			v50 = lda_u32_o(add64(v48, v31), v45);
			v52 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
			v54 = lda_u64(add64(a0, splat64(184u64 as u64)), v45);
			v55 = lda_u64(v28, v45);
			v59 = lda_u32_o(add64(v55, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v60 = i7baeab61bf5819cd(cx, fp.wrapping_add(11776), v45, v54, v59);
			v62 = ceq_r(v60, splat(4294967295u32 as u32));
			v63 = and_r(v45, v62);
			v64 = bsl_r(v63, splat(0u32 as u32), v44);
			v65 = orr_r(v43, v63);
			v66 = bic_r(v45, v65);
			v67 = any(&v66);
			if v67 {
				'b11: {
					v73 = ceq_r(v52, splat(2u32 as u32));
					v74 = and_r(v66, v73);
					v75 = any(&v74);
					if v75 {
						v78 = i176ccc56a720a5b9(cx, fp.wrapping_add(11776), v74, a0, a1, a2, a3, a4, true);
						v79 = bsl_r(v74, v78, v64);
						v80 = orr_r(v65, v74);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v65, v64);
						break 'b11;
					}
				}
				v85 = bic_r(v66, v83);
				v86 = any(&v85);
				if v86 {
					'b16: {
						v88 = i176ccc56a720a5b9(cx, fp.wrapping_add(11776), v85, a0, a1, a2, a3, a4, false);
						if a2 {
							v91 = cgt_r(v88, splat(0u32 as u32));
							v94 = v91;
							break 'b16;
						} else {
							v94 = splat(if a2 { u32::MAX } else { 0 });
							break 'b16;
						}
					}
					'b19: {
						v95 = v94;
						v96 = bic_r(v85, v95);
						v97 = any(&v96);
						if v97 {
							v99 = if2b437a371ecfb80(cx, fp.wrapping_add(11776), v96, a0, a1);
							v101 = bsl_r(v96, ceq_r(v99, R([vdupq_n_u32(0); 2])), v94);
							v104 = v101;
							break 'b19;
						} else {
							v104 = v94;
							break 'b19;
						}
					}
					v105 = v104;
					v106 = and_r(v85, v105);
					v107 = bsl_r(v106, v88, v84);
					v108 = orr_r(v83, v106);
					v109 = bic_r(v85, v108);
					v110 = any(&v109);
					if v110 {
						'b26: {
							v113 = ceq_r(v52, splat(4u32 as u32));
							v114 = and_r(v109, v113);
							v115 = bic_r(v109, v113);
							v116 = any(&v114);
							if v116 {
								'b27: {
									v119 = ia6427aa03ce36e86(cx, fp.wrapping_add(11776), v114, a0, v60, splat(1u32 as u32), splat((1i64 as i32) as u32));
									v120 = if485c2201adcbe67(cx, fp.wrapping_add(11776), v114, a0, a1, v60, v119, splat(4294967295u32 as u32), splat(4294967295u32 as u32));
									v121 = ceq_r(v120, R([vdupq_n_u32(0); 2]));
									v122 = v121;
									v123 = and_r(v114, v122);
									v124 = any(&v123);
									if v124 {
										v130 = ia6427aa03ce36e86(cx, fp.wrapping_add(11776), v123, a0, v60, splat(0u32 as u32), splat((1i64 as i32) as u32));
										v131 = if485c2201adcbe67(cx, fp.wrapping_add(11776), v123, a0, a1, v60, v130, splat(4294967295u32 as u32), splat(4294967295u32 as u32));
										v133 = bsl_r(v123, ceq_r(v131, R([vdupq_n_u32(0); 2])), v121);
										v136 = v133;
										break 'b27;
									} else {
										v136 = v121;
										break 'b27;
									}
								}
								v137 = and_r(v136, splat(1));
								v127 = v137;
								break 'b26;
							} else {
								v127 = splat(v23 as u32);
								break 'b26;
							}
						}
						'b30: {
							v128 = any(&v115);
							if v128 {
								v139 = add64(a0, splat64(192u64 as u64));
								v140 = lda_u64(v139, v115);
								v141 = lda_u64(v139, v115);
								v143 = lda_u32(add64(a0, splat64(200u64 as u64)), v115);
								v145 = lda_u32_o(add64(v141, splat64(324u64 as u64)), v115);
								v152 = lda_u32_o(add64(v140, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v145, v143), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v115);
								v154 = ia6427aa03ce36e86(cx, fp.wrapping_add(11776), v115, a0, v60, v52, v152);
								v155 = if485c2201adcbe67(cx, fp.wrapping_add(11776), v115, a0, a1, v60, v154, splat(4294967295u32 as u32), splat(4294967295u32 as u32));
								v158 = bsl_r(v115, and_r(ceq_r(v155, R([vdupq_n_u32(0); 2])), splat(1)), v127);
								v161 = v158;
								break 'b30;
							} else {
								v161 = v127;
								break 'b30;
							}
						}
						'b33: {
							v163 = cne_r(v161, R([vdupq_n_u32(0); 2]));
							v164 = and_r(v109, v163);
							v165 = bic_r(v109, v163);
							v166 = any(&v164);
							if v166 {
								v168 = ie259242a20ae1836(cx, fp.wrapping_add(11776), v164, a0, a1, splat(2147483647u32 as u32), splat((1i64 as i32) as u32), a3, a4, v88);
								v171 = v168;
								break 'b33;
							} else {
								v171 = splat(v14 as u32);
								break 'b33;
							}
						}
						v173 = bsl_r(v109, bsl_r(v165, v88, v171), v107);
						v70 = v173;
						break 'b8;
					} else {
						v70 = v107;
						break 'b8;
					}
				} else {
					v70 = v84;
					break 'b8;
				}
			} else {
				v70 = v64;
				break 'b8;
			}
		} else {
			v70 = v44;
			break 'b8;
		}
	}
	return v70;
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84086fe919ceb02c(cx: Cx) {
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
	i965471652fefec9c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `po_rel`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i840c53e2de854b18(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v8: R<4>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = i2fac7c79cfd68aa1(cx, fp.wrapping_add(11776), v0, a0, v5, v6, a2);
	v8 = iaebc3c2448b26a7f(cx, fp.wrapping_add(11776), v0, splat64(a0 as u64), v5, v6, v7);
	return v8;
}

/// `layer_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i841100fc9a10d192(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v16: R<2>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v122: u64;
	let mut v123: bool;
	let mut v126: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v81: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v86: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	v16 = k;
	v37 = if4d177b29973b08b(cx, fp.wrapping_add(11264), v16, a0, a1);
	v38 = ia238f23fa9a9e89a(cx, fp.wrapping_add(11264), v16, a0);
	v40 = (((v37.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v40 == 810440018u32)) {
		'b7: {
			v44 = (((v37.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v45 = (v44 == 809911634u32);
			if v45 {
				v66 = (((v37.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v67 = (v66 > 0u32);
				v70 = v67;
				break 'b7;
			} else {
				v70 = v45;
				break 'b7;
			}
		}
		'b13: {
			if v70 {
				v73 = (((v37.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v76 = v73;
				break 'b13;
			} else {
				v76 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v77 = ib1d32e6cdf313589(cx, fp.wrapping_add(11264), v16, a0, v76);
			v79 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v81 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v79 < v81)) {
				v86 = v79;
				break 'b19;
			} else {
				v86 = v81;
				break 'b19;
			}
		}
		v87 = v77.wrapping_add(v86);
		v88 = v37.wrapping_add(344u64);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		v91 = (((v37.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v92 = v88.wrapping_add(48u64);
		v93 = (fp as u64).wrapping_add(8704);
		(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v92);
		(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v93.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v93.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v93.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v87);
		(((v93.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v76);
		(((v93.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v89);
		(((v93.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v91);
		(((v93.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v93.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	} else {
		'b8: {
			v48 = (((v37.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v50 = v37.wrapping_add(((v48 as u64)));
			v52 = (((v37.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v54 = v37.wrapping_add(((v52 as u64)));
			v56 = (((v37.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v58 = v37.wrapping_add(((v56 as u64)));
			v60 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v62 = (((v37.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v63 = (v62 != 0u32);
			if v63 {
				v122 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v123 = (v122 != 0u64);
				v126 = v123;
				break 'b8;
			} else {
				v126 = v63;
				break 'b8;
			}
		}
		'b14: {
			if v126 {
				v129 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v131 = v37.wrapping_add(((v129 as u64)));
				v134 = v131;
				break 'b14;
			} else {
				v134 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v135 = ie2f227ac5a57882d(cx, fp.wrapping_add(11264), v16, v37);
			v137 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v137 & 64u32)) != 0u32)) {
				v142 = (((v50.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v145 = v142;
				break 'b20;
			} else {
				v145 = 4294967295u32;
				break 'b20;
			}
		}
		v146 = v37.wrapping_add(432u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v149 = (((v37.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v150 = v146.wrapping_add(48u64);
		v151 = (fp as u64).wrapping_add(8704);
		(((v151.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v50);
		(((v151.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v54);
		(((v151.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v58);
		(((v151.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v150);
		(((v151.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v134);
		(((v151.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v62);
		(((v151.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v60);
		(((v151.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v135);
		(((v151.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v145);
		(((v151.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v151.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v151.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v151.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	}
}

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i842513ba3b76de2a(cx: Cx) {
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
	i9721fab79e257b99(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84abe53036b4510b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i4081054453975a81(cx, fp.wrapping_add(3072), v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32_o(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i5b2b9be2d0159a11(cx, fp.wrapping_add(0), v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `ch_pv_head_agg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84c2f01f7d25da3c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v11 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
		v13 = ceq_r(v11, splat(2u32 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v16 = any(&v14);
		if v16 {
			v19 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v19, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v14);
			v24 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v23.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v27 = v24;
			break 'b3;
		} else {
			v27 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v15, splat(0u32 as u32), v27);
}

/// `wv_xvalue`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84f4078fc9947af6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: u32;
	let mut v153: u32;
	let mut v154: i32;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u32;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = 0i64;
		v32 = (((a0.wrapping_add(232u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v41 = and_r(a1, splat(255u32 as u32));
		v43 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v47 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(253u32 as u32));
		v48 = and_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			v51 = add_r(splat(4u32 as u32), v41);
			v53 = (((v34.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v57 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v53.wrapping_mul(v36) as u32), v51)));
			v60 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v48, v57), 1);
			v62 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v60));
			v65 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v48, v62), 1);
			v66 = v65;
			(v69, v70) = (v48, v66);
			break 'b3;
		} else {
			(v69, v70) = (v10, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b8: {
		v71 = bic_r(v3, v69);
		v72 = any(&v71);
		if v72 {
			'b9: {
				v74 = v34.wrapping_add(324u64);
				v75 = (((v74 as u64)) as *const u32).read_unaligned();
				v82 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v75.wrapping_mul(v36).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v83 = ib421445d26c0911a(cx, fp.wrapping_add(12288), v71, v38, v82, v41);
				v84 = add_r(v83, splat(4u32 as u32));
				v87 = ldg_u32_o((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v71, v84), 1);
				v88 = i99181a855574700e(cx, fp.wrapping_add(12288), v71, v40, v87);
				v89 = add_r(v83, splat(12u32 as u32));
				v91 = add64(splat64(v38 as u64), cat_w(v89, R([vdupq_n_u32(0); 2])));
				v92 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v71, v89), 1);
				v96 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v92.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v97 = and_r(v71, v96);
				v98 = bic_r(v71, v96);
				v99 = any(&v97);
				if v99 {
					v105 = i34d4f18d5acc9d2f(cx, fp.wrapping_add(12288), v97, v40, a0.wrapping_add(208u64), v88);
					v108 = v105;
					break 'b9;
				} else {
					v108 = splat(v16 as u32);
					break 'b9;
				}
			}
			'b12: {
				v109 = bsl_r(v98, splat(4294967295u32 as u32), v108);
				v111 = cne_r(v109, splat(4294967295u32 as u32));
				v112 = and_r(v71, v111);
				v113 = any(&v112);
				if v113 {
					v115 = a0.wrapping_add(208u64);
					v116 = (fp as u64).wrapping_add(17920);
					core::ptr::copy((v115 as u64) as *const u8, (v116 as u64) as *mut u8, 56);
					v118 = (((v116 as u64)) as *const u64).read_unaligned();
					v119 = (fp as u64).wrapping_add(17952);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = add_r(splat(v120 as u32), v109);
					v125 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v118 as u64))) as *const u32, v121.0[r], v112.0[r]); r += 1; } R(_o) };
					v126 = ie57194e366189d18(cx, fp.wrapping_add(20480), v112, a0, v125);
					v127 = add_r(splat(4u32 as u32), v41);
					v128 = (((v74 as u64)) as *const u32).read_unaligned();
					v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v128.wrapping_mul(v36) as u32), v127)));
					v135 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v112, v132), 1);
					v136 = i76a67fe81132699f(cx, fp.wrapping_add(12288), v112, v126, v135, v43);
					v137 = bsl_w(v112, v136, v70);
					v138 = orr_r(v69, v112);
					(v141, v142) = (v138, v137);
					break 'b12;
				} else {
					(v141, v142) = (v69, v70);
					break 'b12;
				}
			}
			v143 = bic_r(v71, v141);
			v144 = any(&v143);
			if v144 {
				'b17: {
					v146 = (((v74 as u64)) as *const u32).read_unaligned();
					v153 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v146.wrapping_mul(v36).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v154 = (v153 as i32);
					v155 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v143, v89), 1);
					v158 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v155.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
					v159 = v158;
					v160 = and_r(v143, v159);
					v161 = any(&v160);
					if v161 {
						v164 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v160, v89), 1);
						v168 = bsl_r(v160, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), v158);
						v171 = v168;
						break 'b17;
					} else {
						v171 = v158;
						break 'b17;
					}
				}
				'b20: {
					v172 = v171;
					v173 = and_r(v143, v172);
					v175 = bsl_r(v173, splat(v154.wrapping_neg() as u32), splat(v154 as u32));
					v176 = add_r(splat(4u32 as u32), v41);
					v177 = (((v74 as u64)) as *const u32).read_unaligned();
					v181 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v177.wrapping_mul(v36) as u32), v176)));
					v184 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v143, v181), 1);
					v185 = a0.wrapping_add(208u64);
					v186 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(12288), v143, v40, v185, v88);
					v188 = cne_r(and_r(v184, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v191 = and_r(v188, cne_r(v186, splat(4294967295u32 as u32)));
					v192 = and_r(v143, v191);
					v193 = any(&v192);
					if v193 {
						v195 = ie59e9e06998d35be(cx, fp.wrapping_add(12288), v192, a0, v185, v186, v184, v43);
						v196 = bsl_w(v192, v195, v142);
						v197 = orr_r(v141, v192);
						(v200, v201) = (v197, v196);
						break 'b20;
					} else {
						(v200, v201) = (v141, v142);
						break 'b20;
					}
				}
				v202 = bic_r(v143, v200);
				v203 = any(&v202);
				if v203 {
					'b25: {
						v205 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v202, v89), 1);
						v207 = cne_r(and_r(v205, splat(536870912u32 as u32)), splat(0u32 as u32));
						v211 = and_r(v207, cne_r(and_r(v184, splat(1073741824u32 as u32)), splat(0u32 as u32)));
						v212 = and_r(v202, v211);
						v213 = any(&v212);
						if v213 {
							v216 = add_r(v83, splat(8u32 as u32));
							v219 = ldg_u32_o((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v212, v216), 1);
							v221 = ceq_r(v43, sub_r(v219, splat(1u32 as u32)));
							v224 = orr_r(v221, ceq_r(v184, splat(2147483647u32 as u32)));
							v225 = and_r(v212, v224);
							v226 = bsl_w(v225, splat64((0i64 as i64) as u64), v201);
							v227 = orr_r(v200, v225);
							v228 = bic_r(v212, v227);
							v230 = bsl_r(v228, sub_r(R([vdupq_n_u32(0); 2]), v175), v175);
							v232 = bsl_r(v228, and_r(v184, splat(1073741823u32 as u32)), v184);
							(v235, v236, v237, v238) = (v227, v230, v232, v226);
							break 'b25;
						} else {
							(v235, v236, v237, v238) = (v200, v175, v184, v201);
							break 'b25;
						}
					}
					v239 = bic_r(v202, v235);
					v240 = any(&v239);
					if v240 {
						v242 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v239, v89), 1);
						v245 = i14d16cbe77a6780b(cx, fp.wrapping_add(12288), v239, a0, v88, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v242.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), v236);
						v246 = i8e1c29b0acc39d0a(cx, fp.wrapping_add(12288), v239, a0, v40, v88, v245, v237, v43);
						v247 = bsl_w(v239, v246, v238);
						v102 = v247;
						break 'b8;
					} else {
						v102 = v238;
						break 'b8;
					}
				} else {
					v102 = v201;
					break 'b8;
				}
			} else {
				v102 = v142;
				break 'b8;
			}
		} else {
			v102 = v70;
			break 'b8;
		}
	}
	return v102;
}

/// `semi_change_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84fe16f045b55711(cx: Cx) {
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
	i2d17224a219f88b5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

