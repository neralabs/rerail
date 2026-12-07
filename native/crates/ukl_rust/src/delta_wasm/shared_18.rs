//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i35505d565beaf159(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ieda147e832ec3f01(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i359ae325b77c2fa9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	'b3: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v13 = i9ae9f75258d2bd37(cx, fp.wrapping_add(2560), v4, a0, a2);
		v15 = lda_u32(add64(v13, splat64(4u64 as u64)), v4);
		v17 = ceq_r(v15, splat(0u32 as u32));
		v18 = and_r(v4, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i6692f7205d1e28ec(cx, fp.wrapping_add(2560), v18, v13, a1);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v26 = bic_r(v4, v24);
		v27 = any(&v26);
		if v27 {
			v29 = ia7388196fdf7f68b(cx, fp.wrapping_add(2560), v26, a0, 0u32);
			v30 = i4b18f82eb9b232c5(cx, fp.wrapping_add(2560), v26, v29, a1);
			v32 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(2560), v26, add64(v13, splat64(8u64 as u64)), a1);
			v34 = lda_u32(add64(v13, splat64(0u64 as u64)), v26);
			v35 = ceq_r(v34, splat(0u32 as u32));
			v38 = orr_r(v35, cge_r(v34, splat(63u32 as u32)));
			v39 = and_r(v26, v38);
			v41 = bsl_w(v39, add64(v32, v30), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v44 = any(&v43);
			if v44 {
				v50 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(2560), v43, add64(v13, splat64(72u64 as u64)), a1);
				v51 = cat_w(v34, R([vdupq_n_u32(0); 2]));
				v56 = add64(v50, and_r(v30, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v51), splat(63))), splat64(1u64 as u64))));
				v61 = shlv64(add64(v32, sarv64(v30, and_r(lo::<2, 4>(cat_w(v34, R([vdupq_n_u32(0); 2]))), splat(63)))), and_r(lo::<2, 4>(v51), splat(63)));
				v65 = bsl_w(v43, orr_r(v61, v56), v41);
				v47 = v65;
				break 'b8;
			} else {
				v47 = v41;
				break 'b8;
			}
		} else {
			v47 = v25;
			break 'b8;
		}
	}
	return v47;
}

/// `same_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i35be46505485c1b3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i019fa1dce00c7c77(cx, fp.wrapping_add(7680), v15, a0, a1, a2, v16);
				v20 = i682f4450f41c3e7d(cx, fp.wrapping_add(7680), v15, a3, a4, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i35f36ab9d760dc27(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ief30b594d00a325c(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ch_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3640bdc7020b2d14(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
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
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 384);
			v19 = fla((fp as u64).wrapping_add(40704), 384);
			v20 = (fp as u64).wrapping_add(52992);
			i95cfc2da765b5ff9(cx, fp.wrapping_add(77824), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(96256);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(40704), iota(0), 384), [(v20 as u64); 8], &v1, 384);
			v25 = fla((fp as u64).wrapping_add(41008), 384);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 384)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(40984), 384);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 384)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(40968), 384);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 384)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(40976), 384);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(40976)).wrapping_add(j as u64 * 384)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(65536), 384);
			cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(40704), &v1, 384);
			v35 = fla((fp as u64).wrapping_add(20480), 384);
			cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(65536), &v1, 384);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v1, 384);
			v38 = iefd9649b1efbedb3(cx, fp.wrapping_add(33792), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, a3);
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, a4), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = iefd9649b1efbedb3(cx, fp.wrapping_add(33792), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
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

/// `wave_head_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36501e1cf6e6dd9a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v122: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v146: u32;
	let mut v141: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v159: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: u32;
	let mut v191: u32;
	let mut v173: u32;
	let mut v199: u32;
	let mut v194: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v212: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u64;
	let mut v234: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v240: u32;
	let mut v244: u32;
	let mut v226: u32;
	let mut v252: u32;
	let mut v247: u32;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v265: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v274: u64;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v293: u32;
	let mut v297: u32;
	let mut v279: u32;
	let mut v305: u32;
	let mut v300: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v314: u64;
	let mut v318: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v324: u32;
	let mut v325: u64;
	let mut v327: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v344: u32;
	let mut v346: u32;
	let mut v350: u32;
	let mut v332: u32;
	let mut v358: u32;
	let mut v353: u32;
	let mut v360: u32;
	let mut v361: u64;
	let mut v362: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v371: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v380: u64;
	let mut v393: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v397: u32;
	let mut v399: u32;
	let mut v403: u32;
	let mut v385: u32;
	let mut v411: u32;
	let mut v406: u32;
	let mut v413: u32;
	let mut v414: u64;
	let mut v415: u32;
	let mut v418: u64;
	let mut v419: u32;
	let mut v420: u64;
	let mut v424: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v433: u64;
	let mut v446: u64;
	let mut v447: u32;
	let mut v448: u64;
	let mut v450: u32;
	let mut v452: u32;
	let mut v456: u32;
	let mut v438: u32;
	let mut v464: u32;
	let mut v459: u32;
	let mut v466: u32;
	let mut v467: u64;
	let mut v468: u32;
	let mut v471: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v477: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v486: u64;
	let mut v499: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v503: u32;
	let mut v505: u32;
	let mut v509: u32;
	let mut v491: u32;
	let mut v512: u32;
	let mut v514: u32;
	let mut v515: u64;
	let mut v516: u32;
	let mut v519: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v525: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v534: u64;
	let mut v539: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20992), v13);
	v70 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v75 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20992), v13, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v79 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20992), v13, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v65) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v96 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v104 = v97;
				break 'b5;
			} else {
				v101 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v102 = (v101 != 0u32);
				v104 = v102;
				break 'b5;
			}
		}
		if v104 {
			return ;
		} else {
			v109 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v114 = (((v93.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v116 = cge_r(v109, splat(v114 as u32));
			v117 = and_r(v13, v116);
			v118 = bic_r(v13, v117);
			v119 = any(&v118);
			if v119 {
				'b14: {
					v121 = v86.wrapping_add(16u64);
					v122 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v128 = v83.wrapping_add(52u64);
							v129 = (((v128 as u64)) as *const u32).read_unaligned();
							v130 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v129);
							v132 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v134 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v138 = v132.wrapping_add(128u32.wrapping_mul(v134.wrapping_mul(8u32).wrapping_add(0u32)));
							if v119 {
								v146 = 0u32;
								'l15: loop {
									v148 = (((v83.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v149 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v148);
									v150 = 4u32.wrapping_mul(v146);
									v153 = v149.wrapping_add(((344u32.wrapping_add(v150) as u64)));
									v154 = (((v128 as u64)) as *const u32).read_unaligned();
									v155 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v154);
									v159 = (((v155.wrapping_add(((v138.wrapping_add(v150) as u64))) as u64)) as *const u32).read_unaligned();
									(((v153 as u64)) as *mut u32).write_unaligned(v159);
									if v119 {
										v173 = v146.wrapping_add(1u32);
										if v119 {
											if ((v173 < 32u32)) {
												v146 = v173;
												continue 'l15;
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
						}
						v162 = v83.wrapping_add(20u64);
						v163 = (((v162 as u64)) as *const u32).read_unaligned();
						v164 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v163);
						v165 = (((v162 as u64)) as *const u32).read_unaligned();
						v166 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v118, v74, v165);
						v168 = (((v166.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v118, v164, v168);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v141 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v141.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v181 = v83.wrapping_add(52u64);
							v182 = (((v181 as u64)) as *const u32).read_unaligned();
							v183 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v182);
							v185 = (((v183.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v187 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v191 = v185.wrapping_add(128u32.wrapping_mul(v187.wrapping_mul(8u32).wrapping_add(1u32)));
							if v119 {
								v199 = 0u32;
								'l26: loop {
									v201 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v202 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v201);
									v203 = 4u32.wrapping_mul(v199);
									v206 = v202.wrapping_add(((344u32.wrapping_add(v203) as u64)));
									v207 = (((v181 as u64)) as *const u32).read_unaligned();
									v208 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v207);
									v212 = (((v208.wrapping_add(((v191.wrapping_add(v203) as u64))) as u64)) as *const u32).read_unaligned();
									(((v206 as u64)) as *mut u32).write_unaligned(v212);
									if v119 {
										v226 = v199.wrapping_add(1u32);
										if v119 {
											if ((v226 < 32u32)) {
												v199 = v226;
												continue 'l26;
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
							} else {
								break 'b27;
							}
						}
						v215 = v83.wrapping_add(24u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v118, v74, v218);
						v221 = (((v219.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v118, v217, v221);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v194 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v194.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v234 = v83.wrapping_add(52u64);
							v235 = (((v234 as u64)) as *const u32).read_unaligned();
							v236 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v235);
							v238 = (((v236.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v240 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v244 = v238.wrapping_add(128u32.wrapping_mul(v240.wrapping_mul(8u32).wrapping_add(2u32)));
							if v119 {
								v252 = 0u32;
								'l39: loop {
									v254 = (((v83.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v255 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v254);
									v256 = 4u32.wrapping_mul(v252);
									v259 = v255.wrapping_add(((344u32.wrapping_add(v256) as u64)));
									v260 = (((v234 as u64)) as *const u32).read_unaligned();
									v261 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v260);
									v265 = (((v261.wrapping_add(((v244.wrapping_add(v256) as u64))) as u64)) as *const u32).read_unaligned();
									(((v259 as u64)) as *mut u32).write_unaligned(v265);
									if v119 {
										v279 = v252.wrapping_add(1u32);
										if v119 {
											if ((v279 < 32u32)) {
												v252 = v279;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v268 = v83.wrapping_add(28u64);
						v269 = (((v268 as u64)) as *const u32).read_unaligned();
						v270 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v269);
						v271 = (((v268 as u64)) as *const u32).read_unaligned();
						v272 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v118, v74, v271);
						v274 = (((v272.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v118, v270, v274);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v247 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v247.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v287 = v83.wrapping_add(52u64);
							v288 = (((v287 as u64)) as *const u32).read_unaligned();
							v289 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v288);
							v291 = (((v289.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v293 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v297 = v291.wrapping_add(128u32.wrapping_mul(v293.wrapping_mul(8u32).wrapping_add(3u32)));
							if v119 {
								v305 = 0u32;
								'l52: loop {
									v307 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v307);
									v309 = 4u32.wrapping_mul(v305);
									v312 = v308.wrapping_add(((344u32.wrapping_add(v309) as u64)));
									v313 = (((v287 as u64)) as *const u32).read_unaligned();
									v314 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v313);
									v318 = (((v314.wrapping_add(((v297.wrapping_add(v309) as u64))) as u64)) as *const u32).read_unaligned();
									(((v312 as u64)) as *mut u32).write_unaligned(v318);
									if v119 {
										v332 = v305.wrapping_add(1u32);
										if v119 {
											if ((v332 < 32u32)) {
												v305 = v332;
												continue 'l52;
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
							} else {
								break 'b53;
							}
						}
						v321 = v83.wrapping_add(32u64);
						v322 = (((v321 as u64)) as *const u32).read_unaligned();
						v323 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v322);
						v324 = (((v321 as u64)) as *const u32).read_unaligned();
						v325 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v118, v74, v324);
						v327 = (((v325.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v118, v323, v327);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v300 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v300.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v340 = v83.wrapping_add(52u64);
							v341 = (((v340 as u64)) as *const u32).read_unaligned();
							v342 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v341);
							v344 = (((v342.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v346 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v350 = v344.wrapping_add(128u32.wrapping_mul(v346.wrapping_mul(8u32).wrapping_add(4u32)));
							if v119 {
								v358 = 0u32;
								'l65: loop {
									v360 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v361 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v360);
									v362 = 4u32.wrapping_mul(v358);
									v365 = v361.wrapping_add(((344u32.wrapping_add(v362) as u64)));
									v366 = (((v340 as u64)) as *const u32).read_unaligned();
									v367 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v366);
									v371 = (((v367.wrapping_add(((v350.wrapping_add(v362) as u64))) as u64)) as *const u32).read_unaligned();
									(((v365 as u64)) as *mut u32).write_unaligned(v371);
									if v119 {
										v385 = v358.wrapping_add(1u32);
										if v119 {
											if ((v385 < 32u32)) {
												v358 = v385;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v374 = v83.wrapping_add(36u64);
						v375 = (((v374 as u64)) as *const u32).read_unaligned();
						v376 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v375);
						v377 = (((v374 as u64)) as *const u32).read_unaligned();
						v378 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v118, v74, v377);
						v380 = (((v378.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v118, v376, v380);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v353 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v353.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v393 = v83.wrapping_add(52u64);
							v394 = (((v393 as u64)) as *const u32).read_unaligned();
							v395 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v394);
							v397 = (((v395.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v399 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v403 = v397.wrapping_add(128u32.wrapping_mul(v399.wrapping_mul(8u32).wrapping_add(5u32)));
							if v119 {
								v411 = 0u32;
								'l78: loop {
									v413 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v414 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v413);
									v415 = 4u32.wrapping_mul(v411);
									v418 = v414.wrapping_add(((344u32.wrapping_add(v415) as u64)));
									v419 = (((v393 as u64)) as *const u32).read_unaligned();
									v420 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v419);
									v424 = (((v420.wrapping_add(((v403.wrapping_add(v415) as u64))) as u64)) as *const u32).read_unaligned();
									(((v418 as u64)) as *mut u32).write_unaligned(v424);
									if v119 {
										v438 = v411.wrapping_add(1u32);
										if v119 {
											if ((v438 < 32u32)) {
												v411 = v438;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v427 = v83.wrapping_add(40u64);
						v428 = (((v427 as u64)) as *const u32).read_unaligned();
						v429 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v428);
						v430 = (((v427 as u64)) as *const u32).read_unaligned();
						v431 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v118, v74, v430);
						v433 = (((v431.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v118, v429, v433);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v406 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v406.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v446 = v83.wrapping_add(52u64);
							v447 = (((v446 as u64)) as *const u32).read_unaligned();
							v448 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v447);
							v450 = (((v448.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v452 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v456 = v450.wrapping_add(128u32.wrapping_mul(v452.wrapping_mul(8u32).wrapping_add(6u32)));
							if v119 {
								v464 = 0u32;
								'l91: loop {
									v466 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v467 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v466);
									v468 = 4u32.wrapping_mul(v464);
									v471 = v467.wrapping_add(((344u32.wrapping_add(v468) as u64)));
									v472 = (((v446 as u64)) as *const u32).read_unaligned();
									v473 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v472);
									v477 = (((v473.wrapping_add(((v456.wrapping_add(v468) as u64))) as u64)) as *const u32).read_unaligned();
									(((v471 as u64)) as *mut u32).write_unaligned(v477);
									if v119 {
										v491 = v464.wrapping_add(1u32);
										if v119 {
											if ((v491 < 32u32)) {
												v464 = v491;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v480 = v83.wrapping_add(44u64);
						v481 = (((v480 as u64)) as *const u32).read_unaligned();
						v482 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v481);
						v483 = (((v480 as u64)) as *const u32).read_unaligned();
						v484 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v118, v74, v483);
						v486 = (((v484.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v118, v482, v486);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v459 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v459.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v499 = v83.wrapping_add(52u64);
						v500 = (((v499 as u64)) as *const u32).read_unaligned();
						v501 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v500);
						v503 = (((v501.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v505 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v509 = v503.wrapping_add(128u32.wrapping_mul(v505.wrapping_mul(8u32).wrapping_add(7u32)));
						if v119 {
							v512 = 0u32;
							'l103: loop {
								v514 = (((v83.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v515 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v514);
								v516 = 4u32.wrapping_mul(v512);
								v519 = v515.wrapping_add(((344u32.wrapping_add(v516) as u64)));
								v520 = (((v499 as u64)) as *const u32).read_unaligned();
								v521 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v520);
								v525 = (((v521.wrapping_add(((v509.wrapping_add(v516) as u64))) as u64)) as *const u32).read_unaligned();
								(((v519 as u64)) as *mut u32).write_unaligned(v525);
								if v119 {
									v539 = v512.wrapping_add(1u32);
									if v119 {
										if ((v539 < 32u32)) {
											v512 = v539;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v528 = v83.wrapping_add(48u64);
					v529 = (((v528 as u64)) as *const u32).read_unaligned();
					v530 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v118, v67, v529);
					v531 = (((v528 as u64)) as *const u32).read_unaligned();
					v532 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v118, v74, v531);
					v534 = (((v532.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20992), v118, v530, v534);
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

/// `cache_reindex`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i365dc424a64a2e1f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v6: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v137: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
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
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v137 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v137 != 4294967295u32)) {
								i4a81d3f760205972(cx, fp.wrapping_add(2048), v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					v147 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v151 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
					v152 = v126.wrapping_add(32u32);
					v154 = 4u32.wrapping_mul(v147).wrapping_add(7u32);
					v157 = v152.wrapping_add(((v154 & ((!7u32)))));
					v159 = v157.wrapping_add(8u32.wrapping_mul(v151));
					if ((v159 <= v126)) {
						return ;
					} else {
						if v77 {
							if ((v159 < v57)) {
								v126 = v159;
								continue 'l30;
							} else {
								return ;
							}
						} else {
							return ;
						}
					}
				}
			} else {
				return ;
			}
		}
	}
}

/// `extra_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i369cbca8a4cce34e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: u8;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v26 = (v25 == 32u32);
					if v26 {
						v37 = bsl_r(v16, sub_r(v18, splat(1u32 as u32)), v18);
						v39 = bsl_r(v16, ceq_r(v18, splat(0u32 as u32)), splat(if v26 { u32::MAX } else { 0 }));
						(v42, v43) = (v39, v37);
						break 'b7;
					} else {
						(v42, v43) = (splat(if v26 { u32::MAX } else { 0 }), v18);
						break 'b7;
					}
				}
				v44 = v42;
				v45 = and_r(v16, v44);
				v49 = (((base_on(&v45, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v51 = bsl_r(v45, splat(((v49 as u32)) as u32), v19);
				v52 = orr_r(v20, v45);
				v53 = bic_r(v16, v52);
				v54 = any(&v53);
				if v54 {
					v56 = v17.wrapping_add(1u32);
					if v54 {
						v59 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v56 < v59)) {
							(v16, v17, v18, v19, v20) = (v53, v56, v43, v51, v52);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v52, v43, v51);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v52, v43, v51);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v52, v43, v51);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, splat(v8 as u32));
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return bsl_r(v31, v29, v30);
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36b2acf813cc4766(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ic30b9811a8d571f9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_add64s`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36bfa80b5b85c54d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	v2 = k;
	v8 = a2;
	v9 = lo::<2, 4>(v8);
	v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
	v12 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)); let xs = words2(v9);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
	v14 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v17 = clt_r(add_r(v12, v9), v12);
	v18 = bic_r(v2, v17);
	v20 = add_r(v14, bsl_r(v18, splat(0u32 as u32), splat(1u32 as u32)));
	v22 = cne_r(v20, splat(0u32 as u32));
	v23 = and_r(v2, v22);
	v24 = any(&v23);
	if v24 {
		{ let mut b = bits(&v23); if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)).wrapping_add(4u64); let xs = words2(v20);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
		return ;
	} else {
		return ;
	}
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36ced2e3c6193764(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v34: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: u64;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v97: u32;
	v3 = k;
	v15 = and_r(a1, splat(7));
	v16 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
	v17 = a2.checked_div(8u32).unwrap_or(0);
	(v19, v20) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v21 = i580b9bd53f73b84b(cx, fp.wrapping_add(3584), v3, v19, v20);
			v23 = cge_r(v15, splat(v20 as u32));
			v24 = and_r(v3, v23);
			v26 = bsl_w(v24, add64(v19, v21), v19);
			v27 = any(&v3);
			if v27 {
				v34 = v20.wrapping_shl(1u32 as u32);
				if v27 {
					if ((v34 < 8u32)) {
						(v19, v20) = (v26, v34);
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
		'b11: {
			v30 = ceq_r(v15, splat(7u32 as u32));
			v31 = and_r(v3, v30);
			v32 = any(&v31);
			if v32 {
				v42 = mul_r(splat(2u32 as u32), v16);
				v45 = add64(splat64(a3 as u64), mul64(cat_w(v42, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v42, 4, v31, (lo::<2, 4>(v26)));
				v48 = add_r(v42, splat(1u32 as u32));
				v51 = add64(splat64(a3 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v48, 4, v31, (lo::<2, 4>(shr64(v26, (32u64 as u32) % 64))));
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v17)) {
				(v60, v61, v62) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v60);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v60 as u32), v16);
					v79 = bic_r(v3, v78);
					v81 = add64(v61, bsl_w(v79, splat64(0u64 as u64), splat64(v76 as u64)));
					v82 = v62.wrapping_add(v76);
					if v27 {
						v97 = v60.wrapping_add(1u32);
						if v27 {
							if ((v97 < v17)) {
								(v60, v61, v62) = (v97, v81, v82);
								continue 'l14;
							} else {
								(v84, v85) = (v81, v82);
								break 'b15;
							}
						} else {
							(v84, v85) = (v81, v82);
							break 'b15;
						}
					} else {
						(v84, v85) = (v81, v82);
						break 'b15;
					}
				}
			} else {
				(v84, v85) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v88 = sub64(add64(v84, v26), a0);
		v89 = fla((fp as u64).wrapping_add(3072), 4);
		{ let v: R<4> = v88; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v: R<4> = splat64(v85 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		return ;
	}
}

/// `k0_agg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36df84b41a09ec83(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: i64;
	let mut v102: i64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: i64;
	let mut v109: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: i64;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: i64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v222: R<4>;
	let mut v261: u64;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v258: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	'b3: {
		v1 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v35 = i7f1145250783aea6(cx, fp.wrapping_add(5632), v1, a0, a4, 34u32);
		v36 = i7f1145250783aea6(cx, fp.wrapping_add(5632), v1, a0, a4, 36u32);
		v37 = cne_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i68d8cc9878fc93b6(cx, fp.wrapping_add(6656), v39, a0, v36);
			v45 = bsl_r(v39, ceq_r(and_r(v42, splat(65535u32 as u32)), splat(35u32 as u32)), v37);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v37;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = bic_r(v1, v49);
		v51 = bsl_r(v50, v35, v36);
		v52 = bsl_r(v50, v36, v35);
		v54 = ceq_r(v52, splat(4294967295u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			(((a5 as u64)) as *mut u32).write_unaligned((words2(a4)[last(&v55)] as u32));
			(v61, v62) = (v55, 12u32);
			break 'b6;
		} else {
			(v61, v62) = (v11, v13);
			break 'b6;
		}
	}
	'b11: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b12: {
				v66 = i7f1145250783aea6(cx, fp.wrapping_add(5632), v63, a0, v51, 41u32);
				v67 = cne_r(v66, splat(4294967295u32 as u32));
				v68 = v67;
				v69 = bic_r(v63, v68);
				v70 = any(&v69);
				if v70 {
					v75 = i7f1145250783aea6(cx, fp.wrapping_add(5632), v69, a0, v51, 42u32);
					v77 = bsl_r(v69, cne_r(v75, splat(4294967295u32 as u32)), v67);
					v80 = v77;
					break 'b12;
				} else {
					v80 = v67;
					break 'b12;
				}
			}
			'b15: {
				v81 = v80;
				v82 = and_r(v63, v81);
				v83 = any(&v82);
				if v83 {
					(((a5 as u64)) as *mut u32).write_unaligned((words2(v51)[last(&v82)] as u32));
					v86 = bsl_r(v82, splat(21u32 as u32), splat(v62 as u32));
					v87 = orr_r(v61, v82);
					(v90, v91) = (v87, v86);
					break 'b15;
				} else {
					(v90, v91) = (v61, splat(v62 as u32));
					break 'b15;
				}
			}
			v92 = bic_r(v63, v90);
			v93 = any(&v92);
			if v93 {
				'b20: {
					v95 = i7f1145250783aea6(cx, fp.wrapping_add(5632), v92, a0, v51, 35u32);
					v96 = a0.wrapping_add(184u64);
					v97 = (((v96 as u64)) as *const i64).read_unaligned();
					v98 = cat_w(a2, R([vdupq_n_u32(0); 2]));
					v99 = sx64(a3);
					v100 = ((-1i64 as i32) as i64);
					v102 = (((a0.wrapping_add(256u64) as u64)) as *const i64).read_unaligned();
					v104 = ceq_r(v95, splat(4294967295u32 as u32));
					v105 = and_r(v92, v104);
					v106 = bic_r(v92, v104);
					v108 = (((base_on(&v105, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
					v109 = any(&v106);
					if v109 {
						v112 = ic1a7e98e2bbd7970(cx, fp.wrapping_add(5632), v106, a0, v95);
						v113 = bsl_w(v106, v112, splat64(v108 as u64));
						v116 = v113;
						break 'b20;
					} else {
						v116 = splat64(v108 as u64);
						break 'b20;
					}
				}
				'b23: {
					i7d347b99e863f5fa(cx, fp.wrapping_add(5632), v92, a1, 1u32, splat64(v97 as u64), v98, v99, splat64(v100 as u64), splat64(v102 as u64), v116);
					v118 = i7f1145250783aea6(cx, fp.wrapping_add(5632), v92, a0, v51, 11u32);
					v120 = cne_r(v118, splat(4294967295u32 as u32));
					v121 = and_r(v92, v120);
					v122 = any(&v121);
					if v122 {
						v124 = (((v96 as u64)) as *const i64).read_unaligned();
						i7d347b99e863f5fa(cx, fp.wrapping_add(5632), v121, a1, 2u32, splat64(v124 as u64), v98, v99, splat64(v100 as u64), splat64((0i64 as i64) as u64), cat_w(v118, R([vdupq_n_u32(0); 2])));
						v127 = ie7ecc0e41d89cae6(cx, fp.wrapping_add(5632), v121, a0, a1, v118, a5);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v121, v129);
						v131 = bsl_r(v130, v127, v91);
						v132 = orr_r(v90, v130);
						(v135, v136) = (v132, v131);
						break 'b23;
					} else {
						(v135, v136) = (v90, v91);
						break 'b23;
					}
				}
				v137 = bic_r(v92, v135);
				v138 = any(&v137);
				if v138 {
					v140 = (((v96 as u64)) as *const i64).read_unaligned();
					i7d347b99e863f5fa(cx, fp.wrapping_add(5632), v137, a1, 2u32, splat64(v140 as u64), v98, v99, splat64(v100 as u64), splat64(v100 as u64), cat_w(v52, R([vdupq_n_u32(0); 2])));
					v143 = ie7ecc0e41d89cae6(cx, fp.wrapping_add(5632), v137, a0, a1, v52, a5);
					v145 = cne_r(v143, splat(4294967295u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bsl_r(v146, v143, v136);
					v148 = orr_r(v135, v146);
					v149 = bic_r(v137, v148);
					v150 = any(&v149);
					if v150 {
						'b30: {
							v153 = i7f1145250783aea6(cx, fp.wrapping_add(5632), v149, a0, v51, 27u32);
							v155 = ceq_r(v153, splat(4294967295u32 as u32));
							v156 = and_r(v149, v155);
							v157 = any(&v156);
							if v157 {
								(((a5 as u64)) as *mut u32).write_unaligned((words2(v51)[last(&v156)] as u32));
								v161 = bsl_r(v156, splat(22u32 as u32), v147);
								v162 = orr_r(v148, v156);
								(v165, v166) = (v162, v161);
								break 'b30;
							} else {
								(v165, v166) = (v148, v147);
								break 'b30;
							}
						}
						v167 = bic_r(v149, v165);
						v168 = any(&v167);
						if v168 {
							'b35: {
								v170 = i68d8cc9878fc93b6(cx, fp.wrapping_add(6656), v167, a0, v153);
								v173 = cne_r(and_r(v170, splat(65535u32 as u32)), splat(23u32 as u32));
								v174 = and_r(v167, v173);
								v175 = any(&v174);
								if v175 {
									(((a5 as u64)) as *mut u32).write_unaligned((words2(v153)[last(&v174)] as u32));
									v179 = bsl_r(v174, splat(8u32 as u32), v166);
									v180 = orr_r(v165, v174);
									(v183, v184) = (v180, v179);
									break 'b35;
								} else {
									(v183, v184) = (v165, v166);
									break 'b35;
								}
							}
							v185 = bic_r(v167, v183);
							v186 = any(&v185);
							if v186 {
								v188 = a0.wrapping_add(8u64);
								v189 = (((v188 as u64)) as *const u64).read_unaligned();
								v190 = a0.wrapping_add(40u64);
								v191 = (((v188 as u64)) as *const u64).read_unaligned();
								v192 = ie6c334f13be08b43(cx, fp.wrapping_add(6656), v185, v189, v190, v191, v153);
								(v195, v196, v197, v198, v199) = (v185, v192, v183, splat((0i64 as i32) as u32), v184);
								'l38: loop {
									'b43: {
										v200 = any(&v195);
										if v200 {
											v208 = cne_r(v196, splat(4294967295u32 as u32));
											v209 = and_r(v195, v208);
											v210 = any(&v209);
											if v210 {
												'b48: {
													v213 = ifb0aaeb44a9cfd7d(cx, fp.wrapping_add(5632), v209, a0, v196);
													v215 = ceq_r(v213, R([vdupq_n_u32(0); 2]));
													v216 = and_r(v209, v215);
													v217 = bic_r(v209, v216);
													v218 = bic_r(v217, v197);
													v219 = any(&v218);
													if v219 {
														v222 = fla((fp as u64).wrapping_add(4352), 4);
														v261 = (fp as u64).wrapping_add(4352);
														v223 = i2a2e6f1f7192f85d(cx, fp.wrapping_add(5632), v218, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v198, v196, v261, splat64(a5 as u64));
														v225 = cne_r(v223, splat(4294967295u32 as u32));
														v226 = and_r(v218, v225);
														v227 = bsl_r(v226, v223, v199);
														v228 = orr_r(v197, v226);
														v229 = bic_r(v218, v228);
														v230 = any(&v229);
														if v230 {
															'b53: {
																v239 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v241 = cne_r(v239, splat(4294967295u32 as u32));
																v242 = and_r(v229, v241);
																v243 = any(&v242);
																if v243 {
																	(((a5 as u64)) as *mut u32).write_unaligned((words2(v196)[last(&v242)] as u32));
																	v247 = bsl_r(v242, splat(19u32 as u32), v227);
																	v248 = orr_r(v228, v242);
																	(v251, v252) = (v248, v247);
																	break 'b53;
																} else {
																	(v251, v252) = (v228, v227);
																	break 'b53;
																}
															}
															v253 = bic_r(v229, v216);
															v254 = bic_r(v253, v251);
															v256 = bsl_r(v254, add_r(v198, splat((1i64 as i32) as u32)), v198);
															(v233, v234, v235) = (v251, v256, v252);
															break 'b48;
														} else {
															(v233, v234, v235) = (v228, v198, v227);
															break 'b48;
														}
													} else {
														(v233, v234, v235) = (v197, v198, v199);
														break 'b48;
													}
												}
												v236 = bic_r(v209, v233);
												v237 = any(&v236);
												if v237 {
													v258 = ic7d4d71f547c2a8c(cx, fp.wrapping_add(5632), v236, a0, v153, v196);
													(v195, v196, v197, v198, v199) = (v236, v258, v233, v234, v235);
													continue 'l38;
												} else {
													(v202, v203) = (v233, v235);
													break 'b43;
												}
											} else {
												(v202, v203) = (v197, v199);
												break 'b43;
											}
										} else {
											(v202, v203) = (v197, v199);
											break 'b43;
										}
									}
									v204 = bic_r(v185, v202);
									v205 = bsl_r(v204, splat(4294967295u32 as u32), v203);
									v73 = v205;
									break 'b11;
								}
							} else {
								v73 = v184;
								break 'b11;
							}
						} else {
							v73 = v166;
							break 'b11;
						}
					} else {
						v73 = v147;
						break 'b11;
					}
				} else {
					v73 = v136;
					break 'b11;
				}
			} else {
				v73 = v91;
				break 'b11;
			}
		} else {
			v73 = splat(v62 as u32);
			break 'b11;
		}
	}
	return v73;
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i371bbe3883a5cd47(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v63: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14336);
		id077d899083c9b9c(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v2, a0, v21);
		v23 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(39936), v2, v22, v18);
		v25 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			v38 = (fp as u64).wrapping_add(39936);
			core::ptr::copy((v11 as u64) as *const u8, (v38 as u64) as *mut u8, 216);
			v40 = (fp as u64).wrapping_add(40120);
			v41 = (((v40 as u64)) as *const u64).read_unaligned();
			v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v43.wrapping_add(8u32);
			v45 = (fp as u64).wrapping_add(25600);
			ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v2, v11);
			v47 = (fp as u64).wrapping_add(55808);
			core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 216);
			v49 = (((v45 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(32512);
			ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v2, v11);
			core::ptr::copy((v47 as u64) as *const u8, (v50 as u64) as *mut u8, 216);
			v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v55 = v49.wrapping_add(v54);
			core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v57 = (((v30 as u64)) as *const u64).read_unaligned();
			v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v60 = v55.wrapping_mul(v59);
			if ((v44 > v60)) {
				v63 = v44;
				break 'b3;
			} else {
				v63 = v60;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37255efc2a5914bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i0d1d4701ba34b21f(cx, fp.wrapping_add(9728), v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v19 = i019fa1dce00c7c77(cx, fp.wrapping_add(8192), v1, a1, a2, (lo::<2, 4>(v16)), a5);
			i3e3d9f18c496e0de(cx, fp.wrapping_add(8192), v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
						continue 'l3;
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

/// `seq_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3785bc6ab8671770(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: R<4>;
	let mut v9: i64;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	'b5: {
		v1 = k;
		v46 = fla((fp as u64).wrapping_add(0), 4);
		v47 = (fp as u64).wrapping_add(0);
		v48 = a1.wrapping_sub(v47);
		v49 = add64(v46, splat64(v48 as u64));
		v9 = 0i64;
		v10 = ieb846964264081e4(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v11 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v13 = ceq_r(v11, splat(0u32 as u32));
		v14 = and_r(v1, v13);
		v15 = bic_r(v1, v13);
		v16 = any(&v14);
		if v16 {
			'b6: {
				v18 = add64(v49, splat64(256u64 as u64));
				v19 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v20 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v21 = cge_r(v20, splat(3u32 as u32));
				v22 = v21;
				v23 = and_r(v14, v22);
				v24 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v27 = and_r(v21, ceq_r(v24, splat(0u32 as u32)));
				v28 = and_r(v14, v27);
				v29 = bic_r(v14, v27);
				v30 = any(&v28);
				if v30 {
					v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v39 = i65bb6a587df0bb53(cx, fp.wrapping_add(27648), v28, a0, add_r(v37, a2), splat(0u32 as u32));
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v44 = i822e523b4cf34547(cx, fp.wrapping_add(13824), v14, v19, v10, bsl_w(v29, splat64((0i64 as i64) as u64), v42));
			v33 = v44;
			break 'b5;
		} else {
			v33 = splat64(v9 as u64);
			break 'b5;
		}
	}
	return bsl_w(v15, v10, v33);
}

/// `intern_hash_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37a214dcde0e5e23(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ie8931a194834c6c2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37b2ad8b248f6dbb(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(83968), v6);
	v56 = (fp as u64).wrapping_add(100864);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(83968), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(83968), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = fla((fp as u64).wrapping_add(19968), 216);
					v106 = fla((fp as u64).wrapping_add(26880), 216);
					iafb74137ba2c8dac(cx, fp.wrapping_add(83968), v102, v53, v67, v70, false);
					v108 = fla((fp as u64).wrapping_add(103936), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(103936), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = if4efe24dd03617c6(cx, fp.wrapping_add(83968), v102, v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					i6607c243d359cf84(cx, fp.wrapping_add(83968), v102, v116, v112);
					v119 = fla((fp as u64).wrapping_add(87040), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87040), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = if4efe24dd03617c6(cx, fp.wrapping_add(83968), v102, v53, v124);
					v126 = fla((fp as u64).wrapping_add(38144), 104);
					v128 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = if4efe24dd03617c6(cx, fp.wrapping_add(83968), v102, v53, v128);
					v130 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v102);
					v135 = fla((fp as u64).wrapping_add(41472), 104);
					ia5f6d3bbe92e429b(cx, fp.wrapping_add(83968), v102, splat64(v129 as u64), v105, v134);
					v137 = fla((fp as u64).wrapping_add(110080), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110080), &v102, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v102, 104);
					v141 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v144 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(19968), &v102, 216);
					v146 = fla((fp as u64).wrapping_add(84152), 216);
					v147 = ld_u64(((fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
					v149 = lda_u32_o(add64(v147, splat64(0u64 as u64)), v102);
					v152 = clt_r(v93, add_r(v149, splat(8u32 as u32)));
					v153 = and_r(v102, v152);
					v154 = any(&v153);
					if v154 {
						v157 = fla((fp as u64).wrapping_add(44800), 288);
						i4cef8757434e0b0b(cx, fp.wrapping_add(83968), v153, v105, splat64(v125 as u64));
						v159 = fla((fp as u64).wrapping_add(109056), 288);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(109056), &v153, 288);
						i9692240436979d54(cx, fp.wrapping_add(83968), v153, splat64(v125 as u64), v126, v157, v93);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = fla((fp as u64).wrapping_add(54016), 216);
				i3f9da4aec561e000(cx, fp.wrapping_add(83968), v102, v105);
				v166 = fla((fp as u64).wrapping_add(99840), 216);
				cpyb((fp as u64).wrapping_add(54016), (fp as u64).wrapping_add(99840), &v102, 216);
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v169 = fla((fp as u64).wrapping_add(60928), 216);
				i3f9da4aec561e000(cx, fp.wrapping_add(83968), v102, v105);
				cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(99840), &v102, 216);
				v173 = ld_u32(((fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
				v176 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v178 = lda_u32_o(add64(v176, splat64(4u64 as u64)), v102);
				v181 = clt_r(v93, mul_r(v174, v178));
				v182 = and_r(v102, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((fp as u64).wrapping_add(67840), 480);
					id7ed77ec95014321(cx, fp.wrapping_add(83968), v182, v105, splat64(v125 as u64));
					v187 = fla((fp as u64).wrapping_add(121344), 480);
					cpyb((fp as u64).wrapping_add(67840), (fp as u64).wrapping_add(121344), &v182, 480);
					v190 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v182);
					v192 = cne_r(v190, splat(0u32 as u32));
					v193 = bic_r(v182, v192);
					i31e2fbc39cd082a6(cx, fp.wrapping_add(83968), v182, splat64(v125 as u64), v126, v185, bsl_r(v193, v141, v143), v93);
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

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37e0a059c22caece(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ief28a773bfc85848(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_tab`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37f034e2b89f9f23(cx: &Cx, fp: *mut u8, k: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a3: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a4: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	v0 = k;
	v25 = (fp as u64).wrapping_add(5632);
	v26 = v25.wrapping_add(8u64);
	v27 = (fp as u64).wrapping_add(11264);
	i11ccaecd6c0f1022(cx, fp.wrapping_add(22528), v0);
	v29 = (fp as u64).wrapping_add(33280);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 168);
	v32 = (fp as u64).wrapping_add(16896);
	v33 = v32.wrapping_add(8u64);
	core::ptr::copy((v26 as u64) as *const u8, (v33 as u64) as *mut u8, 168);
	(((v32.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i38051985b651715e(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i2c7c425ed612f2a6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_value`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3845760277c49caa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	'b5: {
		v1 = k;
		v17 = and_r(a5, splat(255u32 as u32));
		v19 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v21 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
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
					v47 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v40, a4), v38))), R([vdupq_n_u32(0); 2]))), v30);
					v52 = lda_u64_o(add64(v37, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v47)), R([vdupq_n_u32(0); 2]))), v30);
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
						v80 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v73, a4), v71))), R([vdupq_n_u32(0); 2]))), v67);
						v81 = bsl_r(v67, v80, splat(0u32 as u32));
						v84 = v81;
						break 'b11;
					} else {
						v84 = splat(0u32 as u32);
						break 'b11;
					}
				}
				v85 = ied2bd6fe8c49e774(cx, fp.wrapping_add(3072), v60, a0, a1, a2, v19, v84, v21);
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

/// `ch_arg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3866d173a2f7ff37(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<2>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(8192), 384);
			v22 = fla((fp as u64).wrapping_add(40704), 384);
			v23 = (fp as u64).wrapping_add(52992);
			i95cfc2da765b5ff9(cx, fp.wrapping_add(77824), v1, a0, v17);
			v25 = (fp as u64).wrapping_add(96256);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(40704), iota(0), 384), [(v23 as u64); 8], &v1, 384);
			v28 = fla((fp as u64).wrapping_add(41008), 384);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 384)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(40984), 384);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 384)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(40968), 384);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 384)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(40976), 384);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(40976)).wrapping_add(j as u64 * 384)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(65536), 384);
			cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(40704), &v1, 384);
			v38 = fla((fp as u64).wrapping_add(20480), 384);
			cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(65536), &v1, 384);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v1, 384);
			v41 = iefd9649b1efbedb3(cx, fp.wrapping_add(33792), v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v65, a0, splat(v17 as u32), v46, splat(3u32 as u32));
									v71 = bsl_r(v65, eq64(v69, a4), v63);
									v74 = v71;
									break 'b12;
								} else {
									v74 = v63;
									break 'b12;
								}
							}
							'b15: {
								v75 = v74;
								v76 = and_r(v58, v75);
								v77 = any(&v76);
								if v77 {
									v79 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v76, a0, splat(v17 as u32), v46, splat(4u32 as u32));
									v81 = bsl_r(v76, eq64(v79, a5), v74);
									v84 = v81;
									break 'b15;
								} else {
									v84 = v74;
									break 'b15;
								}
							}
							'b18: {
								v85 = v84;
								v86 = and_r(v58, v85);
								v87 = any(&v86);
								if v87 {
									v89 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v86, a0, splat(v17 as u32), v46, splat(5u32 as u32));
									v91 = bsl_r(v86, (lo::<2, 4>(v89)), v47);
									v92 = orr_r(v48, v86);
									(v95, v96) = (v92, v91);
									break 'b18;
								} else {
									(v95, v96) = (v48, v47);
									break 'b18;
								}
							}
							v97 = bic_r(v58, v95);
							v98 = any(&v97);
							if v98 {
								v100 = iefd9649b1efbedb3(cx, fp.wrapping_add(33792), v97, v21);
								(v45, v46, v47, v48) = (v97, v100, v96, v95);
								continue 'l4;
							} else {
								(v51, v52) = (v95, v96);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i388c348e9a4ac897(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ia99726c2af61ff8f(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id71cd20bf1d8656c(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_crows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i389c325135d3dbec(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

