//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5262d6812da011b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v5 = lda_u32_o(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let mut b = bits(&v14); let mut o = [0; 8]; if b != 0 { let a = l64(a0); let xs = words1(v8); let ys = words1(sub_r(v8, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_groups`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if549e60f1b14b6a3(cx: Cx) {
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
	i8c7901e00dec8d12(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xfits_but`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if56e2710479f15f6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v34: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	v2 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v20 = false;
	v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v26, v27, v28, v29) = (v2, 0u32, splat(if v20 { u32::MAX } else { 0 }), v11);
	'l1: loop {
		'b6: {
			v30 = any(&v26);
			if v30 {
				v37 = add_r(a2, splat(8u32 as u32));
				v40 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v26, v37), 1);
				v42 = clt_r(splat(v27 as u32), v40);
				v43 = and_r(v26, v42);
				v44 = any(&v43);
				if v44 {
					'b9: {
						v49 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27)));
						v50 = add_r(a2, splat(v49 as u32));
						v53 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v43, v50), 1);
						v55 = ceq_r(v53, splat(3u32 as u32));
						v56 = and_r(v43, v55);
						v57 = bic_r(v43, v55);
						v58 = any(&v56);
						if v58 {
							v61 = i0fb63423ff161ce3(cx, fp.wrapping_add(12288), v56, a0, v24, a3, a4, a5, v27);
							v62 = add_r(v50, splat(4u32 as u32));
							v65 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v56, v62), 1);
							v68 = i51703446e5a1ccb5(cx, fp.wrapping_add(12288), v56, a0, v24, a3, a4, a5, and_r(R([{ let r = 0usize; vshlq_u32(v65.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
							v70 = ne64(v61, v68);
							v71 = and_r(v56, v70);
							v72 = bsl_r(v71, splat(if false { u32::MAX } else { 0 }), v28);
							v73 = orr_r(v29, v71);
							(v76, v77) = (v72, v73);
							break 'b9;
						} else {
							(v76, v77) = (v28, v29);
							break 'b9;
						}
					}
					'b14: {
						v78 = any(&v57);
						if v78 {
							'b15: {
								v80 = cne_r(splat(v27 as u32), a6);
								v81 = v80;
								v82 = and_r(v57, v81);
								v83 = any(&v82);
								if v83 {
									v91 = i17b7dea996627ded(cx, fp.wrapping_add(12288), v82, a0, a1, a2, v27);
									v92 = bsl_r(v82, v91, v80);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v80;
									break 'b15;
								}
							}
							'b20: {
								v96 = v95;
								v97 = and_r(v57, v96);
								v98 = any(&v97);
								if v98 {
									v100 = i0fb63423ff161ce3(cx, fp.wrapping_add(12288), v97, a0, v24, a3, a4, a5, v27);
									v101 = i836b3bacda05bdf1(cx, fp.wrapping_add(12288), v97, a0, a1, a2, v27);
									v103 = bsl_r(v97, ne64(v100, v101), v95);
									v106 = v103;
									break 'b20;
								} else {
									v106 = v95;
									break 'b20;
								}
							}
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v76);
							v110 = orr_r(v77, v108);
							(v86, v87) = (v110, v109);
							break 'b14;
						} else {
							(v86, v87) = (v77, v76);
							break 'b14;
						}
					}
					v88 = bic_r(v43, v86);
					v89 = any(&v88);
					if v89 {
						v112 = v27.wrapping_add(1u32);
						(v26, v27, v28, v29) = (v88, v112, v87, v86);
						continue 'l1;
					} else {
						(v32, v33) = (v86, v87);
						break 'b6;
					}
				} else {
					(v32, v33) = (v29, v28);
					break 'b6;
				}
			} else {
				(v32, v33) = (v29, v28);
				break 'b6;
			}
		}
		v34 = bic_r(v2, v32);
		return bsl_r(v34, splat(if true { u32::MAX } else { 0 }), v33);
	}
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5c07b56c09a6e0a(cx: &Cx, fp: *mut u8, k: R<1>, a21: u64) {
	let a0: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v0: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	v0 = k;
	v44 = fla((fp as u64).wrapping_add(10752), 168);
	v45 = add64(splat64(a21 as u64), v44);
	stj_u64(v0, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a4 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a5 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a7 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a8 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a9 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a10 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(80u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a11 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(88u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a12 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(96u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a13 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(104u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a14 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(112u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a15 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(120u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a16 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(128u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a17 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(136u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a18 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(144u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a19 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(152u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	stj_u64(v0, splat64(a20 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add((a21 as u64)).wrapping_add(160u64)).wrapping_add(j as u64 * 168)) as *mut u8);
	return ;
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5fb61e2a5520580(cx: Cx) {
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
	i6ad461746648d241(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if629b8601696ff68(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i2fa94b220e58c66d(cx, fp.wrapping_add(1536), v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = ia1f5663387498298(cx, fp.wrapping_add(1536), v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if630248256ccc9a3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v143 = id1a435baf2cea29b(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6509be8618b56ee(cx: Cx) {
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
	i300d309491c7de1b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if66b76aff4d11e87(cx: Cx) {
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
	i91765f2966cf80d9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6704fd1a9510d5a(cx: Cx) {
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
	i4103a09caba28fc1(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `rr_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if69386c58edb451d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: u64, a6: u64, a7: u64) {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	v1 = k;
	v11 = fla((fp as u64).wrapping_add(1792), 184);
	stj_u64(v1, add64(splat64(a0 as u64), a1), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 184)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 184);
	stj_u64(v1, add64(splat64(a2 as u64), a3), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 184)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 184);
	stj_u64(v1, splat64(a5 as u64), |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 184)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 184);
	stj_u64(v1, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 184)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 184);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 184)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 184);
	i7692c9ded6f29afa(cx, fp.wrapping_add(13824), v1, v25, a4, add64(v11, splat64(40u64 as u64)));
	v28 = fla((fp as u64).wrapping_add(7680), 184);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 184);
	return ;
}

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6d2bd6875a7e698(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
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
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v198: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v205: u32;
	let mut v210: u32;
	let mut v207: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v208: u32;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: R<2>;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(82432);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(65536), v6, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v6) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(65536), v6, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(65536), v6, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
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
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(85504);
					id5cf2c135363ceb3(cx, fp.wrapping_add(65536), v106, v56, v71, v74, false, v109.wrapping_sub(v110));
					v113 = fla((fp as u64).wrapping_add(19968), 216);
					v114 = (l64(v113)[first(&v106) & 7] as u64);
					core::ptr::copy((v114 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v117 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v119 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v120 = v71.wrapping_add(4u64);
					v121 = (((v120 as u64)) as *const u32).read_unaligned();
					v122 = i3da52405010071fc(cx, fp.wrapping_add(65536), v106, v56, v121);
					v123 = (fp as u64).wrapping_add(33792);
					v124 = (fp as u64).wrapping_add(68608);
					i0b975f3dd62d1e8c(cx, fp.wrapping_add(65536), v106, v122, v119, v123.wrapping_sub(v124));
					v127 = fla((fp as u64).wrapping_add(33792), 64);
					v128 = (l64(v127)[first(&v106) & 7] as u64);
					core::ptr::copy((v128 as u64) as *const u8, (v123 as u64) as *mut u8, 64);
					v130 = (((v120 as u64)) as *const u32).read_unaligned();
					v131 = i3da52405010071fc(cx, fp.wrapping_add(65536), v106, v56, v130);
					v133 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = i3da52405010071fc(cx, fp.wrapping_add(65536), v106, v56, v133);
					v135 = (fp as u64).wrapping_add(65536);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79360);
					i29caa0197e285564(cx, fp.wrapping_add(65536), v106, v134, v109, v139, v140.wrapping_sub(v141));
					v144 = fla((fp as u64).wrapping_add(38144), 104);
					v145 = (l64(v144)[first(&v106) & 7] as u64);
					core::ptr::copy((v145 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v148 = (((v135 as u64)) as *const u64).read_unaligned();
					v150 = (((v148.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v152 = clt_r(v97, splat(v150 as u32));
					v153 = and_r(v106, v152);
					v154 = any(&v153);
					if v154 {
						i30e2c4f787938b9a(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						i63763ce74a8b9f18(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v161 = (fp as u64).wrapping_add(44800);
					v162 = (fp as u64).wrapping_add(75264);
					i8be99e67e4606fc5(cx, fp.wrapping_add(65536), v106, v109, v161.wrapping_sub(v162));
					v165 = fla((fp as u64).wrapping_add(44800), 20);
					v166 = (l64(v165)[first(&v106) & 7] as u64);
					core::ptr::copy((v166 as u64) as *const u8, (v161 as u64) as *mut u8, 20);
					v168 = (((v161 as u64)) as *const u32).read_unaligned();
					v169 = (fp as u64).wrapping_add(45568);
					i8be99e67e4606fc5(cx, fp.wrapping_add(65536), v106, v109, v169.wrapping_sub(v162));
					v172 = fla((fp as u64).wrapping_add(45568), 20);
					v173 = (l64(v172)[first(&v106) & 7] as u64);
					core::ptr::copy((v173 as u64) as *const u8, (v169 as u64) as *mut u8, 20);
					v176 = (((v169.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v177 = v168.wrapping_add(v176);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v179 = (((v135 as u64)) as *const u64).read_unaligned();
					v181 = (((v179.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v184 = clt_r(v97, splat(v177.wrapping_mul(v181) as u32));
					v185 = and_r(v106, v184);
					v186 = any(&v185);
					if v186 {
						v188 = (fp as u64).wrapping_add(46336);
						v189 = (fp as u64).wrapping_add(90624);
						ic42ae1faad1f46a4(cx, fp.wrapping_add(65536), v185, v109, v131, v188.wrapping_sub(v189));
						v192 = fla((fp as u64).wrapping_add(46336), 288);
						v193 = (l64(v192)[first(&v185) & 7] as u64);
						core::ptr::copy((v193 as u64) as *const u8, (v188 as u64) as *mut u8, 288);
						iadc69bdb241c04e4(cx, fp.wrapping_add(65536), v185, v131, v140, v188, v97);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v198 = i82a11ea577231726(cx, fp.wrapping_add(65536), v106, v117);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v200 = (((v135 as u64)) as *const u64).read_unaligned();
					v202 = (((v200.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v205 = v202.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v107 {
						if ((1u32 < v205)) {
							v207 = 1u32;
							'l21: loop {
								v208 = v207.wrapping_mul(2u32);
								if v107 {
									if ((v208 < v205)) {
										v207 = v208;
										continue 'l21;
									} else {
										v210 = v208;
										break 'b20;
									}
								} else {
									v210 = v208;
									break 'b20;
								}
							}
						} else {
							v210 = 1u32;
							break 'b20;
						}
					} else {
						v210 = 1u32;
						break 'b20;
					}
				}
				v213 = clt_r(v97, splat(v198.wrapping_mul(v210) as u32));
				v214 = and_r(v106, v213);
				v215 = any(&v214);
				if v215 {
					v227 = (fp as u64).wrapping_add(55552);
					v228 = (fp as u64).wrapping_add(90624);
					ic42ae1faad1f46a4(cx, fp.wrapping_add(65536), v214, v109, v131, v227.wrapping_sub(v228));
					v231 = fla((fp as u64).wrapping_add(55552), 288);
					v232 = (l64(v231)[first(&v214) & 7] as u64);
					core::ptr::copy((v232 as u64) as *const u8, (v227 as u64) as *mut u8, 288);
					i085a94d922437ba8(cx, fp.wrapping_add(65536), v214, v109, v131, v227, v97);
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

/// `po_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6eb9dcf8696f13b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = clt_r(a2, splat(64u32 as u32));
		v23 = and_r(v1, v22);
		v24 = bic_r(v1, v22);
		v25 = any(&v23);
		if v25 {
			v28 = lda_u64(add64(a1, splat64(16u64 as u64)), v23);
			v30 = lda_u32(add64(a1, splat64(56u64 as u64)), v23);
			v35 = lda_u8_o(add64(v28, cat_w(add_r(add_r(v30, splat(1968u32 as u32)), a2), R([vdupq_n_u32(0); 1]))), v23);
			v36 = v35;
			v39 = v36;
			break 'b3;
		} else {
			v39 = splat(v12 as u32);
			break 'b3;
		}
	}
	'b8: {
		v40 = bsl_r(v24, splat(255u32 as u32), v39);
		v42 = cne_r(v40, splat(255u32 as u32));
		v43 = and_r(v1, v42);
		v44 = any(&v43);
		if v44 {
			sta_u64(a4, v43, splat64((0i64 as i64) as u64));
			v48 = cge_r(splat(a3 as u32), v40);
			v49 = and_r(v43, v48);
			v50 = bic_r(v43, v49);
			v51 = any(&v50);
			if v51 {
				v59 = add64(a1, splat64(16u64 as u64));
				v60 = lda_u64(v59, v50);
				v61 = add64(a1, splat64(56u64 as u64));
				v62 = lda_u32(v61, v50);
				v67 = lda_u8_o(add64(v60, cat_w(add_r(add_r(v62, splat(2032u32 as u32)), a2), R([vdupq_n_u32(0); 1]))), v50);
				v69 = add_r(v67, splat(a3 as u32));
				v70 = lda_u64(v59, v50);
				v71 = lda_u32(v61, v50);
				v76 = lda_u8_o(add64(v70, cat_w(add_r(add_r(v71, splat(2096u32 as u32)), v69), R([vdupq_n_u32(0); 1]))), v50);
				v77 = v76;
				v78 = lda_u64(v59, v50);
				v79 = lda_u32(v61, v50);
				v80 = add_r(v79, splat(2224u32 as u32));
				v85 = lda_u64_o(add64(v78, cat_w(add_r(v80, mul_r(splat(8u32 as u32), v69)), R([vdupq_n_u32(0); 1]))), v50);
				sta_u64(a4, v50, v85);
				v88 = ceq_r(v77, splat(254u32 as u32));
				v89 = bic_r(v50, v88);
				v91 = bsl_r(v50, bsl_r(v89, v77, splat(0u32 as u32)), splat(0u32 as u32));
				v92 = orr_r(v49, v50);
				(v54, v55) = (v92, v91);
				break 'b8;
			} else {
				(v54, v55) = (v49, splat(0u32 as u32));
				break 'b8;
			}
		} else {
			(v54, v55) = (v7, splat(v12 as u32));
			break 'b8;
		}
	}
	'b11: {
		v56 = bic_r(v1, v54);
		v57 = any(&v56);
		if v57 {
			v95 = lda_u64(a1, v56);
			v96 = add64(a1, splat64(72u64 as u64));
			v97 = if8add2e9ff8e41ff(cx, fp.wrapping_add(13312), v56, a0, a1, a2);
			v98 = i378cb545533f5d83(cx, fp.wrapping_add(13312), v56, a0, v95, v96, v97, splat(a3 as u32), a4);
			v99 = bsl_r(v56, v98, v55);
			v102 = v99;
			break 'b11;
		} else {
			v102 = v55;
			break 'b11;
		}
	}
	return v102;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if725f27dee128ad2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v34: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v34 = 0u32;
			break 'b3;
		} else {
			v34 = 1u32;
			break 'b3;
		}
	}
	return v34;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if728b825ea6737e3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	v15 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v1, splat(v16 as u32), splat(v11 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = cat_w(v19, R([vdupq_n_u32(0); 1]));
			v24 = cat_w(sub_r(a3, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
			v25 = add64(v22, v24);
			v27 = and_r(v25, mvn_r(v24));
			v29 = add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1])));
			v31 = lt64(splat64(((4292870144u32 as u64)) as u64), v29);
			v32 = v31;
			v33 = bic_r(v18, v32);
			v34 = any(&v33);
			if v34 {
				v36 = ie356d700214043d6(cx, fp.wrapping_add(3072), v33, a0, a1, v29);
				v38 = bsl_r(v33, ceq_r(v36, R([vdupq_n_u32(0); 1])), v31);
				v41 = v38;
				break 'b4;
			} else {
				v41 = v31;
				break 'b4;
			}
		}
		'b7: {
			v42 = v41;
			v43 = and_r(v18, v42);
			v44 = bsl_r(v43, splat(4294967295u32 as u32), v20);
			v45 = orr_r(v21, v43);
			v46 = bic_r(v18, v45);
			v47 = any(&v46);
			if v47 {
				v49 = lo::<1, 2>(v27);
				v51 = { let mut b = bits(&v46); let mut o = [0; 8]; if b != 0 { let a = [(v15 as u64); 8]; let xs = words1(v19); let ys = words1((lo::<1, 2>(v29))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v53 = ceq_r(v51, v19);
				v54 = and_r(v46, v53);
				v55 = bsl_r(v54, v49, v44);
				v56 = orr_r(v45, v54);
				v57 = bic_r(v46, v56);
				v58 = bsl_r(v57, v51, v19);
				(v61, v62, v63) = (v56, v58, v55);
				break 'b7;
			} else {
				(v61, v62, v63) = (v45, v19, v44);
				break 'b7;
			}
		}
		v64 = bic_r(v18, v61);
		v65 = any(&v64);
		if v65 {
			(v18, v19, v20, v21) = (v64, v62, v63, v61);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if73f18b5dd694631(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]));
						sta_u32(a1, v47, orr_r(v52, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }])));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
							v79 = orr_r(v74, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
							sta_u32(a1, v69, orr_r(v79, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))) }]));
						v100 = orr_r(v95, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
						v105 = orr_r(v100, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						sta_u32(a1, v91, orr_r(v105, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = ie9ca6ba3cf6d6e78(cx, fp.wrapping_add(0), v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if74d1f6ea0ce7c83(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	'b3: {
		v1 = k;
		v15 = idb2c449feaca3ec3(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3, a4, a5);
		v16 = add64(a2, splat64(324u64 as u64));
		v17 = lda_u32(v16, v1);
		v24 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v25 = i0f9c3232aff60ed5(cx, fp.wrapping_add(3072), v1, a0, v24, splat(a4 as u32));
		v26 = lda_u32(v16, v1);
		v33 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v26, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v35 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v33.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
		v36 = v35;
		v37 = and_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			v40 = ie30eb87158f4e781(cx, fp.wrapping_add(3072), v37, a0, a1, a2, a3, a4);
			v42 = bsl_r(v37, ceq_r(v40, splat(4294967295u32 as u32)), v35);
			v45 = v42;
			break 'b3;
		} else {
			v45 = v35;
			break 'b3;
		}
	}
	'b6: {
		v46 = v45;
		v47 = and_r(v1, v46);
		v48 = any(&v47);
		if v48 {
			v50 = ieba789170b9cdd3d(cx, fp.wrapping_add(3072), v47, a0, v25);
			v52 = bsl_r(v47, ceq_r(v50, R([vdupq_n_u32(0); 1])), v45);
			v55 = v52;
			break 'b6;
		} else {
			v55 = v45;
			break 'b6;
		}
	}
	'b9: {
		v56 = v55;
		v57 = and_r(v1, v56);
		v58 = any(&v57);
		if v58 {
			v60 = i123367bf513ba106(cx, fp.wrapping_add(3072), v57, a0, v25);
			v62 = bsl_r(v57, ceq_r(v60, R([vdupq_n_u32(0); 1])), v55);
			v65 = v62;
			break 'b9;
		} else {
			v65 = v55;
			break 'b9;
		}
	}
	v66 = v65;
	v67 = bic_r(v1, v66);
	return orr_r(v15, bsl_r(v67, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7c7051e404f7c08(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v5, v55);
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
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				ied5c6e6c618b82ff(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(70656);
				ib3774b2d662f427b(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				ic77230b1a267c3bd(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				ia7436bd275c50a63(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `stats_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8135791a3a4f068(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v73: R<2>;
	let mut v80: R<1>;
	let mut v90: R<1>;
	let mut v83: R<1>;
	let mut v88: R<1>;
	let mut v95: bool;
	let mut v97: u32;
	let mut v76: R<2>;
	'b3: {
		v4 = k;
		v20 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v4);
		v22 = lda_u32_o(add64(v20, splat64(0u64 as u64)), v4);
		v23 = fla((fp as u64).wrapping_add(7168), 288);
		v24 = add64(v23, splat64(40u64 as u64));
		v25 = fla((fp as u64).wrapping_add(16640), 248);
		v26 = (l64(a0)[first(&v4) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = (l64(a1)[first(&v4) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v37 = (fp as u64).wrapping_add(16640);
			v38 = (fp as u64).wrapping_add(51712);
			i967f7f3663ee98f7(cx, fp.wrapping_add(34304), v4, a0, a1, v37.wrapping_sub(v38));
			break 'b3;
		} else {
			v42 = (fp as u64).wrapping_add(16640);
			v43 = (fp as u64).wrapping_add(51712);
			ic0ae043ee8f5df4c(cx, fp.wrapping_add(34304), v4, v26, v30, v42.wrapping_sub(v43));
			break 'b3;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), at((fp as u64).wrapping_add(16640), iota(0), 248), &v4, 248);
	v49 = lda_u64(add64(a1, splat64(336u64 as u64)), v4);
	stj_u32(v4, (lo::<1, 2>(v49)), |j| (((fp as u64).wrapping_add(7168)).wrapping_add(j as u64 * 288)) as *mut u8);
	v52 = fla((fp as u64).wrapping_add(7172), 288);
	v54 = lda_u64(add64(a1, splat64(344u64 as u64)), v4);
	stj_u32(v4, (lo::<1, 2>(v54)), |j| (((fp as u64).wrapping_add(7172)).wrapping_add(j as u64 * 288)) as *mut u8);
	v57 = fla((fp as u64).wrapping_add(7176), 288);
	v59 = lda_u64(add64(a1, splat64(352u64 as u64)), v4);
	stj_u32(v4, (lo::<1, 2>(v59)), |j| (((fp as u64).wrapping_add(7176)).wrapping_add(j as u64 * 288)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(7180), 288);
	stj_u32(v4, v22, |j| (((fp as u64).wrapping_add(7180)).wrapping_add(j as u64 * 288)) as *mut u8);
	v64 = fla((fp as u64).wrapping_add(7184), 288);
	stj_u32(v4, splat(6u32 as u32), |j| (((fp as u64).wrapping_add(7184)).wrapping_add(j as u64 * 288)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(7188), 288);
	stj_u32(v4, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(7188)).wrapping_add(j as u64 * 288)) as *mut u8);
	v69 = 0u32;
	'l4: loop {
		'b7: {
			v70 = add64(v23, splat64(24u64 as u64));
			v72 = ((v69 as u64)).wrapping_mul(4u64);
			v73 = add64(v70, splat64(v72 as u64));
			if ((v69 == 0u32)) {
				v80 = id451d1abaada4451(cx, fp.wrapping_add(34304), v4, v24);
				v90 = v80;
				break 'b7;
			} else {
				v83 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))) as *const u8, iota(0), 288);
				v88 = lda_u32(add64(a1, cat_w(add_r(add_r(v83, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v90 = v88;
				break 'b7;
			}
		}
		'b12: {
			stj_u32(v4, R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v90, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)) }]), |j| (((fp as u64).wrapping_add(7168).wrapping_add(24u64).wrapping_add((v72 as u64))).wrapping_add(j as u64 * 288)) as *mut u8);
			v95 = any(&v4);
			if v95 {
				v97 = v69.wrapping_add(1u32);
				if v95 {
					if ((v97 < 3u32)) {
						v69 = v97;
						continue 'l4;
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
		v76 = fla((fp as u64).wrapping_add(25088), 288);
		cpyb((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(7168), &v4, 288);
		return ;
	}
}

/// `ch_single`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if81823166e04d2aa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v17: bool;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v37: R<1>;
	let mut v58: R<2>;
	let mut v60: u32;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v135: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	v4 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v20 = i4f1258834701d08a(cx, fp.wrapping_add(10752), v4, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31) = (v4, v20, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v9, splat(if v17 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v22);
			if v32 {
				v41 = cne_r(v23, splat(4294967295u32 as u32));
				v42 = and_r(v22, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v46 = i39a77b21ccc7692f(cx, fp.wrapping_add(18432), v42, a0, splat(v19 as u32), v23, splat(2u32 as u32));
						v47 = bsl_w(v42, v46, v24);
						v48 = i39a77b21ccc7692f(cx, fp.wrapping_add(18432), v42, a0, splat(v19 as u32), v23, splat(3u32 as u32));
						v49 = bsl_w(v42, v48, v25);
						v50 = bsl_r(v42, splat(if false { u32::MAX } else { 0 }), v26);
						v51 = i39a77b21ccc7692f(cx, fp.wrapping_add(10752), v42, a0, splat(v19 as u32), v23, splat(4u32 as u32));
						v52 = i882deb46eed78ebe(cx, fp.wrapping_add(10752), v42, a1, v51);
						v53 = v52;
						v54 = bic_r(v42, v53);
						v55 = any(&v54);
						if v55 {
							v58 = i39a77b21ccc7692f(cx, fp.wrapping_add(10752), v54, a0, splat(v19 as u32), v23, splat(4u32 as u32));
							v60 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
							v63 = bsl_r(v54, eq64(v58, splat64(((v60 as i64)) as u64)), v52);
							v66 = v63;
							break 'b9;
						} else {
							v66 = v52;
							break 'b9;
						}
					}
					'b14: {
						v67 = v66;
						v68 = and_r(v42, v67);
						v69 = bic_r(v42, v68);
						v70 = bic_r(v69, v27);
						v71 = any(&v70);
						if v71 {
							v73 = i39a77b21ccc7692f(cx, fp.wrapping_add(10752), v70, a0, splat(v19 as u32), v23, splat(5u32 as u32));
							v74 = i3e03084596fe6114(cx, fp.wrapping_add(10752), v70, a0, a2, a3, v47, v49);
							v75 = i067df48eef16ca5c(cx, fp.wrapping_add(10752), v70, a1, v73, v74);
							v77 = ceq_r(v75, splat(4294967295u32 as u32));
							v78 = and_r(v70, v77);
							v79 = bsl_r(v78, splat(if false { u32::MAX } else { 0 }), v28);
							v80 = orr_r(v27, v78);
							v81 = bic_r(v70, v68);
							v82 = bic_r(v81, v80);
							v83 = any(&v82);
							if v83 {
								v94 = i78d5db25f7717939(cx, fp.wrapping_add(10752), v82, a0, a2, a3, v47, v49, (0i64 as i64));
								v96 = ceq_r(v94, splat(4294967295u32 as u32));
								v97 = and_r(v82, v96);
								v98 = bsl_r(v97, splat(if false { u32::MAX } else { 0 }), v79);
								v99 = orr_r(v80, v97);
								v100 = bic_r(v82, v68);
								v101 = bic_r(v100, v99);
								v102 = any(&v101);
								if v102 {
									v105 = cat_w(v94, R([vdupq_n_u32(0); 1]));
									v106 = fla((fp as u64).wrapping_add(9728), 8);
									v107 = i0e7e241ac6803d02(cx, fp.wrapping_add(10752), v101, splat64(a0 as u64), a2, v105, v106);
									v109 = cne_r(v107, splat(1u32 as u32));
									v110 = and_r(v101, v109);
									v111 = bsl_r(v110, splat(if false { u32::MAX } else { 0 }), v98);
									v112 = orr_r(v99, v110);
									v113 = bic_r(v101, v68);
									v114 = bic_r(v113, v112);
									v115 = any(&v114);
									if v115 {
										v118 = v29;
										v119 = and_r(v114, v118);
										v120 = ld64n((fp as u64).wrapping_add(9728) as u64);
										v123 = and_r(v29, ne64(v30, v120));
										v124 = and_r(v114, v123);
										v125 = bsl_r(v124, splat(if false { u32::MAX } else { 0 }), v111);
										v126 = orr_r(v112, v124);
										v127 = bic_r(v114, v68);
										v128 = bic_r(v127, v126);
										v129 = bsl_r(v128, splat(if true { u32::MAX } else { 0 }), v31);
										v130 = bsl_r(v128, splat(if true { u32::MAX } else { 0 }), v29);
										v131 = ld64n((fp as u64).wrapping_add(9728) as u64);
										v132 = bsl_w(v128, v131, v30);
										(v86, v87, v88, v89, v90) = (v126, v125, v130, v132, v129);
										break 'b14;
									} else {
										(v86, v87, v88, v89, v90) = (v112, v111, v29, v30, v31);
										break 'b14;
									}
								} else {
									(v86, v87, v88, v89, v90) = (v99, v98, v29, v30, v31);
									break 'b14;
								}
							} else {
								(v86, v87, v88, v89, v90) = (v80, v79, v29, v30, v31);
								break 'b14;
							}
						} else {
							(v86, v87, v88, v89, v90) = (v27, v28, v29, v30, v31);
							break 'b14;
						}
					}
					v91 = bic_r(v42, v86);
					v92 = any(&v91);
					if v92 {
						v135 = i5c6a6ec2b2b05d1a(cx, fp.wrapping_add(10752), v91, a0, a2, a3, v50, v47, v49);
						(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31) = (v91, v135, v47, v49, v50, v86, v87, v88, v89, v90);
						continue 'l1;
					} else {
						(v34, v35, v36) = (v86, v90, v87);
						break 'b6;
					}
				} else {
					(v34, v35, v36) = (v27, v31, v28);
					break 'b6;
				}
			} else {
				(v34, v35, v36) = (v27, v31, v28);
				break 'b6;
			}
		}
		v37 = bic_r(v4, v34);
		return bsl_r(v37, v35, v36);
	}
}

/// `po_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if81fdc75e396bcef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>) -> R<1> {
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
	v12 = ia69ba98852361850(cx, fp.wrapping_add(12800), v3, a0, a1, a2);
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v27, splat64((0i64 as i64) as u64), o)); }
					v33 = if6eb9dcf8696f13b(cx, fp.wrapping_add(12800), v27, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v15, v31);
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = ld64n((fp as u64).wrapping_add(12032) as u64);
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

/// `text_unicode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if82f60a4040899bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v119: bool;
	let mut v65: bool;
	let mut v141: bool;
	let mut v139: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v101: u8;
	let mut v143: bool;
	let mut v109: u8;
	let mut v114: u32;
	let mut v115: u32;
	let mut v124: u32;
	let mut v122: u32;
	let mut v133: u32;
	let mut v135: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = iefc92379a6f1352e(cx, fp.wrapping_add(3584), v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = ie16656ce3f7f61fd(cx, fp.wrapping_add(3584), v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						if ((v40 < v19)) {
							if ((v19.wrapping_sub(v40) > 1u32)) {
								v101 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v101 as i32)) == (92i64 as i32))) {
									v109 = (((v20.wrapping_add(((v40.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
									if ((((v109 as i32)) == (117i64 as i32))) {
										'b52: {
											v114 = v40.wrapping_add(2u32);
											v115 = iefc92379a6f1352e(cx, fp.wrapping_add(3584), v1, v20, v114, v19, 4u32);
											if ((v115 == 4294967295u32)) {
												v124 = 4294967295u32;
												break 'b52;
											} else {
												v122 = ie16656ce3f7f61fd(cx, fp.wrapping_add(3584), v1, v20, v114, v115);
												v124 = v122;
												break 'b52;
											}
										}
										if ((v124 >= 56320u32)) {
											if ((v124 < 57344u32)) {
												(((a1 as u64)) as *mut u32).write_unaligned(v115);
												v133 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
												v135 = v133.wrapping_add(v124.wrapping_sub(56320u32));
												v84 = v135;
												break 'b11;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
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
			'b38: {
				v119 = (v41 < 55296u32);
				if v119 {
					v141 = v119;
					break 'b38;
				} else {
					v139 = (v41 >= 57344u32);
					if v139 {
						v143 = (v41 <= 1114111u32);
						v141 = v143;
						break 'b38;
					} else {
						v141 = v139;
						break 'b38;
					}
				}
			}
			if v141 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `rel_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8623cc204460d79(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if864d1a367907f58(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v30: u32;
	'b3: {
		v0 = k;
		v8 = i987c56b034ed972e(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v12 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	'b6: {
		v19 = i483c3f267faa6546(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		if ((v19 < v18)) {
			v24 = v18;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	'b9: {
		v25 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v24 < v25)) {
			v30 = v24;
			break 'b9;
		} else {
			v30 = v25;
			break 'b9;
		}
	}
	return v30;
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if89ad023de82fd6c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v51: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(52736);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(35840);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(32768), v2, v19, v16, v20.wrapping_sub(v21));
		v24 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v24);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v28 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v27);
		v29 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (fp as u64).wrapping_add(28928);
		v35 = (fp as u64).wrapping_add(46592);
		i6f16174e505e7481(cx, fp.wrapping_add(32768), v2, v28, v11, v33, v34.wrapping_sub(v35));
		v39 = (((v34.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = (((v34.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v43 = (((v29 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v51 = 0u32;
			break 'b3;
		} else {
			v49 = v41.wrapping_mul(v39);
			v51 = v49;
			break 'b3;
		}
	}
	return v51;
}

/// `po_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8add2e9ff8e41ff(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v12 = clt_r(a2, splat(64u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v12);
		v15 = any(&v13);
		if v15 {
			v18 = lda_u64(add64(a1, splat64(16u64 as u64)), v13);
			v20 = lda_u32(add64(a1, splat64(56u64 as u64)), v13);
			v21 = add_r(v20, splat(1712u32 as u32));
			v26 = lda_u32_o(add64(v18, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v13);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v14);
		if v30 {
			v32 = lda_u64(a1, v14);
			v34 = iebf596d1d7911fab(cx, fp.wrapping_add(11776), v14, a0, v32, add64(a1, splat64(72u64 as u64)), a2);
			v35 = bsl_r(v14, v34, v29);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v29;
			break 'b6;
		}
	}
	return v38;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8b3e8c18ebdcca6(cx: &Cx, fp: *mut u8, k: R<1>) {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8c0699a70bbb091(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(a2)[first(&v36) & 7] as u32);
			v38 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if94c418d73bf05f7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v0 = k;
		v5 = iac7738bbd01e82d9(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			v12 = (fp as u64).wrapping_add(6400);
			v13 = (fp as u64).wrapping_add(18432);
			ib98c7d81f1ec0611(cx, fp.wrapping_add(9728), v8, a0, v5, v12.wrapping_sub(v13));
			v16 = i8d2e60e6210b3c36(cx, fp.wrapping_add(9728), v8, splat64(a0 as u64), a1, v5, v11, splat(a2 as u32));
			v17 = bsl_r(v8, v16, v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	return v20;
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9590fc88eff9ac3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v14: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v119: R<1>;
	let mut v116: u32;
	let mut v117: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v154: bool;
	let mut v133: R<1>;
	let mut v158: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: R<2>;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: u32;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v194: u32;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v192: u32;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v195: R<2>;
	let mut v197: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u64;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v218: R<2>;
	let mut v219: u64;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: u64;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: u64;
	let mut v232: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v282: bool;
	let mut v256: u32;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v284: R<1>;
	let mut v260: u64;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v269: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v285: u32;
	let mut v271: u32;
	let mut v301: R<1>;
	v14 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(52224);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(35328), v14, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(8704), 176);
	v71 = (l64(v70)[first(&v14) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i1589d6829c219f01(cx, fp.wrapping_add(35328), v14, a29);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i31c96e1c255d59d3(cx, fp.wrapping_add(35328), v14, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v93 = a29.wrapping_sub(v77);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = v94;
			v96 = and_r(v14, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v99 = a27.wrapping_add(0u64);
					v104 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v105 = (v93 >= v104);
					if v105 {
						v119 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v116 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v117 = (v116 != 0u32);
							if v117 {
								v132 = splat(if v117 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v128 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v130 = bsl_r(v96, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
								v132 = v130;
								break 'b13;
							}
						}
						v133 = bsl_r(v96, v132, splat(if v105 { u32::MAX } else { 0 }));
						v119 = v133;
						break 'b8;
					}
				}
				v120 = v119;
				v121 = bic_r(v96, v120);
				v123 = (words1(bsl_r(v121, splat(0u32 as u32), splat(1u32 as u32)))[first(&v96) & 7] as u32);
				(((v99 as u64)) as *mut u32).write_unaligned(v123);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v110 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v111 = (v110 != 0u32);
		if v111 {
			return ;
		} else {
			v137 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = i3da52405010071fc(cx, fp.wrapping_add(35328), v14, v66, v137);
			v139 = (fp as u64).wrapping_add(35328);
			core::ptr::copy((v66 as u64) as *const u8, (v139 as u64) as *mut u8, 176);
			v141 = (((v84 as u64)) as *const u64).read_unaligned();
			v143 = i3da52405010071fc(cx, fp.wrapping_add(41984), v14, v139, ((v141 as u32)));
			v145 = (((v81.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v146 = i3da52405010071fc(cx, fp.wrapping_add(35328), v14, v66, v145);
			v148 = (((v143.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v154 = i420471b791297785(cx, fp.wrapping_add(35328), v14, v92, 2u32, ((428u32.wrapping_add(4u32.wrapping_mul((((v148 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v154)) {
				return ;
			} else {
				'b18: {
					v158 = (v93 == 0u32);
					if v158 {
						v162 = v94;
						break 'b18;
					} else {
						v162 = splat(if v158 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v163 = v162;
					v164 = and_r(v14, v163);
					v165 = any(&v164);
					if v165 {
						'b25: {
							v167 = fla((fp as u64).wrapping_add(22016), 16);
							v169 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v170 = i3da52405010071fc(cx, fp.wrapping_add(35328), v164, v66, v169);
							v171 = fla((fp as u64).wrapping_add(35584), 16);
							zrob((fp as u64).wrapping_add(35584), &v164, 16);
							stj_u64(v164, splat64(v170 as u64), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(j as u64 * 16)) as *mut u8);
							v174 = fla((fp as u64).wrapping_add(35592), 16);
							v176 = (((v170.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							stj_u32(v164, splat(v176 as u32), |j| (((fp as u64).wrapping_add(35592)).wrapping_add(j as u64 * 16)) as *mut u8);
							v178 = fla((fp as u64).wrapping_add(36352), 16);
							cpyb((fp as u64).wrapping_add(36352), (fp as u64).wrapping_add(35584), &v164, 16);
							v180 = fla((fp as u64).wrapping_add(22528), 16);
							cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35584), &v164, 16);
							cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(35584), &v164, 16);
							if v165 {
								v194 = 0u32;
								'l24: loop {
									'b31: {
										v195 = fla((fp as u64).wrapping_add(23296), 24);
										v197 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
										v200 = v197.wrapping_sub(4u32).wrapping_sub(8u32).wrapping_add(v194);
										v201 = (fp as u64).wrapping_add(24064);
										v202 = (fp as u64).wrapping_add(37888);
										ied9faaa5b015968c(cx, fp.wrapping_add(35328), v164, v146, v200, v201.wrapping_sub(v202));
										v205 = fla((fp as u64).wrapping_add(24064), 24);
										v206 = (l64(v205)[first(&v164) & 7] as u64);
										core::ptr::copy((v206 as u64) as *const u8, (v201 as u64) as *mut u8, 24);
										cpy(at((fp as u64).wrapping_add(23296), iota(0), 24), [(v201 as u64); 8], &v164, 24);
										v209 = ica15b9188591ccca(cx, fp.wrapping_add(35328), v164, v195);
										v210 = ica31d4b0485a7301(cx, fp.wrapping_add(35328), v164, v167, v195, v209);
										if ((v194 == 7u32)) {
											v256 = 8u32;
											break 'b31;
										} else {
											if ((v194 == 6u32)) {
												v256 = 6u32;
												break 'b31;
											} else {
												v269 = v194.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
												v256 = v269;
												break 'b31;
											}
										}
									}
									v260 = v138.wrapping_add(((388u32.wrapping_add(4u32.wrapping_mul(v256)) as u64)));
									v262 = ceq_r(v210, splat(4294967295u32 as u32));
									v263 = bic_r(v164, v262);
									(((v260 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v263, v210, splat(0u32 as u32)))[last(&v164)] as u32));
									if v165 {
										v271 = v194.wrapping_add(1u32);
										if v165 {
											if ((v271 < 8u32)) {
												v194 = v271;
												continue 'l24;
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
							} else {
								break 'b25;
							}
						}
						v213 = (fp as u64).wrapping_add(23040);
						v214 = (fp as u64).wrapping_add(23808);
						v215 = (fp as u64).wrapping_add(37888);
						ied9faaa5b015968c(cx, fp.wrapping_add(35328), v164, v146, 104u32, v214.wrapping_sub(v215));
						v218 = fla((fp as u64).wrapping_add(23808), 24);
						v219 = (l64(v218)[first(&v164) & 7] as u64);
						core::ptr::copy((v219 as u64) as *const u8, (v214 as u64) as *mut u8, 24);
						core::ptr::copy((v214 as u64) as *const u8, (v213 as u64) as *mut u8, 24);
						v222 = i534b297211da3db4(cx, fp.wrapping_add(35328), v164, v213);
						v223 = ica31d4b0485a7301(cx, fp.wrapping_add(35328), v164, v167, splat64(v213 as u64), v222);
						v224 = v138.wrapping_add(424u64);
						v226 = ceq_r(v223, splat(4294967295u32 as u32));
						v227 = bic_r(v164, v226);
						(((v224 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v227, v223, splat(0u32 as u32)))[last(&v164)] as u32));
						v230 = (fp as u64).wrapping_add(24832);
						v232 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
						v234 = v232.wrapping_sub(33u32).wrapping_add(7u32);
						v235 = (fp as u64).wrapping_add(25600);
						ied9faaa5b015968c(cx, fp.wrapping_add(35328), v164, v146, v234, v235.wrapping_sub(v215));
						v238 = fla((fp as u64).wrapping_add(25600), 24);
						v239 = (l64(v238)[first(&v164) & 7] as u64);
						core::ptr::copy((v239 as u64) as *const u8, (v235 as u64) as *mut u8, 24);
						core::ptr::copy((v235 as u64) as *const u8, (v230 as u64) as *mut u8, 24);
						v242 = i534b297211da3db4(cx, fp.wrapping_add(35328), v164, v230);
						v243 = ica31d4b0485a7301(cx, fp.wrapping_add(35328), v164, v167, splat64(v230 as u64), v242);
						v244 = v138.wrapping_add(416u64);
						v246 = ceq_r(v243, splat(4294967295u32 as u32));
						v247 = bic_r(v164, v246);
						(((v244 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v247, v243, splat(0u32 as u32)))[last(&v164)] as u32));
						break 'b23;
					} else {
						break 'b23;
					}
				}
				v185 = fla((fp as u64).wrapping_add(22016), 184);
				v186 = fla((fp as u64).wrapping_add(27904), 184);
				v187 = (fp as u64).wrapping_add(27904);
				v188 = (fp as u64).wrapping_add(47616);
				i7b62087a6382782b(cx, fp.wrapping_add(35328), v14, v66, v143, v146, v93, v187.wrapping_sub(v188));
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(27904), &v14, 184);
				v192 = i304c98c17590623b(cx, fp.wrapping_add(35328), v14, v66, v143, v93);
				(v279, v280, v281) = (v14, a30, splat(0u32 as u32));
				'l26: loop {
					'b36: {
						v282 = any(&v279);
						if v282 {
							v288 = clt_r(v280, splat(v192 as u32));
							v289 = and_r(v279, v288);
							v290 = any(&v289);
							if v290 {
								v293 = i2be9dd32111755cd(cx, fp.wrapping_add(35328), v289, v185, v280);
								v294 = v293;
								v295 = bic_r(v289, v294);
								v298 = bsl_r(v289, add_r(v281, bsl_r(v295, splat(0u32 as u32), splat(1u32 as u32))), v281);
								if v290 {
									v301 = add_r(v280, splat(a31 as u32));
									(v279, v280, v281) = (v289, v301, v298);
									continue 'l26;
								} else {
									v284 = v298;
									break 'b36;
								}
							} else {
								v284 = v281;
								break 'b36;
							}
						} else {
							v284 = v281;
							break 'b36;
						}
					}
					v285 = i8e40625a592b06d0(cx, fp.wrapping_add(35328), v14, v284, a30, a31, a27);
					if v97 {
						(((v138.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v93)) as u64))) as u64)) as *mut u32).write_unaligned(v285);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

