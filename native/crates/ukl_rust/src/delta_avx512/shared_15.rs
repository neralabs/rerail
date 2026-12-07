//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `intern_made_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32f11b45820898fe(cx: Cx) {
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
	i3ce339c17d6d7812(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32fb441d4a3564f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = ie0a7d106ed0db412(cx, fp.wrapping_add(3072), v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3316f0c04aeaafa8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<1>;
	let mut v24: u32;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	v1 = k;
	v24 = (!63u32);
	v27 = a0.wrapping_add(((((623u32 & v24)) as u64)));
	v30 = a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v31 = 4u32.wrapping_mul(a1);
	v34 = (64u32.wrapping_add(v31).wrapping_add(63u32) & v24);
	v37 = (v34.wrapping_add(v31).wrapping_add(63u32) & v24);
	v40 = (v37.wrapping_add(v31).wrapping_add(63u32) & v24);
	v42 = 4u32.wrapping_mul(v30.wrapping_add(1u32));
	v45 = (v40.wrapping_add(v42).wrapping_add(63u32) & v24);
	v48 = (v45.wrapping_add(v42).wrapping_add(63u32) & v24);
	v51 = (v48.wrapping_add(v31).wrapping_add(63u32) & v24);
	v54 = (v51.wrapping_add(v31).wrapping_add(63u32) & v24);
	v57 = (v54.wrapping_add(v31).wrapping_add(63u32) & v24);
	v59 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v62 = (v57.wrapping_add(v59).wrapping_add(63u32) & v24);
	v65 = (v62.wrapping_add(v31).wrapping_add(63u32) & v24);
	v68 = (v65.wrapping_add(v59).wrapping_add(63u32) & v24);
	v69 = fla((fp as u64).wrapping_add(3072), 64);
	v70 = add64(splat64(a2 as u64), v69);
	stj_u64(v1, splat64(v27 as u64), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(a1 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v30 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v34 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v37 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v40 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v45 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v48 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v51 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v54 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v57 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v62 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v65 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v68 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `named_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3361a8dbec681851(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v87: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: u64;
	let mut v92: u64;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: u32;
	let mut v69: R<1>;
	let mut v71: u64;
	let mut v94: u64;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v79: u32;
	v0 = k;
	v87 = fla((fp as u64).wrapping_add(0), 4);
	v88 = (fp as u64).wrapping_add(0);
	v89 = a3.wrapping_sub(v88);
	v90 = add64(v87, splat64(v89 as u64));
	v14 = fla((fp as u64).wrapping_add(7424), 4);
	zrow((fp as u64).wrapping_add(7424), &v0, 12);
	v17 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	{ let v = v17; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	v19 = fla((fp as u64).wrapping_add(7552), 4);
	v21 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
	{ let v = v21; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	v23 = fla((fp as u64).wrapping_add(7680), 4);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	{ let v = v25; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	(v28, v29) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v30 = any(&v0);
			if v30 {
				v32 = 0u32;
				'l4: loop {
					v33 = fla((fp as u64).wrapping_add(8448), 32);
					v35 = ((v32 as u64)).wrapping_mul(8u64);
					v36 = add64(v33, splat64(v35 as u64));
					v37 = lda_u64(a1, v0);
					v38 = lo::<1, 2>(v37);
					v40 = ((v28 as u64)).wrapping_mul(4u64);
					v92 = v40.wrapping_shl(5u64 as u32);
					v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424).wrapping_add((v92 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v44 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(10752), v0, a0, v38, a2, add_r(v42, splat(v32 as u32)));
					stj_u64(v0, v44, |j| (((fp as u64).wrapping_add(8448).wrapping_add((v35 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
					if v30 {
						v59 = v32.wrapping_add(1u32);
						if v30 {
							if ((v59 < 4u32)) {
								v32 = v59;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b12: {
			v48 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
			v49 = lo::<1, 2>(v48);
			v50 = fla((fp as u64).wrapping_add(8448), 32);
			v51 = fla((fp as u64).wrapping_add(9472), 12);
			v52 = i47fcdf996b38e6ef(cx, fp.wrapping_add(10752), v0, a0, v49, v50, v51);
			v53 = v52;
			v54 = and_r(v0, v53);
			v55 = any(&v54);
			if v55 {
				v69 = bsl_r(v54, orr_r(v29, splat(1u32.wrapping_shl(v28 as u32) as u32)), v29);
				v71 = ((v28 as u64)).wrapping_mul(4u64);
				v94 = v71.wrapping_shl(5u64 as u32);
				v72 = add64(v90, splat64(v94 as u64));
				v73 = ld_u32(((fp as u64).wrapping_add(9472)) as *const u8, iota(0), 12);
				{ let v = v73; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v89 as u64)).wrapping_add((v94 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v54, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v89 as u64)).wrapping_add((v94 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v77 = v69;
				break 'b12;
			} else {
				v77 = v29;
				break 'b12;
			}
		}
		if v30 {
			v79 = v28.wrapping_add(1u32);
			if v30 {
				if ((v79 < 3u32)) {
					(v28, v29) = (v79, v77);
					continue 'l1;
				} else {
					return v77;
				}
			} else {
				return v77;
			}
		} else {
			return v77;
		}
	}
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i336d5b7d0b746f8d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v16: i32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v42: u32;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v76: bool;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v83: bool;
	let mut v78: R<1>;
	let mut v112: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v18)) {
			(v22, v23) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v24 = i5db299ae1026003b(cx, fp.wrapping_add(7680), v4, a1, a2, v23);
				v26 = id3c63ca5a0079aac(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v22, v24);
				v27 = any(&v4);
				if v27 {
					v42 = v23.wrapping_add(1u32);
					if v27 {
						if ((v42 < v18)) {
							(v22, v23) = (v26, v42);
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
			v29 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v30 = if75d2e9ac962df83(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v29, 24301u64);
	v32 = (((v19.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v34 = v19.wrapping_add(((v32 as u64)));
	v36 = (((v19.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v38 = and_r((lo::<1, 2>(v30)), splat(v36 as u32));
	(v50, v51, v52, v53) = (v4, v38, splat(v16 as u32), v10);
	'l7: loop {
		'b15: {
			v57 = { let mut b = bits(&v50); let mut o = [0; 16]; if b != 0 { let _ix = words1(v51); let _ab: u64 = 0u64.wrapping_add((v34 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v50, v59);
			v61 = bsl_r(v60, splat((0i64 as i32) as u32), v52);
			v62 = orr_r(v53, v60);
			v63 = bic_r(v50, v62);
			v64 = any(&v63);
			if v64 {
				(v73, v74, v75) = (v63, 0u32, splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v76 = any(&v73);
						if v76 {
							'b25: {
								v83 = (v74 < v18);
								if v83 {
									v86 = bsl_r(v73, v75, splat(if v83 { u32::MAX } else { 0 }));
									v89 = v86;
									break 'b25;
								} else {
									v89 = splat(if v83 { u32::MAX } else { 0 });
									break 'b25;
								}
							}
							v90 = v89;
							v91 = and_r(v73, v90);
							v92 = any(&v91);
							if v92 {
								v95 = i76f3d0051a73f807(cx, fp.wrapping_add(7680), v91, v19, sub_r(v57, splat(1u32 as u32)), splat(v74 as u32));
								v96 = i5db299ae1026003b(cx, fp.wrapping_add(7680), v91, a1, a2, v74);
								v98 = bsl_r(v91, eq64(v95, v96), v75);
								v99 = bic_r(v91, v62);
								v100 = any(&v99);
								if v100 {
									v103 = v74.wrapping_add(1u32);
									(v73, v74, v75) = (v99, v103, v98);
									continue 'l14;
								} else {
									v78 = v98;
									break 'b22;
								}
							} else {
								v78 = v75;
								break 'b22;
							}
						} else {
							v78 = v75;
							break 'b22;
						}
					}
					v79 = v78;
					v80 = and_r(v63, v79);
					v81 = any(&v80);
					if v81 {
						v106 = i294856b2085aaf17(cx, fp.wrapping_add(7680), v80, v19, v51);
						v107 = bsl_r(v80, v106, v61);
						v108 = orr_r(v62, v80);
						(v68, v69) = (v108, v107);
						break 'b15;
					} else {
						(v68, v69) = (v62, v61);
						break 'b15;
					}
				}
			} else {
				(v68, v69) = (v62, v61);
				break 'b15;
			}
		}
		v70 = bic_r(v50, v68);
		v71 = any(&v70);
		if v71 {
			v112 = and_r(add_r(v51, splat(1u32 as u32)), splat(v36 as u32));
			if v71 {
				(v50, v51, v52, v53) = (v70, v112, v69, v68);
				continue 'l7;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33826cc5bcf28977(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v17: u32;
	let mut v50: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v50 = 1u32;
			break 'b3;
		} else {
			v25 = (a2.wrapping_shr(32u64 as u32) as u32);
			v28 = (v25 & v17.wrapping_add(((18446744073709551615u64 as u32))));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v43 = (((a0.wrapping_add(((v38.wrapping_add(v28.wrapping_shl(3u32 as u32)) as u64))) as u64)) as *const u64).read_unaligned();
			v44 = iccd6f69d0ddc8cf4(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			if ((((((((v43 & v44)) == v44)) as i32)) != (0i64 as i32))) {
				v50 = 1u32;
				break 'b3;
			} else {
				v50 = 0u32;
				break 'b3;
			}
		}
	}
	return v50;
}

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33925749a4526be1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v145: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u32;
	let mut v157: u32;
	let mut v159: u32;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 15] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = if762121b01fc084b(cx, fp.wrapping_add(20480), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = v71.wrapping_add(60u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v103, v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v127 = clt_r(v94, splat(v125 as u32));
					v128 = and_r(v103, v127);
					v129 = any(&v128);
					if v129 {
						v131 = v68.wrapping_add(8u64);
						v132 = (((v131 as u64)) as *const u32).read_unaligned();
						v133 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v128, v53, v132);
						v134 = (((v131 as u64)) as *const u32).read_unaligned();
						v135 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v128, v53, v134);
						v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
						stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v145 = (((v106 as u64)) as *const u32).read_unaligned();
					if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v151 = (((v68.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v152 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v103, v53, v151);
						v154 = (((v152.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v155 = 320u32.wrapping_add(v154);
						v157 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v159 = v155.wrapping_sub(v157).checked_div(4u32).unwrap_or(0);
						v162 = v159;
						break 'b18;
					} else {
						v162 = 0u32;
						break 'b18;
					}
				}
				v164 = clt_r(v94, splat(v162 as u32));
				v165 = and_r(v103, v164);
				v166 = any(&v165);
				if v166 {
					v168 = v68.wrapping_add(16u64);
					v169 = (((v168 as u64)) as *const u32).read_unaligned();
					v170 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v165, v53, v169);
					v171 = (((v168 as u64)) as *const u32).read_unaligned();
					v172 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v165, v53, v171);
					v174 = (((v172.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = add_r(splat(v174 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v170 as u64))) as *mut u8, v176, 1, v165, splat(0u32 as u32));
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

/// `ch_fn_entries`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3393178c14d374ee(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: u32;
	v0 = k;
	v13 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1));
	v14 = add_r(v13, splat(4u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = and_r(R([{ let r = 0usize; vshlq_u32(v17.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
	(v21, v22) = (1u32, v19);
	'l1: loop {
		'b6: {
			v24 = 4u32.wrapping_mul(1u32.wrapping_add(v21));
			v25 = add_r(v13, splat(v24 as u32));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = cne_r(v28, splat(0u32 as u32));
			v31 = and_r(R([{ let r = 0usize; vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(15u32 as u32));
			v34 = and_r(v29, cgt_r(v31, v22));
			v35 = and_r(v0, v34);
			v36 = bsl_r(v35, v31, v22);
			v37 = any(&v0);
			if v37 {
				v41 = v21.wrapping_add(1u32);
				if v37 {
					if ((v41 < 3u32)) {
						(v21, v22) = (v41, v36);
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
		return add_r(v36, splat(1u32 as u32));
	}
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34210cb36ee9a980(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: i64, a6: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<2>;
	v1 = k;
	v10 = (fp as u64).wrapping_add(6912);
	v11 = (fp as u64).wrapping_add(60416);
	i3ca1345d6d0bad49(cx, fp.wrapping_add(42496), v1, a0, a1, v10.wrapping_sub(v11));
	v14 = fla((fp as u64).wrapping_add(6912), 368);
	v15 = (l64(v14)[first(&v1) & 15] as u64);
	core::ptr::copy((v15 as u64) as *const u8, (v10 as u64) as *mut u8, 368);
	v17 = (fp as u64).wrapping_add(7216);
	(((v17 as u64)) as *mut u32).write_unaligned(2u32);
	v19 = (fp as u64).wrapping_add(7192);
	v20 = (a2 as u64);
	(((v19 as u64)) as *mut u64).write_unaligned(((v20 | (((a4 as u64)).wrapping_shl(4u64 as u32)))));
	v25 = (fp as u64).wrapping_add(7176);
	(((v25 as u64)) as *mut i64).write_unaligned(a3);
	v27 = (fp as u64).wrapping_add(7184);
	(((v27 as u64)) as *mut i64).write_unaligned(a5);
	v29 = fla((fp as u64).wrapping_add(30720), 368);
	cpy(at((fp as u64).wrapping_add(30720).wrapping_add((a6 as u64)), iota(0), 368), [(v10 as u64); 16], &v1, 368);
	return ;
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34451a7278878ad4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = ie319f9fccfae339a(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 16]; if b != 0 { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v25, splat(a2 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `house_probe_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34b60ba754545a82(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v9: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v114: R<1>;
	let mut v111: u32;
	let mut v112: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: u32;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v131: u64;
	let mut v133: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v128: R<1>;
	let mut v155: u32;
	let mut v157: u32;
	let mut v159: u32;
	let mut v164: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v171: R<1>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v172: u32;
	let mut v190: R<1>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v200: u32;
	let mut v203: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u64;
	let mut v224: u64;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v255: u32;
	let mut v263: u32;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v303: u32;
	let mut v280: u32;
	v9 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (fp as u64).wrapping_add(8704);
	v62 = (fp as u64).wrapping_add(47104);
	ic086693179f2f1dc(cx, fp.wrapping_add(30208), v9, v61.wrapping_sub(v62));
	v65 = fla((fp as u64).wrapping_add(8704), 176);
	v66 = (l64(v65)[first(&v9) & 15] as u64);
	core::ptr::copy((v66 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v68 = if762121b01fc084b(cx, fp.wrapping_add(30208), v9, a29);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = id2ad57e00e046617(cx, fp.wrapping_add(30208), v9, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v59) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v88 = a29.wrapping_sub(v72);
			v90 = ceq_r(a30, splat(0u32 as u32));
			v91 = and_r(v9, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v94 = a27.wrapping_add(0u64);
					v99 = (((v86.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v100 = (v88 >= v99);
					if v100 {
						v114 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v111 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v112 = (v111 != 0u32);
							if v112 {
								v127 = splat(if v112 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v123 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v125 = bsl_r(v91, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
								v127 = v125;
								break 'b13;
							}
						}
						v128 = bsl_r(v91, v127, splat(if v100 { u32::MAX } else { 0 }));
						v114 = v128;
						break 'b8;
					}
				}
				v115 = v114;
				v116 = bic_r(v91, v115);
				v118 = (words1(bsl_r(v116, splat(0u32 as u32), splat(1u32 as u32)))[first(&v91) & 15] as u32);
				(((v94 as u64)) as *mut u32).write_unaligned(v118);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v105 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v106 = (v105 != 0u32);
		if v106 {
			return ;
		} else {
			'b16: {
				v131 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v79 as u64) as *const u8, (v131 as u64) as *mut u8, 144);
				v133 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v61 as u64) as *const u8, (v133 as u64) as *mut u8, 176);
				v136 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = icf4e1a1928d3c175(cx, fp.wrapping_add(36864), v9, v133, v136);
				v138 = (((v79 as u64)) as *const u64).read_unaligned();
				v140 = v137.wrapping_add(((v138 as u64)));
				v142 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = icf4e1a1928d3c175(cx, fp.wrapping_add(30208), v9, v61, v142);
				v145 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = icf4e1a1928d3c175(cx, fp.wrapping_add(30208), v9, v61, v145);
				v148 = (((v140.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v150 = (((v140.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v148 < v150)) {
					v155 = v148;
					break 'b16;
				} else {
					v155 = v150;
					break 'b16;
				}
			}
			'b19: {
				v157 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v159 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v157 < v159)) {
					v164 = v157;
					break 'b19;
				} else {
					v164 = v159;
					break 'b19;
				}
			}
			(v166, v167, v168) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v169 = any(&v166);
					if v169 {
						v175 = clt_r(v167, splat(v155 as u32));
						v176 = and_r(v166, v175);
						v177 = any(&v176);
						if v177 {
							v180 = (fp as u64).wrapping_add(21000);
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							v182 = i1939e5c3f32a4bc1(cx, fp.wrapping_add(30208), v176, v61, v143, v146, splat(v164 as u32), v181, v167);
							v183 = v182;
							v184 = bic_r(v176, v183);
							v187 = bsl_r(v176, add_r(v168, bsl_r(v184, splat(0u32 as u32), splat(1u32 as u32))), v168);
							if v177 {
								v190 = add_r(v167, splat(a31 as u32));
								(v166, v167, v168) = (v176, v190, v187);
								continue 'l20;
							} else {
								v171 = v187;
								break 'b25;
							}
						} else {
							v171 = v168;
							break 'b25;
						}
					} else {
						v171 = v168;
						break 'b25;
					}
				}
				'b30: {
					v172 = i761eaf2154378788(cx, fp.wrapping_add(30208), v9, v171, a30, a31, a27);
					if v92 {
						v193 = a28.wrapping_add(0u64);
						v194 = i4c90fc69e944046a(cx, fp.wrapping_add(30208), v91, v146, v172);
						(((v193 as u64)) as *mut u32).write_unaligned(v194);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v200 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v155)) {
					(v203, v204) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v205 = add_r(splat(v203 as u32), a30);
							v206 = clt_r(v205, splat(v155 as u32));
							v207 = v206;
							v208 = and_r(v9, v207);
							v209 = any(&v208);
							if v209 {
								v213 = (fp as u64).wrapping_add(21000);
								v214 = (((v213 as u64)) as *const u32).read_unaligned();
								v215 = if05e6bccce85c3d6(cx, fp.wrapping_add(30208), v208, v61, v143, v146, v164, v214, v205);
								v216 = bsl_r(v208, v215, v206);
								v219 = v216;
								break 'b36;
							} else {
								v219 = v206;
								break 'b36;
							}
						}
						'b41: {
							v220 = v219;
							v221 = bic_r(v9, v220);
							v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
							v223 = (fp as u64).wrapping_add(28416);
							v224 = (fp as u64).wrapping_add(33280);
							i9098b59116e3a2de(cx, fp.wrapping_add(30208), v9, v222, a30, a31, a27, v223.wrapping_sub(v224));
							v227 = cne_r(v222, splat(0u32 as u32));
							v230 = and_r(v227, splat(if ((v200 != 4294967295u32)) { u32::MAX } else { 0 }));
							v231 = and_r(v9, v230);
							v232 = any(&v231);
							if v232 {
								'b43: {
									v234 = add_r(splat(v200 as u32), v204);
									v235 = fla((fp as u64).wrapping_add(28416), 8);
									v236 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v237 = add_r(v234, v236);
									if v232 {
										v241 = 0u32;
										'l42: loop {
											v243 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205));
											v244 = 8u32.wrapping_mul(v241);
											v245 = add_r(v243, splat(v244 as u32));
											v248 = ld_u64((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v231, v245), 1);
											i8dbfb2cdd40cd667(cx, fp.wrapping_add(30208), v231, v146, v237, splat(v241 as u32), v248);
											if v232 {
												v255 = v241.wrapping_add(1u32);
												if v232 {
													if ((v255 < 4u32)) {
														v241 = v255;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v232 {
										v263 = 0u32;
										'l53: loop {
											v264 = 4u32.wrapping_add(v263);
											v265 = ifd25853bdc49a619(cx, fp.wrapping_add(30208), v231, v140, v205, v263);
											i8dbfb2cdd40cd667(cx, fp.wrapping_add(30208), v231, v146, v237, splat(v264 as u32), v265);
											if v232 {
												v280 = v263.wrapping_add(1u32);
												if v232 {
													if ((v280 < 3u32)) {
														v263 = v280;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v269 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v270 = mul_r(splat(4u32 as u32), v237);
								{ let i = words1(v270); stj_u32(v231, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v269 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i23373f07ad018e66(cx, fp.wrapping_add(31744), v231, v146, v237, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v209 {
								v290 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205)), splat(32u32 as u32));
								v292 = add64(splat64(v143 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
								v293 = bic_r(v208, v230);
								{ let i = words1(v290); stj_u32(v208, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v143 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v298 = fla((fp as u64).wrapping_add(28420), 8);
						v299 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v300 = add_r(v204, v299);
						v301 = any(&v9);
						if v301 {
							v303 = v203.wrapping_add(a31);
							if v301 {
								if ((v303 < v155)) {
									(v203, v204) = (v303, v300);
									continue 'l33;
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
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34b9880aa6b44924(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: u64;
	let mut v30: u32;
	let mut v33: u32;
	let mut v36: u64;
	let mut v41: u32;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v16 = 336u32.wrapping_add(4u32.wrapping_mul(v12));
		v18 = v16.wrapping_add(4u32.wrapping_mul(v14));
		v19 = (fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 24);
		(((v19 as u64)) as *mut u64).write_unaligned(a0);
		v22 = (fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v30 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = v30;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	(((v22 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v33));
	v36 = (fp as u64).wrapping_add(1548);
	v41 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v36 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v41));
	v44 = (fp as u64).wrapping_add(1552);
	(((v44 as u64)) as *mut u8).write_unaligned((false as u8));
	v46 = (fp as u64).wrapping_add(2560);
	v47 = a2.wrapping_add(v46);
	core::ptr::copy((v19 as u64) as *const u8, (v47 as u64) as *mut u8, 24);
	return ;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34c1a92c667eea9b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v76: u64;
	let mut v77: i64;
	let mut v78: R<2>;
	let mut v79: i64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v74: R<1>;
	let mut v102: u32;
	let mut v94: R<1>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: u32;
	let mut v164: bool;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v179: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v172: R<2>;
	let mut v176: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = i2518744a83e6cff4(cx, fp.wrapping_add(12800), v7, a1);
	(v26, v27) = (v7, 0u32);
	'l1: loop {
		v28 = any(&v26);
		if v28 {
			v31 = clt_r(splat(v27 as u32), v24);
			v32 = and_r(v26, v31);
			v33 = any(&v32);
			if v33 {
				'b8: {
					v36 = add_r(splat(v27 as u32), a3);
					v38 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v39 = (v38 as u32);
					v41 = clt_r(v36, v24);
					v42 = and_r(v32, v41);
					v43 = bic_r(v32, v41);
					v44 = any(&v42);
					if v44 {
						v47 = i0d31b2742e6cf311(cx, fp.wrapping_add(12800), v42, a1, v36, splat(a2 as u32));
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat64(v16 as u64);
						break 'b8;
					}
				}
				'b11: {
					v51 = bsl_w(v43, splat64((0i64 as i64) as u64), v50);
					v52 = (v39 == 3u32);
					if v52 {
						v57 = splat(if v52 { u32::MAX } else { 0 });
						break 'b11;
					} else {
						'b18: {
							v55 = (v39 == 1u32);
							if v55 {
								'b20: {
									v67 = cge_r(v36, v24);
									v68 = v67;
									v69 = bic_r(v32, v68);
									v70 = any(&v69);
									if v70 {
										v76 = a0.wrapping_add(24u64);
										v77 = (((v76 as u64)) as *const i64).read_unaligned();
										v78 = sub64(v51, splat64(v77 as u64));
										v79 = (((v76 as u64)) as *const i64).read_unaligned();
										v80 = ge64s(v51, splat64(v79 as u64));
										v82 = and_r(v80, ge64s(v78, splat64((0i64 as i64) as u64)));
										v85 = and_r(v82, lt64s(v78, splat64((4096i64 as i64) as u64)));
										v86 = bic_r(v69, v85);
										v90 = bsl_r(v69, cne_r(bsl_r(v86, splat(4294967295u32 as u32), (lo::<1, 2>(v78))), splat(4294967295u32 as u32)), v67);
										v93 = v90;
										break 'b20;
									} else {
										v93 = v67;
										break 'b20;
									}
								}
								v94 = bsl_r(v32, v93, splat(if v55 { u32::MAX } else { 0 }));
								v73 = v94;
								break 'b18;
							} else {
								v73 = splat(if v55 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						v74 = bsl_r(v32, v73, splat(if v52 { u32::MAX } else { 0 }));
						v57 = v74;
						break 'b11;
					}
				}
				'b19: {
					v58 = v57;
					v59 = bic_r(v32, v58);
					v61 = i4374342fc72ace2b(cx, fp.wrapping_add(12800), v32, bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					v63 = ceq_r(a3, splat(0u32 as u32));
					v64 = and_r(v32, v63);
					v65 = any(&v64);
					if v65 {
						(((a5.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v61);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b29: {
					v102 = (((a5.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v102 != 0u32)) {
						'b27: {
							if v44 {
								v110 = ibeb3b12d9757a70e(cx, fp.wrapping_add(12800), v42, a0, v51);
								v113 = v110;
								break 'b27;
							} else {
								v113 = splat64(v21 as u64);
								break 'b27;
							}
						}
						v114 = bsl_w(v43, splat64(0u64 as u64), v113);
						v117 = i761eaf2154378788(cx, fp.wrapping_add(12800), v32, (lo::<1, 2>(and_r(v114, splat64(65535u64 as u64)))), a3, a4, a5);
						v120 = i761eaf2154378788(cx, fp.wrapping_add(12800), v32, (lo::<1, 2>(shr64(v114, (16u64 as u32) % 64))), a3, a4, a5);
						v122 = eq64(v114, splat64(1u64 as u64));
						v123 = bic_r(v32, v122);
						v125 = i761eaf2154378788(cx, fp.wrapping_add(12800), v32, bsl_r(v123, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						if v65 {
							v127 = sub_r(v24, splat(v27 as u32));
							v129 = clt_r(v127, splat(a4 as u32));
							v130 = bic_r(v64, v129);
							v132 = cat_w(bsl_r(v130, splat(a4 as u32), v127), R([vdupq_n_u32(0); 1]));
							v133 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v133 as u64), v132))[last(&v64)] as u64));
							if ((v39 == 1u32)) {
								v139 = a0.wrapping_add(40u64);
								v140 = (v117 as u64);
								v143 = v140.wrapping_add((((v120 as u64)).wrapping_shl(16u64 as u32)));
								v144 = (((v139 as u64)) as *const u64).read_unaligned();
								(((v139 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
								v147 = a0.wrapping_add(32u64);
								v148 = (v125 as u64);
								v149 = (((v147 as u64)) as *const u64).read_unaligned();
								(((v147 as u64)) as *mut u64).write_unaligned(v149.wrapping_add(v148));
								break 'b29;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					} else {
						if v65 {
							v156 = clt_r(sub_r(v24, splat(v27 as u32)), splat(a4 as u32));
							v157 = bic_r(v64, v156);
							v159 = bsl_r(v157, splat(v27.wrapping_add(a4) as u32), v24);
							(v162, v163) = (v64, v27);
							'l28: loop {
								v164 = any(&v162);
								if v164 {
									v167 = clt_r(splat(v163 as u32), v159);
									v168 = and_r(v162, v167);
									v169 = any(&v168);
									if v169 {
										v172 = i0d31b2742e6cf311(cx, fp.wrapping_add(22528), v168, a1, splat(v163 as u32), splat(a2 as u32));
										i1b8c25997b6f3d74(cx, fp.wrapping_add(22528), v168, a0, v172, 1u64);
										if v169 {
											v176 = v163.wrapping_add(1u32);
											(v162, v163) = (v168, v176);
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
				}
				if v33 {
					v179 = v27.wrapping_add(a4);
					(v26, v27) = (v32, v179);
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

/// `merge_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34dab6d52b5d590b(cx: Cx) {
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
	i2c23620f49c53962(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34dd1f43507f3fcd(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v16: R<1>;
	let mut v50: R<1>;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<1>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v162: bool;
	let mut v164: u32;
	let mut v169: i64;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v232: R<1>;
	let mut v229: u32;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v253: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v259: u64;
	let mut v260: u32;
	let mut v265: u32;
	let mut v268: u32;
	let mut v209: u32;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v279: u32;
	let mut v212: u64;
	let mut v245: u32;
	let mut v271: u32;
	let mut v272: u32;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v321: u32;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: u32;
	let mut v307: u32;
	let mut v324: u32;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v309: u32;
	let mut v334: u32;
	let mut v336: u32;
	let mut v338: u64;
	let mut v339: u32;
	let mut v348: u32;
	let mut v346: u32;
	let mut v352: u32;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v358: u64;
	let mut v360: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v366: bool;
	let mut v370: u32;
	let mut v371: u32;
	let mut v377: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v393: u32;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v601: u64;
	let mut v602: u64;
	let mut v411: R<1>;
	let mut v414: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v463: bool;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v492: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v507: R<1>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v471: u64;
	let mut v472: u64;
	let mut v473: u32;
	let mut v482: u32;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v529: R<1>;
	let mut v530: u32;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v489: u32;
	let mut v533: R<2>;
	let mut v535: u64;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v546: R<1>;
	let mut v550: bool;
	let mut v593: u32;
	let mut v554: u32;
	let mut v562: u32;
	let mut v563: R<1>;
	let mut v564: u32;
	let mut v565: R<1>;
	let mut v567: R<2>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v582: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (fp as u64).wrapping_add(8704);
	v76 = (fp as u64).wrapping_add(46592);
	ic086693179f2f1dc(cx, fp.wrapping_add(29696), v16, v75.wrapping_sub(v76));
	v79 = fla((fp as u64).wrapping_add(8704), 176);
	v80 = (l64(v79)[first(&v16) & 15] as u64);
	core::ptr::copy((v80 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v82 = if762121b01fc084b(cx, fp.wrapping_add(29696), v16, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = id2ad57e00e046617(cx, fp.wrapping_add(29696), v16, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v73) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v16, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 15] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = icf4e1a1928d3c175(cx, fp.wrapping_add(29696), v16, v75, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v154 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v155 = icf4e1a1928d3c175(cx, fp.wrapping_add(29696), v16, v75, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = icf4e1a1928d3c175(cx, fp.wrapping_add(29696), v16, v75, v157);
					if v106 {
						if v106 {
							v184 = v158.wrapping_add(328u64);
							v185 = (((v184 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v185 as u32)))) {
								v164 = 0u32;
								'l25: loop {
									'b32: {
										v169 = (((v158.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v164)) as u64))) as u64)) as *const i64).read_unaligned();
										v170 = (v169 as u32);
										v171 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v105, 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v174 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v176 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v178 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v180 = (l64(v171)[first(&v105) & 15] as u64);
										v181 = i1d65ab002303f956(cx, fp.wrapping_add(31232), v105, v155, v170, 0u32, v180);
										if ((v181 == 4294967295u32)) {
											break 'b32;
										} else {
											if v106 {
												(((v155.wrapping_add(((v181 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v200 = v155.wrapping_add(((v181.wrapping_add(8u32) as u64)));
												v201 = v155.wrapping_add(376u64);
												v202 = (((v201 as u64)) as *const u64).read_unaligned();
												(((v200 as u64)) as *mut u32).write_unaligned(((v202 as u32)));
												(((v201 as u64)) as *mut u64).write_unaligned(((v181 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v106 {
										v209 = v164.wrapping_add(1u32);
										if v106 {
											v212 = (((v184 as u64)) as *const u64).read_unaligned();
											if ((v209 < ((v212 as u32)))) {
												v164 = v209;
												continue 'l25;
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
				v162 = any(&v16);
				if v162 {
					'b31: {
						if v162 {
							(v222, v223, v224) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v229 = (((base_on(&v222, (v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v223)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v229 == 4294967295u32)) {
										v238 = orr_r(v224, v222);
										v241 = v238;
										break 'b41;
									} else {
										v241 = v224;
										break 'b41;
									}
								}
								v242 = bic_r(v222, v241);
								v243 = any(&v242);
								if v243 {
									v245 = v223.wrapping_add(1u32);
									if v243 {
										if ((v245 < 9u32)) {
											(v222, v223, v224) = (v242, v245, v241);
											continue 'l30;
										} else {
											v232 = v241;
											break 'b31;
										}
									} else {
										v232 = v241;
										break 'b31;
									}
								} else {
									v232 = v241;
									break 'b31;
								}
							}
						} else {
							v232 = v50;
							break 'b31;
						}
					}
					v233 = bic_r(v16, v232);
					v234 = any(&v233);
					if v234 {
						'b50: {
							v253 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v75 as u64) as *const u8, (v253 as u64) as *mut u8, 176);
							v255 = (((v93 as u64)) as *const u64).read_unaligned();
							v257 = icf4e1a1928d3c175(cx, fp.wrapping_add(36352), v233, v253, ((v255 as u32)));
							v259 = (((v257.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v260 = (v259 as u32);
							v265 = (((v147.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v260)) as u64))) as u64)) as *const u32).read_unaligned();
							v268 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v234 {
								if ((0u32 < v260)) {
									(v271, v272) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v273 = add_r(splat(v271 as u32), a30);
											v274 = clt_r(v273, splat(v260 as u32));
											v275 = v274;
											v276 = and_r(v233, v275);
											v277 = any(&v276);
											if v277 {
												v291 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v273), splat(0u32 as u32))));
												v294 = ld_u64((0u64.wrapping_add((v257 as u64))) as *const u8, ix_on(v276, v291), 1);
												v297 = i6d30feef41b49391(cx, fp.wrapping_add(29696), v276, v155, (lo::<1, 2>(v294)));
												v299 = bsl_r(v276, ceq_r(v297, splat(4294967295u32 as u32)), v274);
												v302 = v299;
												break 'b63;
											} else {
												v302 = v274;
												break 'b63;
											}
										}
										v303 = v302;
										v304 = bic_r(v233, v303);
										v306 = i761eaf2154378788(cx, fp.wrapping_add(29696), v233, bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v307 = v272.wrapping_add(v306);
										if v234 {
											v309 = v271.wrapping_add(a31);
											if v234 {
												if ((v309 < v260)) {
													(v271, v272) = (v309, v307);
													continue 'l55;
												} else {
													v279 = v307;
													break 'b50;
												}
											} else {
												v279 = v307;
												break 'b50;
											}
										} else {
											v279 = v307;
											break 'b50;
										}
									}
								} else {
									v279 = 0u32;
									break 'b50;
								}
							} else {
								v279 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v280 = and_r(v233, v104);
							v281 = any(&v280);
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned(v279);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v321 = (((v118 as u64)) as *const u32).read_unaligned();
							if v281 {
								v324 = if9ec517055c42799(cx, fp.wrapping_add(29696), v280, v155, v321);
								v325 = bsl_r(v280, splat(v324 as u32), splat(0u32 as u32));
								v328 = v325;
								break 'b68;
							} else {
								v328 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned((words1(v328)[last(&v280)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v334 = (((v118 as u64)) as *const u32).read_unaligned();
							v336 = i4fd51acd4af05c4b(cx, fp.wrapping_add(29696), v233, v155, v321);
							v338 = (((v155.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v339 = (v338 as u32);
							if ((v339 == 0u32)) {
								v348 = 0u32;
								break 'b78;
							} else {
								v346 = (((v155.wrapping_add(((v339.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v348 = v346;
								break 'b78;
							}
						}
						'b81: {
							if ((v336 != v348)) {
								v352 = 32u32.wrapping_add(4u32.wrapping_mul(v336));
								v355 = v352;
								break 'b81;
							} else {
								v355 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v356 = v155.wrapping_add(352u64);
							v357 = (((v356 as u64)) as *const u64).read_unaligned();
							v358 = 384u64.wrapping_add(v357);
							v360 = v358.wrapping_add(((v355 as u64)));
							v361 = v321.wrapping_sub(v334);
							v362 = (v361 as u64);
							v366 = i413b360c1f28e939(cx, fp.wrapping_add(29696), v233, v101, 13u32, v360.wrapping_add(v362.wrapping_mul(((v268 as u64)))));
							if v366 {
								v370 = 1u32;
								break 'b84;
							} else {
								v370 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v371 = i369c4255b66f3e74(cx, fp.wrapping_add(29696), v233, v370, a30, a31, a27);
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned(v371);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v377 = (((v118 as u64)) as *const u32).read_unaligned();
						if ((v377 == 0u32)) {
							return ;
						} else {
							if v234 {
								'b94: {
									if ((v355 != 0u32)) {
										i4d1cd55cf9408ee5(cx, fp.wrapping_add(29696), v233, v155, v336, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v389 = (((v356 as u64)) as *const u64).read_unaligned();
									v391 = 384u32.wrapping_add(((v389 as u32)));
									if v234 {
										if ((0u32 < v260)) {
											(v393, v394, v395) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v396 = add_r(splat(v393 as u32), a30);
													v397 = clt_r(v396, splat(v260 as u32));
													v398 = v397;
													v399 = and_r(v233, v398);
													v400 = any(&v399);
													if v400 {
														v411 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v396), splat(0u32 as u32))));
														v414 = ld_u64((0u64.wrapping_add((v257 as u64))) as *const u8, ix_on(v399, v411), 1);
														v417 = bsl_r(v399, (lo::<1, 2>(v414)), splat(0u32 as u32));
														v418 = i6d30feef41b49391(cx, fp.wrapping_add(29696), v399, v155, v417);
														v419 = bsl_r(v399, v418, splat(4294967295u32 as u32));
														v421 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v396));
														v424 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v399, v421), 1);
														v425 = bsl_r(v399, v424, splat(0u32 as u32));
														(v428, v429, v430) = (v419, v425, v417);
														break 'b107;
													} else {
														(v428, v429, v430) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b111: {
													v433 = and_r(v397, ceq_r(v428, splat(4294967295u32 as u32)));
													v434 = bic_r(v233, v433);
													v435 = bsl_r(v434, splat(0u32 as u32), splat(1u32 as u32));
													v436 = (fp as u64).wrapping_add(26624);
													v437 = (fp as u64).wrapping_add(32768);
													i9098b59116e3a2de(cx, fp.wrapping_add(29696), v233, v435, a30, a31, a27, v436.wrapping_sub(v437));
													v440 = (fp as u64).wrapping_add(27136);
													i9098b59116e3a2de(cx, fp.wrapping_add(29696), v233, v429, a30, a31, a27, v440.wrapping_sub(v437));
													v444 = clt_r(v394, splat(v334 as u32));
													v445 = and_r(v233, v444);
													v446 = bic_r(v233, v444);
													v447 = sub_r(splat(v334 as u32), v394);
													v448 = fla((fp as u64).wrapping_add(26628), 8);
													v449 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v451 = clt_r(v447, v449);
													v452 = bic_r(v445, v451);
													v453 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v455 = bsl_r(v446, splat(0u32 as u32), bsl_r(v452, v453, v447));
													if v281 {
														(v461, v462) = (v280, 0u32);
														'l110: loop {
															v463 = any(&v461);
															if v463 {
																v466 = clt_r(splat(v462 as u32), v455);
																v467 = and_r(v461, v466);
																v468 = any(&v467);
																if v468 {
																	v471 = v155.wrapping_add(376u64);
																	v472 = (((v471 as u64)) as *const u64).read_unaligned();
																	v473 = (v472 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v462) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v473);
																	v482 = (((v155.wrapping_add(((v473.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v471 as u64)) as *mut u64).write_unaligned(((v482 as u64)));
																	v485 = bic_r(v467, v232);
																	v486 = any(&v485);
																	if v486 {
																		v489 = v462.wrapping_add(1u32);
																		(v461, v462) = (v485, v489);
																		continue 'l110;
																	} else {
																		break 'b111;
																	}
																} else {
																	break 'b111;
																}
															} else {
																break 'b111;
															}
														}
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v400 {
														'b124: {
															v492 = fla((fp as u64).wrapping_add(26624), 8);
															v493 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v494 = add_r(v394, v493);
															v496 = cne_r(v428, splat(4294967295u32 as u32));
															v497 = bic_r(v399, v496);
															v499 = clt_r(v494, splat(v334 as u32));
															v500 = and_r(v497, v499);
															v501 = bic_r(v497, v499);
															v502 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v503 = add_r(splat(1u32 as u32), v502);
															v507 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a28 as u64))) as *const u32, v503.0[r], v500.0[r]) }]);
															v512 = bsl_r(v497, bsl_r(v501, add_r(splat(v391 as u32), mul_r(sub_r(v494, splat(v334 as u32)), splat(v268 as u32))), v507), v428);
															v513 = fla((fp as u64).wrapping_add(27136), 8);
															v514 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v515 = add_r(v395, v514);
															v516 = add_r(v512, splat(4u32 as u32));
															{ let i = words1(v516); stj_u32(v399, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v400 {
																(v529, v530) = (v399, 0u32);
																'l123: loop {
																	v533 = add64(add64(splat64(v155 as u64), cat_w(v512, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v535 = (2u32.wrapping_mul(v530) as u64);
																	{ let i = words1(v512); stj_u16(v529, splat(0u16 as u32), |j| ((0u64.wrapping_add((v155 as u64)).wrapping_add(8u64).wrapping_add((v535 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v538 = bic_r(v529, v232);
																	v539 = any(&v538);
																	if v539 {
																		v554 = v530.wrapping_add(1u32);
																		if v539 {
																			if ((v554 < 4u32)) {
																				(v529, v530) = (v538, v554);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v541 = bic_r(v399, v232);
															v542 = add_r(v512, splat(24u32 as u32));
															{ let i = words1(v542); stj_u32(v541, splat(9u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v546 = add_r(v512, splat(28u32 as u32));
															{ let i = words1(v546); stj_u32(v541, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v550 = any(&v541);
															if v550 {
																v562 = 0u32;
																'l135: loop {
																	v563 = add_r(v512, splat(32u32 as u32));
																	v564 = 4u32.wrapping_mul(v562);
																	v565 = add_r(v563, splat(v564 as u32));
																	v567 = add64(splat64(v155 as u64), cat_w(v565, R([vdupq_n_u32(0); 1])));
																	v569 = ibbfd490972229234(cx, fp.wrapping_add(29696), v541, v147, v260, v265, add_r(v515, v429), v562);
																	v570 = ibbfd490972229234(cx, fp.wrapping_add(29696), v541, v147, v260, v265, v515, v562);
																	{ let i = words1(v565); stj_u32(v541, sub_r(v569, v570), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v550 {
																		v582 = v562.wrapping_add(1u32);
																		if v550 {
																			if ((v582 < 9u32)) {
																				v562 = v582;
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														{ let i = words1(v512); stj_u32(v541, v430, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v577 = and_r(v541, v433);
														v578 = any(&v577);
														if v578 {
															i651d50547d935c90(cx, fp.wrapping_add(29696), v577, v155, v512);
															break 'b120;
														} else {
															break 'b120;
														}
													} else {
														break 'b120;
													}
												}
												v522 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v523 = add_r(v394, v522);
												v524 = fla((fp as u64).wrapping_add(27140), 8);
												v525 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v526 = add_r(v395, v525);
												if v234 {
													v593 = v393.wrapping_add(a31);
													if v234 {
														if ((v593 < v260)) {
															(v393, v394, v395) = (v593, v523, v526);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v281 {
									v601 = v155.wrapping_add(368u64);
									v602 = (((v601 as u64)) as *const u64).read_unaligned();
									(((v601 as u64)) as *mut u64).write_unaligned(v602.wrapping_add(((v321 as u64))));
									if ((v321 > v334)) {
										(((v356 as u64)) as *mut u64).write_unaligned(((v391.wrapping_add(v361.wrapping_mul(v268)).wrapping_sub(384u32) as u64)));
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

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34f62d4f2aae5844(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u64) {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v27 = clt_r(a4, a3);
		v28 = and_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			v31 = fla((fp as u64).wrapping_add(1280), 32);
			v33 = lda_u64_o(add64(a0, splat64(24u64 as u64)), v28);
			v34 = fla((fp as u64).wrapping_add(2304), 24);
			v35 = (l64(v33)[first(&v28) & 15] as u64);
			v36 = (fp as u64).wrapping_add(2304);
			v37 = (fp as u64).wrapping_add(11264);
			ibb040642fb02d1f6(cx, fp.wrapping_add(8704), v28, v35, a4, v36.wrapping_sub(v37));
			cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2304), iota(0), 24), &v28, 24);
			v41 = fla((fp as u64).wrapping_add(7680), 32);
			v42 = add64(splat64(a5 as u64), v41);
			v43 = add64(v42, splat64(0u64 as u64));
			cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v28, 24);
			stj_u8(v28, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u8(v28, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u32(v28, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			v54 = v28;
			break 'b3;
		} else {
			v54 = v12;
			break 'b3;
		}
	}
	v55 = bic_r(v4, v54);
	v56 = any(&v55);
	if v56 {
		'b8: {
			v58 = sub_r(a4, a3);
			v60 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v62 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v64 = ceq_r(v58, splat(0u32 as u32));
			v65 = and_r(v55, v64);
			v66 = any(&v65);
			if v66 {
				v69 = fla((fp as u64).wrapping_add(1280), 32);
				v70 = 328u32.wrapping_add(v60);
				v71 = fla((fp as u64).wrapping_add(9472), 24);
				zrob((fp as u64).wrapping_add(9472), &v65, 24);
				stj_u64(v65, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
				v74 = fla((fp as u64).wrapping_add(9480), 24);
				stj_u32(v65, splat(328u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
				v76 = fla((fp as u64).wrapping_add(9484), 24);
				stj_u32(v65, splat(v70 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
				v78 = fla((fp as u64).wrapping_add(9488), 24);
				stj_u8(v65, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
				v80 = fla((fp as u64).wrapping_add(10240), 24);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v65, 24);
				v82 = fla((fp as u64).wrapping_add(2816), 24);
				cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v65, 24);
				cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v65, 24);
				v85 = bsl_r(v65, splat(320u32 as u32), splat(4294967295u32 as u32));
				v86 = fla((fp as u64).wrapping_add(7680), 32);
				v87 = add64(splat64(a5 as u64), v86);
				v88 = add64(v87, splat64(0u64 as u64));
				cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v65, 24);
				stj_u8(v65, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u8(v65, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u32(v65, v85, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				v97 = orr_r(v54, v65);
				(v100, v101) = (v97, v85);
				break 'b8;
			} else {
				(v100, v101) = (v54, splat(4294967295u32 as u32));
				break 'b8;
			}
		}
		v102 = bic_r(v55, v100);
		v103 = any(&v102);
		if v103 {
			'b13: {
				v106 = ceq_r(v58, splat(1u32 as u32));
				v107 = and_r(v102, v106);
				v108 = any(&v107);
				if v108 {
					v111 = fla((fp as u64).wrapping_add(1280), 32);
					v112 = 328u32.wrapping_add(v60);
					v113 = v112.wrapping_add(v62);
					v114 = fla((fp as u64).wrapping_add(9472), 24);
					zrob((fp as u64).wrapping_add(9472), &v107, 24);
					stj_u64(v107, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
					v117 = fla((fp as u64).wrapping_add(9480), 24);
					stj_u32(v107, splat(v112 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
					v119 = fla((fp as u64).wrapping_add(9484), 24);
					stj_u32(v107, splat(v113 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
					v121 = fla((fp as u64).wrapping_add(9488), 24);
					stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
					v123 = fla((fp as u64).wrapping_add(10240), 24);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v107, 24);
					v125 = fla((fp as u64).wrapping_add(2816), 24);
					cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v107, 24);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v107, 24);
					v128 = bsl_r(v107, splat(324u32 as u32), v101);
					v129 = fla((fp as u64).wrapping_add(7680), 32);
					v130 = add64(splat64(a5 as u64), v129);
					v131 = add64(v130, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v107, 24);
					stj_u8(v107, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v107, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v107, v128, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					v140 = orr_r(v100, v107);
					v143 = v140;
					break 'b13;
				} else {
					v143 = v100;
					break 'b13;
				}
			}
			v144 = bic_r(v102, v143);
			v145 = any(&v144);
			if v145 {
				'b18: {
					v147 = sub_r(v58, splat(2u32 as u32));
					v148 = R([{ let r = 0usize; vshlq_u32(v147.0[r], vdupq_n_s32(-1)) }]);
					v150 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v148));
					v151 = and_r(v147, splat(1));
					v153 = add_r(v150, mul_r(splat(4u32 as u32), v151));
					v156 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v144, v153), 1);
					v157 = ceq_r(v151, splat(1u32 as u32));
					v158 = v157;
					v159 = bic_r(v144, v158);
					v161 = add_r(v150, bsl_r(v159, splat(0u32 as u32), splat(4u32 as u32)));
					v162 = ceq_r(v156, splat(4294967295u32 as u32));
					v163 = and_r(v162, splat(1));
					v168 = cne_r(bsl_r(v159, and_r(orr_r(v162, ceq_r(v156, splat(4294967294u32 as u32))), splat(1)), v163), R([vdupq_n_u32(0); 1]));
					v170 = ceq_r(v168, R([vdupq_n_u32(0); 1]));
					v171 = and_r(v144, v170);
					v172 = any(&v171);
					if v172 {
						v175 = fla((fp as u64).wrapping_add(1280), 32);
						v176 = fla((fp as u64).wrapping_add(9472), 24);
						zrob((fp as u64).wrapping_add(9472), &v171, 24);
						stj_u64(v171, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
						v179 = fla((fp as u64).wrapping_add(9480), 24);
						stj_u32(v171, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
						v181 = fla((fp as u64).wrapping_add(9484), 24);
						stj_u32(v171, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
						v183 = fla((fp as u64).wrapping_add(9488), 24);
						stj_u8(v171, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
						v185 = fla((fp as u64).wrapping_add(10240), 24);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v171, 24);
						v187 = fla((fp as u64).wrapping_add(3840), 24);
						cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(9472), &v171, 24);
						cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v171, 24);
						v190 = fla((fp as u64).wrapping_add(7680), 32);
						v191 = add64(splat64(a5 as u64), v190);
						v192 = add64(v191, splat64(0u64 as u64));
						cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v171, 24);
						stj_u8(v171, and_r(v168, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u8(v171, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u32(v171, v161, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						v201 = orr_r(v143, v171);
						v204 = v201;
						break 'b18;
					} else {
						v204 = v143;
						break 'b18;
					}
				}
				v205 = bic_r(v144, v204);
				v206 = any(&v205);
				if v206 {
					'b23: {
						v208 = fla((fp as u64).wrapping_add(3840), 56);
						v209 = fla((fp as u64).wrapping_add(5632), 56);
						v210 = (l64(a0)[first(&v205) & 15] as u64);
						v212 = eq64(a0, splat64(v210 as u64));
						v213 = bic_r(v205, v212);
						v214 = any(&v213);
						if v214 {
							v217 = (fp as u64).wrapping_add(5632);
							v218 = (fp as u64).wrapping_add(12288);
							i50b95e17f4b8826a(cx, fp.wrapping_add(8704), v205, a0, v148, v217.wrapping_sub(v218));
							break 'b23;
						} else {
							v222 = (fp as u64).wrapping_add(5632);
							v223 = (fp as u64).wrapping_add(12288);
							if4a75f525aa815f5(cx, fp.wrapping_add(8704), v205, v210, v148, v222.wrapping_sub(v223));
							break 'b23;
						}
					}
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(5632), &v205, 56);
					v228 = and_r(v205, v158);
					v229 = bic_r(v205, v158);
					v230 = fla((fp as u64).wrapping_add(3890), 56);
					v231 = cne_r(ld_u8(((fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v232 = and_r(v231, splat(1));
					v233 = fla((fp as u64).wrapping_add(3888), 56);
					v234 = cne_r(ld_u8(((fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v237 = cne_r(bsl_r(v229, and_r(v234, splat(1)), v232), R([vdupq_n_u32(0); 1]));
					v238 = orr_r(v157, v162);
					v239 = fla((fp as u64).wrapping_add(1280), 32);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v229, v208, add64(v208, splat64(24u64 as u64)))), &v205, 24);
					v243 = fla((fp as u64).wrapping_add(7680), 32);
					v244 = add64(splat64(a5 as u64), v243);
					v245 = add64(v244, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v205, 24);
					stj_u8(v205, and_r(v237, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v205, and_r(v238, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v205, v161, |j| (((fp as u64).wrapping_add(7680).wrapping_add((a5 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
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

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i353834ba33c0eb90(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v21: R<1>;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v184: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v179: bool;
	let mut v190: u64;
	let mut v192: u32;
	let mut v197: u32;
	let mut v241: bool;
	let mut v204: u32;
	let mut v247: bool;
	let mut v214: u32;
	let mut v222: u32;
	let mut v253: bool;
	let mut v231: u32;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v269: u32;
	let mut v270: u64;
	v21 = k;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(39936);
	ic086693179f2f1dc(cx, fp.wrapping_add(23040), v21, v73.wrapping_sub(v74));
	v77 = fla((fp as u64).wrapping_add(7936), 176);
	v78 = (l64(v77)[first(&v21) & 15] as u64);
	core::ptr::copy((v78 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v80 = if762121b01fc084b(cx, fp.wrapping_add(23040), v21, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v84 = id2ad57e00e046617(cx, fp.wrapping_add(23040), v21, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v71) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v101 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v102 = (v101 != 0u32);
			if v102 {
				v109 = v102;
				break 'b5;
			} else {
				v106 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v107 = (v106 != 0u32);
				v109 = v107;
				break 'b5;
			}
		}
		if v109 {
			return ;
		} else {
			v114 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(16u32) as u32), a28);
			v119 = (((v98.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v21, v121);
			v123 = bic_r(v21, v122);
			v124 = any(&v123);
			if v124 {
				v127 = cne_r(v114, splat(0u32 as u32));
				v128 = and_r(v123, v127);
				v129 = orr_r(v122, v128);
				v130 = bic_r(v123, v129);
				v131 = any(&v130);
				if v131 {
					'b16: {
						v135 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v136 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v135);
						v138 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v138 != 0u32)) {
							'b17: {
								(((v136.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v136.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v136.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v136.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
								v154 = v136.wrapping_add(352u64);
								v156 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								if ((v156 != 0u32)) {
									v184 = 1u32;
									break 'b17;
								} else {
									v184 = 0u32;
									break 'b17;
								}
							}
							'b24: {
								(((v154 as u64)) as *mut u32).write_unaligned(v184);
								(((v136.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
								v190 = v136.wrapping_add(364u64);
								v192 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								if ((v192 == 1u32)) {
									v197 = 0u32;
									break 'b24;
								} else {
									v197 = 1u32;
									break 'b24;
								}
							}
							'b32: {
								(((v190 as u64)) as *mut u32).write_unaligned(v197);
								(((v136.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v136.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
								if v131 {
									v204 = 0u32;
									'l31: loop {
										(((v136.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v204)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v131 {
											v214 = v204.wrapping_add(1u32);
											if v131 {
												if ((v214 < 16u32)) {
													v204 = v214;
													continue 'l31;
												} else {
													break 'b32;
												}
											} else {
												break 'b32;
											}
										} else {
											break 'b32;
										}
									}
								} else {
									break 'b32;
								}
							}
							if v131 {
								v222 = 0u32;
								'l43: loop {
									(((v136.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v222)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v131 {
										v231 = v222.wrapping_add(1u32);
										if v131 {
											if ((v231 < 8u32)) {
												v222 = v231;
												continue 'l43;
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
					v161 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v162 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v161);
					v164 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v166 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v167 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v166);
					v169 = (((v88.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v170 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v169);
					v171 = i198fe9e806c60ef8(cx, fp.wrapping_add(23040), v130, v162, v167, v136, v170, v164);
					v173 = (((v162.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v174 = 4u32.wrapping_add(v173);
					v179 = i413b360c1f28e939(cx, fp.wrapping_add(23040), v130, v99, 2u32, ((384u32.wrapping_add(4u32.wrapping_mul(v174).wrapping_mul(v171)) as u64)));
					if ((!v179)) {
						return ;
					} else {
						if v131 {
							v241 = i413b360c1f28e939(cx, fp.wrapping_add(23040), v130, v99, 4u32, 384u64);
							if ((!v241)) {
								return ;
							} else {
								if v131 {
									v247 = i413b360c1f28e939(cx, fp.wrapping_add(23040), v130, v99, 6u32, 384u64);
									if ((!v247)) {
										return ;
									} else {
										if v131 {
											v253 = i413b360c1f28e939(cx, fp.wrapping_add(23040), v130, v99, 7u32, 328u64);
											if ((!v253)) {
												return ;
											} else {
												if v131 {
													v260 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
													v261 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v260);
													v263 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
													v264 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v263);
													v266 = (((v88.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
													v267 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v266);
													v269 = (((v88.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v270 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v130, v73, v269);
													(((v261.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v171);
													(((v261.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v174);
													(((v264.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v264.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v174);
													(((v267.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v267.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v270.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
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

/// `fx_wants`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i354a1a284628e55f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3599846889776303(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

