//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_filter_count`'s chunk of every lane.
pub(super) unsafe fn i2ee65f8f73fd54b4(cx: Cx) {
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
	iea1f15e2a34864b0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_passes_again`'s chunk of every lane.
pub(super) unsafe fn i2eeb4fd1f045d2a0(cx: Cx) {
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
	i903a746123b57ac8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_header`'s chunk of every lane.
pub(super) unsafe fn i2f0a39d433adab80(cx: Cx) {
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
	i9bc0b74095d34c83(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `xctx`, called.
pub(super) unsafe fn i2f3bb6a2fb09c64d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18688), 280);
	v16 = lda_u64(a0, v2);
	{ let i = words2(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18696), 280);
	{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18704), 280);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18704)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18708), 280);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18708)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18712), 280);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18712)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18716), 280);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18716)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18720), 280);
	v38 = lda_u32(a1, v2);
	{ let i = words2(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18720)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18724), 280);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 2]))), v2);
	{ let i = words2(iota(0)); stj_u32(v2, (lo::<2, 4>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18724)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18688).wrapping_add(40u64), iota(0), 280), l64(add64(a1, splat64(232u64 as u64))), &v2, 240);
	v58 = fla((cx.fp as u64).wrapping_add(27648), 280);
	cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(18688), &v2, 280);
	return ;
}

/// `state_owner`, called.
pub(super) unsafe fn i2f3d2bc6c36b997e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v24: R<2>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: u64;
	let mut v34: u32;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v38: u32;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v39: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v9, v10, v11) = (a1, v4, v6);
			'l3: loop {
				'b9: {
					v12 = (cx.fp as u64).wrapping_add(6400);
					v13 = (cx.fp as u64).wrapping_add(8960);
					i1ab6337c4d831cea(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, v9);
					v15 = (cx.fp as u64).wrapping_add(20992);
					core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 80);
					core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 80);
					v18 = (cx.fp as u64).wrapping_add(6444);
					v19 = (((v18 as u64)) as *const u32).read_unaligned();
					if ((a2 >= v19)) {
						'b10: {
							v29 = (cx.fp as u64).wrapping_add(6448);
							v30 = (((v29 as u64)) as *const u32).read_unaligned();
							if ((a2 < v30)) {
								v38 = v9;
								break 'b10;
							} else {
								v38 = 4294967295u32;
								break 'b10;
							}
						}
						v39 = orr_r(v10, v0);
						(v41, v42, v43) = (v39, v9, v38);
						break 'b9;
					} else {
						v33 = (cx.fp as u64).wrapping_add(6452);
						v34 = (((v33 as u64)) as *const u32).read_unaligned();
						(v41, v42, v43) = (v10, v34, v11);
						break 'b9;
					}
				}
				v44 = bic_r(v0, v41);
				v45 = any(&v44);
				if v45 {
					if ((v42 != 4294967295u32)) {
						(v9, v10, v11) = (v42, v41, v43);
						continue 'l3;
					} else {
						(v22, v23) = (v41, v43);
						break 'b4;
					}
				} else {
					(v22, v23) = (v41, v43);
					break 'b4;
				}
			}
		} else {
			(v22, v23) = (v4, v6);
			break 'b4;
		}
	}
	v24 = bic_r(v0, v22);
	return (if any(&v24) { 4294967295u32 } else { v23 });
}

/// `wv_xwalk`, called.
pub(super) unsafe fn i2f61afbebabb8ed1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u32;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v363: R<4>;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v373: R<4>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v393: R<4>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v402: R<2>;
	let mut v403: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v411: bool;
	let mut v460: R<4>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v487: R<2>;
	let mut v488: R<4>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v175: R<4>;
	let mut v179: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v501: R<4>;
	let mut v502: u64;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v509: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v436: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v531: R<4>;
	let mut v535: R<4>;
	let mut v510: R<4>;
	let mut v512: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v213: R<4>;
	let mut v217: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v457: R<2>;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v560: u64;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v228: bool;
	let mut v568: R<4>;
	let mut v572: R<4>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v644: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v583: bool;
	let mut v647: R<4>;
	let mut v648: u64;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v645: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v656: R<4>;
	let mut v660: R<4>;
	let mut v672: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v269: R<4>;
	let mut v270: u64;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v277: R<2>;
	let mut v267: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v605: R<2>;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v282: R<4>;
	let mut v286: R<4>;
	let mut v279: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v693: R<4>;
	let mut v694: u64;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v701: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v336: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v708: R<4>;
	let mut v712: R<4>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: bool;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v718: R<2>;
	let mut v720: R<2>;
	let mut v723: R<2>;
	let mut v771: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v631: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: bool;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v728: R<2>;
	let mut v730: R<2>;
	let mut v733: R<2>;
	let mut v786: R<4>;
	let mut v787: u64;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: bool;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v795: R<4>;
	let mut v799: R<4>;
	let mut v807: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v821: bool;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v961: R<2>;
	let mut v962: u32;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v754: R<2>;
	let mut v833: R<4>;
	let mut v834: R<4>;
	let mut v835: u64;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: bool;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v966: bool;
	let mut v843: R<4>;
	let mut v847: R<4>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v851: R<2>;
	let mut v853: R<2>;
	let mut v854: u32;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v858: bool;
	let mut v987: R<4>;
	let mut v988: u64;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v992: bool;
	let mut v995: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: bool;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v1002: R<4>;
	let mut v1006: R<4>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v863: R<2>;
	let mut v864: R<4>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v1019: R<2>;
	let mut v883: R<4>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: bool;
	let mut v892: R<2>;
	let mut v1024: R<4>;
	let mut v1025: u64;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: bool;
	let mut v1032: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v897: R<4>;
	let mut v898: u64;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v905: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: bool;
	let mut v1036: R<4>;
	let mut v1040: R<4>;
	let mut v1033: R<2>;
	let mut v1046: R<2>;
	let mut v1048: R<2>;
	let mut v1051: R<2>;
	let mut v910: R<4>;
	let mut v914: R<4>;
	let mut v907: R<2>;
	let mut v920: R<2>;
	let mut v922: R<2>;
	let mut v925: R<2>;
	let mut v1043: R<2>;
	let mut v1044: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: bool;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v1056: R<2>;
	let mut v1058: R<2>;
	let mut v1061: R<2>;
	let mut v930: R<2>;
	let mut v932: R<2>;
	let mut v935: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1066: bool;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: bool;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1075: R<2>;
	let mut v1076: bool;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v949: R<2>;
	let mut v950: bool;
	let mut v1082: u32;
	let mut v956: u32;
	'b5: {
		v2 = k;
		v13 = 0u32;
		v31 = add64(a0, splat64(184u64 as u64));
		v32 = lda_u64(v31, v2);
		v33 = add64(a0, splat64(176u64 as u64));
		v34 = lda_u64(v33, v2);
		v38 = lda_u32(add64(v34, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v39 = i742e79d5191b0b74(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			'b8: {
				v46 = lda_u64(v33, v43);
				v48 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v50 = lda_u32(add64(v46, v48), v43);
				v54 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v55 = and_r(v43, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v61 = lda_u64(v33, v55);
						v63 = lda_u32(add64(v61, v48), v55);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = add64(a0, splat64(192u64 as u64));
						v67 = lda_u64(v66, v55);
						v68 = lda_u64(v66, v55);
						v69 = add64(a0, splat64(200u64 as u64));
						v70 = lda_u32(v69, v55);
						v72 = lda_u32(add64(v68, splat64(324u64 as u64)), v55);
						v79 = lda_u32(add64(v67, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v72, v70), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v55);
						v81 = i1b70d1b27cc4962d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, v39, v65, v79);
						v82 = lda_u64(v31, v55);
						v83 = add64(a0, splat64(208u64 as u64));
						v84 = i7567ecad03246806(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v82, v83, v39);
						v86 = ceq_r(v81, splat(4294967295u32 as u32));
						v87 = and_r(v55, v86);
						v88 = any(&v87);
						if v88 {
							'b14: {
								v98 = cne_r(v84, splat(4294967295u32 as u32));
								v99 = and_r(v87, v98);
								v100 = bic_r(v87, v98);
								v101 = any(&v99);
								if v101 {
									v109 = i0dadee179ffad860(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, a1, v84, a2, a3, a4, splat(0u32 as u32));
									v112 = v109;
									break 'b14;
								} else {
									v112 = splat(v13 as u32);
									break 'b14;
								}
							}
							v114 = bsl_r(v87, bsl_r(v100, splat(0u32 as u32), v112), splat(0u32 as u32));
							v115 = orr_r(v42, v87);
							(v104, v105) = (v115, v114);
							break 'b11;
						} else {
							(v104, v105) = (v42, splat(0u32 as u32));
							break 'b11;
						}
					}
					v106 = bic_r(v55, v104);
					v107 = any(&v106);
					if v107 {
						v117 = lda_u64(v33, v106);
						v119 = lda_u32(add64(v117, v48), v106);
						v122 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v123 = lda_u64(v31, v106);
						v130 = lda_u32(add64(v123, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v39), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v106);
						v131 = ceq_r(v130, splat(4294967295u32 as u32));
						v133 = and_r(v122, v131);
						v134 = and_r(v106, v133);
						v135 = bsl_r(v134, splat(0u32 as u32), v105);
						v136 = orr_r(v104, v134);
						v137 = bic_r(v106, v136);
						v138 = any(&v137);
						if v138 {
							'b31: {
								v141 = v122;
								v142 = and_r(v137, v141);
								v143 = bic_r(v137, v141);
								v144 = any(&v142);
								if v144 {
									v147 = v131;
									v148 = bic_r(v142, v147);
									v149 = any(&v148);
									if v149 {
										'b45: {
											v166 = fla((cx.fp as u64).wrapping_add(41216), 80);
											v167 = (l64(a0)[first(&v148) & 7] as u64);
											v169 = eq64(a0, splat64(v167 as u64));
											v170 = bic_r(v148, v169);
											v171 = any(&v170);
											if v171 {
												i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v148, a0, v130);
												v175 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v148, 80);
												break 'b45;
											} else {
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v148, v167, v130);
												v179 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v148, 80);
												break 'b45;
											}
										}
										v183 = ld_u32(((cx.fp as u64).wrapping_add(41216).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v184 = bsl_r(v148, v183, splat(0u32 as u32));
										v152 = v184;
										break 'b31;
									} else {
										v152 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v152 = splat(v13 as u32);
									break 'b31;
								}
							}
							'b46: {
								v153 = bsl_r(v143, splat(0u32 as u32), v152);
								v154 = lda_u64(v31, v137);
								v155 = i7567ecad03246806(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v154, v83, v39);
								v156 = lda_u64(v33, v137);
								v158 = lda_u32(add64(v156, v48), v137);
								v161 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v158.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v162 = v161;
								v163 = and_r(v137, v162);
								v164 = any(&v163);
								if v164 {
									v186 = lda_u64(v66, v163);
									v187 = lda_u64(v66, v163);
									v188 = lda_u32(v69, v163);
									v190 = lda_u32(add64(v187, splat64(324u64 as u64)), v163);
									v197 = lda_u32(add64(v186, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v190, v188), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v163);
									v200 = bsl_r(v163, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v197.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v161);
									v203 = v200;
									break 'b46;
								} else {
									v203 = v161;
									break 'b46;
								}
							}
							'b60: {
								v204 = fla((cx.fp as u64).wrapping_add(11520), 352);
								v205 = fla((cx.fp as u64).wrapping_add(22784), 352);
								v206 = (l64(a0)[first(&v137) & 7] as u64);
								v208 = eq64(a0, splat64(v206 as u64));
								v209 = bic_r(v137, v208);
								v210 = any(&v209);
								if v210 {
									i17627dfe395a274e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, a0, a1, v39, v81);
									v213 = fla((cx.fp as u64).wrapping_add(68096), 352);
									cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
									break 'b60;
								} else {
									ia55d0e34f9b5025a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v206, a1, v39, v81);
									v217 = fla((cx.fp as u64).wrapping_add(68096), 352);
									cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
									break 'b60;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v137, 352);
							v221 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v204);
							(v223, v224, v225, v226, v227) = (v137, v221, v136, splat(0u32 as u32), v135);
							'l66: loop {
								'b78: {
									v228 = any(&v223);
									if v228 {
										v237 = cne_r(v224, splat(4294967295u32 as u32));
										v238 = and_r(v223, v237);
										v239 = any(&v238);
										if v239 {
											'b94: {
												v242 = and_r(v238, v141);
												v243 = any(&v242);
												if v243 {
													'b105: {
														v246 = cge_r(v224, v153);
														v247 = v246;
														v248 = bic_r(v242, v247);
														v249 = any(&v248);
														if v249 {
															'b116: {
																v259 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v248, a0, v130, v224);
																v260 = cne_r(v259, splat(4294967295u32 as u32));
																v261 = v260;
																v262 = and_r(v248, v261);
																v263 = any(&v262);
																if v263 {
																	'b125: {
																		v269 = fla((cx.fp as u64).wrapping_add(41728), 80);
																		v270 = (l64(a0)[first(&v262) & 7] as u64);
																		v272 = eq64(a0, splat64(v270 as u64));
																		v273 = bic_r(v262, v272);
																		v274 = any(&v273);
																		if v274 {
																			i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, a0, v259);
																			v282 = fla((cx.fp as u64).wrapping_add(53760), 80);
																			cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v262, 80);
																			break 'b125;
																		} else {
																			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, v270, v259);
																			v286 = fla((cx.fp as u64).wrapping_add(53760), 80);
																			cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v262, 80);
																			break 'b125;
																		}
																	}
																	v289 = i25071f056442ebb2(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, a0, v130, v259, v269, v224);
																	v290 = bsl_r(v262, v289, v260);
																	v277 = v290;
																	break 'b116;
																} else {
																	v277 = v260;
																	break 'b116;
																}
															}
															v279 = bsl_r(v248, ceq_r(v277, R([vdupq_n_u32(0); 2])), v246);
															v266 = v279;
															break 'b105;
														} else {
															v266 = v246;
															break 'b105;
														}
													}
													v267 = bsl_r(v242, v266, v122);
													v252 = v267;
													break 'b94;
												} else {
													v252 = v122;
													break 'b94;
												}
											}
											'b119: {
												v253 = v252;
												v254 = and_r(v238, v253);
												v255 = bic_r(v238, v254);
												v256 = bic_r(v255, v225);
												v257 = any(&v256);
												if v257 {
													v292 = ia7f01ea23d325c97(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v256, a0, a1, v39, v81, v224);
													v294 = ceq_r(v292, R([vdupq_n_u32(0); 2]));
													v295 = and_r(v256, v294);
													v296 = orr_r(v254, v295);
													v297 = bic_r(v256, v296);
													v298 = bic_r(v297, v225);
													v299 = any(&v298);
													if v299 {
														'b137: {
															v308 = cne_r(v155, splat(4294967295u32 as u32));
															v309 = v308;
															v310 = and_r(v298, v309);
															v311 = any(&v310);
															if v311 {
																v314 = lda_u64(v31, v310);
																v315 = i58356c3aa53e338c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v310, a0, v314, v83, v39, v155, v81, v224, v203);
																v317 = bsl_r(v310, ceq_r(v315, R([vdupq_n_u32(0); 2])), v308);
																v320 = v317;
																break 'b137;
															} else {
																v320 = v308;
																break 'b137;
															}
														}
														v321 = v320;
														v322 = and_r(v298, v321);
														v323 = orr_r(v296, v322);
														v324 = bic_r(v298, v323);
														v325 = bic_r(v324, v225);
														v326 = any(&v325);
														if v326 {
															v328 = i0b2ad12ed5a382eb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v325, a0, a1, v224, splat((1i64 as i32) as u32), a3, a4, v226);
															v329 = bsl_r(v325, v328, v226);
															if a2 {
																v332 = bsl_r(v325, v328, v227);
																v333 = orr_r(v225, v325);
																(v302, v303, v304) = (v333, v329, v332);
																break 'b119;
															} else {
																(v302, v303, v304) = (v225, v329, v227);
																break 'b119;
															}
														} else {
															(v302, v303, v304) = (v225, v226, v227);
															break 'b119;
														}
													} else {
														(v302, v303, v304) = (v225, v226, v227);
														break 'b119;
													}
												} else {
													(v302, v303, v304) = (v225, v226, v227);
													break 'b119;
												}
											}
											v305 = bic_r(v238, v302);
											v306 = any(&v305);
											if v306 {
												v336 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v305, v204);
												(v223, v224, v225, v226, v227) = (v305, v336, v302, v303, v304);
												continue 'l66;
											} else {
												(v230, v231, v232) = (v302, v303, v304);
												break 'b78;
											}
										} else {
											(v230, v231, v232) = (v225, v226, v227);
											break 'b78;
										}
									} else {
										(v230, v231, v232) = (v225, v226, v227);
										break 'b78;
									}
								}
								v233 = bic_r(v137, v230);
								v234 = any(&v233);
								if v234 {
									'b108: {
										v340 = cne_r(v155, splat(4294967295u32 as u32));
										v341 = and_r(v233, v340);
										v342 = bic_r(v233, v340);
										v343 = any(&v341);
										if v343 {
											v346 = i0dadee179ffad860(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v341, a0, a1, v155, a2, a3, a4, v231);
											v349 = v346;
											break 'b108;
										} else {
											v349 = splat(v13 as u32);
											break 'b108;
										}
									}
									v351 = bsl_r(v233, bsl_r(v342, v231, v349), v232);
									v352 = orr_r(v230, v233);
									(v91, v92, v93) = (v352, v351, v231);
									break 'b8;
								} else {
									(v91, v92, v93) = (v230, v232, v231);
									break 'b8;
								}
							}
						} else {
							(v91, v92, v93) = (v136, v135, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v91, v92, v93) = (v104, v105, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v91, v92, v93) = (v42, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v94 = bic_r(v43, v91);
			v95 = any(&v94);
			if v95 {
				'b23: {
					v354 = lda_u64(v31, v94);
					v355 = add64(a0, splat64(208u64 as u64));
					v356 = if8fc57d5d928fb98(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, v354, v355, v39);
					v358 = cne_r(v356, splat(4294967295u32 as u32));
					v359 = and_r(v94, v358);
					v360 = any(&v359);
					if v360 {
						v363 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v355), &v359, 48);
						v365 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v366 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v368 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v356));
						v371 = lda_u32(add64(v366, cat_w(v368, R([vdupq_n_u32(0); 2]))), v359);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v355), &v359, 48);
						v373 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v377 = lda_u32(add64(v373, cat_w(add_r(v368, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v359);
						v379 = cge_r(v371, v377);
						v380 = and_r(v359, v379);
						v381 = bsl_r(v380, splat(0u32 as u32), v92);
						v382 = orr_r(v91, v380);
						v383 = bic_r(v359, v382);
						v384 = any(&v383);
						if v384 {
							v393 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v355), &v383, 48);
							v395 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v396 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v397 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v402 = lda_u32(add64(v395, mul64(cat_w(add_r(v397, v356), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v383);
							v403 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v383, a0, v402);
							(v406, v407, v408, v409, v410) = (v383, v371, v382, v93, v381);
							'l26: loop {
								'b42: {
									v411 = any(&v406);
									if v411 {
										v421 = clt_r(v407, v377);
										v422 = and_r(v406, v421);
										v423 = any(&v422);
										if v423 {
											'b56: {
												v426 = i6ad0edee4ce33d0d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v422, a0, a1, v403, v407);
												v428 = ceq_r(v426, R([vdupq_n_u32(0); 2]));
												v429 = and_r(v422, v428);
												v430 = bic_r(v422, v429);
												v431 = bic_r(v430, v408);
												v432 = any(&v431);
												if v432 {
													v436 = lda_u64(add64(v403, splat64(600u64 as u64)), v431);
													v442 = lda_u32(add64(v403, add64(v436, cat_w(mul_r(splat(4u32 as u32), v407), R([vdupq_n_u32(0); 2])))), v431);
													v443 = i0b2ad12ed5a382eb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v431, a0, a1, v407, v442, a3, a4, v409);
													v444 = bsl_r(v431, v443, v409);
													if a2 {
														v453 = bsl_r(v431, v443, v410);
														v454 = orr_r(v408, v431);
														(v447, v448, v449) = (v454, v444, v453);
														break 'b56;
													} else {
														(v447, v448, v449) = (v408, v444, v410);
														break 'b56;
													}
												} else {
													(v447, v448, v449) = (v408, v409, v410);
													break 'b56;
												}
											}
											v450 = bic_r(v422, v447);
											v451 = any(&v450);
											if v451 {
												v457 = add_r(v407, splat(1u32 as u32));
												(v406, v407, v408, v409, v410) = (v450, v457, v447, v448, v449);
												continue 'l26;
											} else {
												(v413, v414, v415) = (v447, v448, v449);
												break 'b42;
											}
										} else {
											(v413, v414, v415) = (v408, v409, v410);
											break 'b42;
										}
									} else {
										(v413, v414, v415) = (v408, v409, v410);
										break 'b42;
									}
								}
								v416 = bic_r(v383, v413);
								v417 = bsl_r(v416, v414, v415);
								v418 = orr_r(v413, v416);
								(v387, v388, v389) = (v418, v417, v414);
								break 'b23;
							}
						} else {
							(v387, v388, v389) = (v382, v381, v93);
							break 'b23;
						}
					} else {
						(v387, v388, v389) = (v91, v92, v93);
						break 'b23;
					}
				}
				v390 = bic_r(v94, v387);
				v391 = any(&v390);
				if v391 {
					v460 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v355), &v390, 48);
					v462 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v463 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v464 = cle_r(v463, splat(1u32 as u32));
					v465 = v464;
					v466 = bic_r(v390, v465);
					v467 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v468 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v472 = ceq_r(orr_r(v464, ceq_r(v468, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v473 = and_r(v390, v472);
					v474 = bsl_r(v473, splat(0u32 as u32), v388);
					v475 = orr_r(v387, v473);
					v476 = bic_r(v390, v475);
					v477 = any(&v476);
					if v477 {
						'b51: {
							v480 = lda_u64(v31, v476);
							v481 = mul_r(splat(8u32 as u32), v39);
							v487 = lda_u32(add64(v480, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v481, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v476);
							v488 = lda_u64(v31, v476);
							v494 = lda_u32(add64(v488, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v481, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v476);
							v495 = ceq_r(v487, splat(4294967295u32 as u32));
							v496 = v495;
							v497 = bic_r(v476, v496);
							v498 = any(&v497);
							if v498 {
								'b57: {
									v501 = fla((cx.fp as u64).wrapping_add(41216), 80);
									v502 = (l64(a0)[first(&v497) & 7] as u64);
									v504 = eq64(a0, splat64(v502 as u64));
									v505 = bic_r(v497, v504);
									v506 = any(&v505);
									if v506 {
										i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v497, a0, v487);
										v531 = fla((cx.fp as u64).wrapping_add(53248), 80);
										cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v497, 80);
										break 'b57;
									} else {
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v497, v502, v487);
										v535 = fla((cx.fp as u64).wrapping_add(53248), 80);
										cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v497, 80);
										break 'b57;
									}
								}
								v539 = ld_u32(((cx.fp as u64).wrapping_add(41216).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v540 = bsl_r(v497, v539, splat(0u32 as u32));
								v509 = v540;
								break 'b51;
							} else {
								v509 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b65: {
							v510 = lda_u64(v33, v476);
							v512 = lda_u32(add64(v510, v48), v476);
							v516 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v512.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v517 = bic_r(v476, v516);
							v519 = bsl_r(v517, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v520 = ibfc1e8c7826bffef(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, a0);
							v521 = v519;
							v522 = i5d84bf4936e10531(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, v355, v521, v520);
							v523 = sub_r(R([vdupq_n_u32(0); 2]), v521);
							v524 = i5d84bf4936e10531(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, v355, v523, v520);
							v526 = ceq_r(v494, splat(4294967295u32 as u32));
							v527 = and_r(v476, v526);
							v528 = any(&v527);
							if v528 {
								v544 = orr_r(v495, ceq_r(v524, R([vdupq_n_u32(0); 2])));
								v545 = and_r(v527, v544);
								v546 = bsl_r(v545, splat(0u32 as u32), v474);
								v547 = orr_r(v475, v545);
								v548 = bic_r(v527, v547);
								v549 = any(&v548);
								if v549 {
									'b73: {
										v558 = fla((cx.fp as u64).wrapping_add(11776), 352);
										v559 = fla((cx.fp as u64).wrapping_add(23040), 352);
										v560 = (l64(a0)[first(&v548) & 7] as u64);
										v562 = eq64(a0, splat64(v560 as u64));
										v563 = bic_r(v548, v562);
										v564 = any(&v563);
										if v564 {
											i25e0703306cc5d00(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, v487);
											v568 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v548, 352);
											break 'b73;
										} else {
											i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, v560, v487);
											v572 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v548, 352);
											break 'b73;
										}
									}
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v548, 352);
									v576 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, v558);
									(v578, v579, v580, v581, v582) = (v548, v576, v547, v389, v546);
									'l79: loop {
										'b99: {
											v583 = any(&v578);
											if v583 {
												v593 = cne_r(v579, splat(4294967295u32 as u32));
												v594 = and_r(v578, v593);
												v595 = any(&v594);
												if v595 {
													'b120: {
														v598 = ia7f01ea23d325c97(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v594, a0, a1, v39, v487, v579);
														v599 = ceq_r(v598, R([vdupq_n_u32(0); 2]));
														v600 = v599;
														v601 = bic_r(v594, v600);
														v602 = any(&v601);
														if v602 {
															v605 = ibe3eecbe2f21b2e3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v601, a0, a1, v39, v579, (-1i64 as i32));
															v607 = bsl_r(v601, ceq_r(v605, R([vdupq_n_u32(0); 2])), v599);
															v610 = v607;
															break 'b120;
														} else {
															v610 = v599;
															break 'b120;
														}
													}
													'b140: {
														v611 = v610;
														v612 = and_r(v594, v611);
														v613 = bic_r(v594, v612);
														v614 = bic_r(v613, v580);
														v615 = any(&v614);
														if v615 {
															v617 = i0b2ad12ed5a382eb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v614, a0, a1, v579, v523, a3, a4, v581);
															v618 = bsl_r(v614, v617, v581);
															if a2 {
																v627 = bsl_r(v614, v617, v582);
																v628 = orr_r(v580, v614);
																(v621, v622, v623) = (v628, v618, v627);
																break 'b140;
															} else {
																(v621, v622, v623) = (v580, v618, v582);
																break 'b140;
															}
														} else {
															(v621, v622, v623) = (v580, v581, v582);
															break 'b140;
														}
													}
													v624 = bic_r(v594, v621);
													v625 = any(&v624);
													if v625 {
														v631 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v624, v558);
														(v578, v579, v580, v581, v582) = (v624, v631, v621, v622, v623);
														continue 'l79;
													} else {
														(v585, v586, v587) = (v621, v622, v623);
														break 'b99;
													}
												} else {
													(v585, v586, v587) = (v580, v581, v582);
													break 'b99;
												}
											} else {
												(v585, v586, v587) = (v580, v581, v582);
												break 'b99;
											}
										}
										v588 = bic_r(v548, v585);
										v589 = bsl_r(v588, v586, v587);
										v590 = orr_r(v585, v588);
										(v552, v553, v554) = (v590, v586, v589);
										break 'b65;
									}
								} else {
									(v552, v553, v554) = (v547, v389, v546);
									break 'b65;
								}
							} else {
								(v552, v553, v554) = (v475, v389, v474);
								break 'b65;
							}
						}
						v555 = bic_r(v476, v552);
						v556 = any(&v555);
						if v556 {
							'b82: {
								v634 = v522;
								v635 = and_r(v555, v634);
								v636 = bic_r(v555, v634);
								v637 = any(&v635);
								if v637 {
									v640 = bic_r(v635, v526);
									v641 = any(&v640);
									if v641 {
										'b100: {
											v647 = fla((cx.fp as u64).wrapping_add(41216), 80);
											v648 = (l64(a0)[first(&v640) & 7] as u64);
											v650 = eq64(a0, splat64(v648 as u64));
											v651 = bic_r(v640, v650);
											v652 = any(&v651);
											if v652 {
												i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v640, a0, v494);
												v656 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v640, 80);
												break 'b100;
											} else {
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v640, v648, v494);
												v660 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v640, 80);
												break 'b100;
											}
										}
										v664 = ld_u32(((cx.fp as u64).wrapping_add(41216).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v665 = bsl_r(v640, v664, splat(0u32 as u32));
										v644 = v665;
										break 'b82;
									} else {
										v644 = splat(0u32 as u32);
										break 'b82;
									}
								} else {
									v644 = splat(v13 as u32);
									break 'b82;
								}
							}
							v645 = bsl_r(v636, v509, v644);
							(v667, v668, v669, v670, v671) = (v555, v509, v552, v553, v554);
							'l91: loop {
								'b113: {
									v672 = any(&v667);
									if v672 {
										v681 = clt_r(v668, v645);
										v682 = and_r(v667, v681);
										v683 = any(&v682);
										if v683 {
											'b134: {
												v686 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v682, a0, v494, v668);
												v687 = cne_r(v686, splat(4294967295u32 as u32));
												v688 = v687;
												v689 = and_r(v682, v688);
												v690 = any(&v689);
												if v690 {
													'b141: {
														v693 = fla((cx.fp as u64).wrapping_add(41728), 80);
														v694 = (l64(a0)[first(&v689) & 7] as u64);
														v696 = eq64(a0, splat64(v694 as u64));
														v697 = bic_r(v689, v696);
														v698 = any(&v697);
														if v698 {
															i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, a0, v686);
															v708 = fla((cx.fp as u64).wrapping_add(53760), 80);
															cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v689, 80);
															break 'b141;
														} else {
															ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, v694, v686);
															v712 = fla((cx.fp as u64).wrapping_add(53760), 80);
															cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v689, 80);
															break 'b141;
														}
													}
													v715 = i25071f056442ebb2(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, a0, v494, v686, v693, v668);
													v716 = bsl_r(v689, v715, v687);
													v701 = v716;
													break 'b134;
												} else {
													v701 = v687;
													break 'b134;
												}
											}
											'b149: {
												v702 = ceq_r(v701, R([vdupq_n_u32(0); 2]));
												v703 = v702;
												v704 = bic_r(v682, v703);
												v705 = any(&v704);
												if v705 {
													v718 = ia7f01ea23d325c97(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v704, a0, a1, v39, v494, v668);
													v720 = bsl_r(v704, ceq_r(v718, R([vdupq_n_u32(0); 2])), v702);
													v723 = v720;
													break 'b149;
												} else {
													v723 = v702;
													break 'b149;
												}
											}
											'b159: {
												v724 = v723;
												v725 = bic_r(v682, v724);
												v726 = any(&v725);
												if v726 {
													v728 = ibe3eecbe2f21b2e3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v725, a0, a1, v39, v668, (1i64 as i32));
													v730 = bsl_r(v725, ceq_r(v728, R([vdupq_n_u32(0); 2])), v723);
													v733 = v730;
													break 'b159;
												} else {
													v733 = v723;
													break 'b159;
												}
											}
											'b171: {
												v734 = v733;
												v735 = and_r(v682, v734);
												v736 = bic_r(v682, v735);
												v737 = bic_r(v736, v669);
												v738 = any(&v737);
												if v738 {
													v740 = i0b2ad12ed5a382eb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v737, a0, a1, v668, v521, a3, a4, v670);
													v741 = bsl_r(v737, v740, v670);
													if a2 {
														v750 = bsl_r(v737, v740, v671);
														v751 = orr_r(v669, v737);
														(v744, v745, v746) = (v751, v741, v750);
														break 'b171;
													} else {
														(v744, v745, v746) = (v669, v741, v671);
														break 'b171;
													}
												} else {
													(v744, v745, v746) = (v669, v670, v671);
													break 'b171;
												}
											}
											v747 = bic_r(v682, v744);
											v748 = any(&v747);
											if v748 {
												v754 = add_r(v668, splat(1u32 as u32));
												(v667, v668, v669, v670, v671) = (v747, v754, v744, v745, v746);
												continue 'l91;
											} else {
												(v674, v675, v676) = (v744, v745, v746);
												break 'b113;
											}
										} else {
											(v674, v675, v676) = (v669, v670, v671);
											break 'b113;
										}
									} else {
										(v674, v675, v676) = (v669, v670, v671);
										break 'b113;
									}
								}
								v677 = bic_r(v555, v674);
								v678 = any(&v677);
								if v678 {
									v759 = orr_r(v495, ceq_r(v524, R([vdupq_n_u32(0); 2])));
									v760 = and_r(v677, v759);
									v761 = bsl_r(v760, v675, v676);
									v762 = orr_r(v674, v760);
									v763 = bic_r(v677, v762);
									v764 = any(&v763);
									if v764 {
										(v769, v770) = (v763, v494);
										'l144: loop {
											'b158: {
												v771 = any(&v769);
												if v771 {
													v778 = cne_r(v770, splat(4294967295u32 as u32));
													v781 = and_r(v778, cne_r(v770, v487));
													v782 = and_r(v769, v781);
													v783 = any(&v782);
													if v783 {
														'b166: {
															v786 = fla((cx.fp as u64).wrapping_add(12032), 80);
															v787 = (l64(a0)[first(&v782) & 7] as u64);
															v789 = eq64(a0, splat64(v787 as u64));
															v790 = bic_r(v782, v789);
															v791 = any(&v790);
															if v791 {
																i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v782, a0, v770);
																v795 = fla((cx.fp as u64).wrapping_add(44032), 80);
																cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v782, 80);
																break 'b166;
															} else {
																ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v782, v787, v770);
																v799 = fla((cx.fp as u64).wrapping_add(44032), 80);
																cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v782, 80);
																break 'b166;
															}
														}
														v803 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v804 = bsl_r(v782, v803, v770);
														v805 = bic_r(v782, v762);
														(v769, v770) = (v805, v804);
														continue 'l144;
													} else {
														break 'b158;
													}
												} else {
													break 'b158;
												}
											}
											'b168: {
												v774 = ceq_r(v770, v487);
												v775 = and_r(v763, v774);
												v776 = any(&v775);
												if v776 {
													v807 = bsl_r(v775, v494, v770);
													(v816, v817, v818, v819, v820) = (v775, v807, v762, v675, v761);
													'l167: loop {
														'b180: {
															v821 = any(&v816);
															if v821 {
																v828 = cne_r(v817, v487);
																v829 = and_r(v816, v828);
																v830 = any(&v829);
																if v830 {
																	'b186: {
																		v833 = fla((cx.fp as u64).wrapping_add(12032), 80);
																		v834 = fla((cx.fp as u64).wrapping_add(14592), 80);
																		v835 = (l64(a0)[first(&v829) & 7] as u64);
																		v837 = eq64(a0, splat64(v835 as u64));
																		v838 = bic_r(v829, v837);
																		v839 = any(&v838);
																		if v839 {
																			i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, a0, v817);
																			v843 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v829, 80);
																			break 'b186;
																		} else {
																			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, v835, v817);
																			v847 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v829, 80);
																			break 'b186;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v829, 80);
																	v851 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, v833);
																	(v853, v854, v855, v856, v857) = (v829, 0u32, v818, v819, v820);
																	'l190: loop {
																		'b200: {
																			v858 = any(&v853);
																			if v858 {
																				v869 = clt_r(splat(v854 as u32), v851);
																				v870 = and_r(v853, v869);
																				v871 = any(&v870);
																				if v871 {
																					'b211: {
																						v874 = i8070744090de89ab(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v870, a0, v833, splat(v854 as u32));
																						v875 = ceq_r(v874, splat(4294967295u32 as u32));
																						v877 = orr_r(v875, cge_r(v874, v509));
																						v878 = v877;
																						v879 = bic_r(v870, v878);
																						v880 = any(&v879);
																						if v880 {
																							'b219: {
																								v883 = fla((cx.fp as u64).wrapping_add(12084), 80);
																								v884 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																								v885 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v879, a0, v884, v874);
																								v886 = cne_r(v885, splat(4294967295u32 as u32));
																								v887 = v886;
																								v888 = and_r(v879, v887);
																								v889 = any(&v888);
																								if v889 {
																									'b224: {
																										v897 = fla((cx.fp as u64).wrapping_add(41728), 80);
																										v898 = (l64(a0)[first(&v888) & 7] as u64);
																										v900 = eq64(a0, splat64(v898 as u64));
																										v901 = bic_r(v888, v900);
																										v902 = any(&v901);
																										if v902 {
																											i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, a0, v885);
																											v910 = fla((cx.fp as u64).wrapping_add(53760), 80);
																											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v888, 80);
																											break 'b224;
																										} else {
																											ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, v898, v885);
																											v914 = fla((cx.fp as u64).wrapping_add(53760), 80);
																											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v888, 80);
																											break 'b224;
																										}
																									}
																									v917 = i25071f056442ebb2(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, a0, v884, v885, v897, v874);
																									v918 = bsl_r(v888, v917, v886);
																									v905 = v918;
																									break 'b219;
																								} else {
																									v905 = v886;
																									break 'b219;
																								}
																							}
																							v907 = bsl_r(v879, ceq_r(v905, R([vdupq_n_u32(0); 2])), v877);
																							v892 = v907;
																							break 'b211;
																						} else {
																							v892 = v877;
																							break 'b211;
																						}
																					}
																					'b225: {
																						v893 = v892;
																						v894 = bic_r(v870, v893);
																						v895 = any(&v894);
																						if v895 {
																							v920 = ia7f01ea23d325c97(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v894, a0, a1, v39, v487, v874);
																							v922 = bsl_r(v894, ceq_r(v920, R([vdupq_n_u32(0); 2])), v892);
																							v925 = v922;
																							break 'b225;
																						} else {
																							v925 = v892;
																							break 'b225;
																						}
																					}
																					'b231: {
																						v926 = v925;
																						v927 = bic_r(v870, v926);
																						v928 = any(&v927);
																						if v928 {
																							v930 = ibe3eecbe2f21b2e3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v927, a0, a1, v39, v874, (-1i64 as i32));
																							v932 = bsl_r(v927, ceq_r(v930, R([vdupq_n_u32(0); 2])), v925);
																							v935 = v932;
																							break 'b231;
																						} else {
																							v935 = v925;
																							break 'b231;
																						}
																					}
																					'b241: {
																						v936 = v935;
																						v937 = and_r(v870, v936);
																						v938 = bic_r(v870, v937);
																						v939 = bic_r(v938, v855);
																						v940 = any(&v939);
																						if v940 {
																							v942 = i0b2ad12ed5a382eb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v939, a0, a1, v874, v523, a3, a4, v856);
																							v943 = bsl_r(v939, v942, v856);
																							if a2 {
																								v952 = bsl_r(v939, v942, v857);
																								v953 = orr_r(v855, v939);
																								(v946, v947, v948) = (v953, v943, v952);
																								break 'b241;
																							} else {
																								(v946, v947, v948) = (v855, v943, v857);
																								break 'b241;
																							}
																						} else {
																							(v946, v947, v948) = (v855, v856, v857);
																							break 'b241;
																						}
																					}
																					v949 = bic_r(v870, v946);
																					v950 = any(&v949);
																					if v950 {
																						v956 = v854.wrapping_add(1u32);
																						(v853, v854, v855, v856, v857) = (v949, v956, v946, v947, v948);
																						continue 'l190;
																					} else {
																						(v860, v861, v862) = (v946, v947, v948);
																						break 'b200;
																					}
																				} else {
																					(v860, v861, v862) = (v855, v856, v857);
																					break 'b200;
																				}
																			} else {
																				(v860, v861, v862) = (v855, v856, v857);
																				break 'b200;
																			}
																		}
																		v863 = bic_r(v829, v860);
																		v864 = fla((cx.fp as u64).wrapping_add(12084), 80);
																		v865 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																		v866 = bsl_r(v863, v865, v817);
																		(v816, v817, v818, v819, v820) = (v863, v866, v860, v861, v862);
																		continue 'l167;
																	}
																} else {
																	break 'b180;
																}
															} else {
																break 'b180;
															}
														}
														v823 = bic_r(v775, v818);
														v824 = bsl_r(v823, v819, v820);
														v825 = orr_r(v818, v823);
														(v810, v811, v812) = (v825, v819, v824);
														break 'b168;
													}
												} else {
													(v810, v811, v812) = (v762, v675, v761);
													break 'b168;
												}
											}
											v813 = bic_r(v763, v810);
											v814 = any(&v813);
											if v814 {
												(v961, v962, v963, v964, v965) = (v813, 0u32, v810, v811, v812);
												'l181: loop {
													'b189: {
														v966 = any(&v961);
														if v966 {
															v975 = clt_r(splat(v962 as u32), v509);
															v976 = and_r(v961, v975);
															v977 = any(&v976);
															if v977 {
																'b197: {
																	v980 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v976, a0, v487, splat(v962 as u32));
																	v981 = cne_r(v980, splat(4294967295u32 as u32));
																	v982 = v981;
																	v983 = and_r(v976, v982);
																	v984 = any(&v983);
																	if v984 {
																		'b201: {
																			v987 = fla((cx.fp as u64).wrapping_add(41728), 80);
																			v988 = (l64(a0)[first(&v983) & 7] as u64);
																			v990 = eq64(a0, splat64(v988 as u64));
																			v991 = bic_r(v983, v990);
																			v992 = any(&v991);
																			if v992 {
																				i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, a0, v980);
																				v1002 = fla((cx.fp as u64).wrapping_add(53760), 80);
																				cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v983, 80);
																				break 'b201;
																			} else {
																				ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, v988, v980);
																				v1006 = fla((cx.fp as u64).wrapping_add(53760), 80);
																				cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v983, 80);
																				break 'b201;
																			}
																		}
																		v1009 = i25071f056442ebb2(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, a0, v487, v980, v987, splat(v962 as u32));
																		v1010 = bsl_r(v983, v1009, v981);
																		v995 = v1010;
																		break 'b197;
																	} else {
																		v995 = v981;
																		break 'b197;
																	}
																}
																'b208: {
																	v996 = ceq_r(v995, R([vdupq_n_u32(0); 2]));
																	v997 = v996;
																	v998 = bic_r(v976, v997);
																	v999 = any(&v998);
																	if v999 {
																		'b214: {
																			v1012 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v998, a0, v494, splat(v962 as u32));
																			v1013 = cne_r(v1012, splat(4294967295u32 as u32));
																			v1014 = v1013;
																			v1015 = and_r(v998, v1014);
																			v1016 = any(&v1015);
																			if v1016 {
																				'b222: {
																					v1024 = fla((cx.fp as u64).wrapping_add(41728), 80);
																					v1025 = (l64(a0)[first(&v1015) & 7] as u64);
																					v1027 = eq64(a0, splat64(v1025 as u64));
																					v1028 = bic_r(v1015, v1027);
																					v1029 = any(&v1028);
																					if v1029 {
																						i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, a0, v1012);
																						v1036 = fla((cx.fp as u64).wrapping_add(53760), 80);
																						cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v1015, 80);
																						break 'b222;
																					} else {
																						ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, v1025, v1012);
																						v1040 = fla((cx.fp as u64).wrapping_add(53760), 80);
																						cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v1015, 80);
																						break 'b222;
																					}
																				}
																				v1043 = i25071f056442ebb2(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, a0, v494, v1012, v1024, splat(v962 as u32));
																				v1044 = bsl_r(v1015, v1043, v1013);
																				v1032 = v1044;
																				break 'b214;
																			} else {
																				v1032 = v1013;
																				break 'b214;
																			}
																		}
																		v1033 = bsl_r(v998, v1032, v996);
																		v1019 = v1033;
																		break 'b208;
																	} else {
																		v1019 = v996;
																		break 'b208;
																	}
																}
																'b223: {
																	v1020 = v1019;
																	v1021 = bic_r(v976, v1020);
																	v1022 = any(&v1021);
																	if v1022 {
																		v1046 = ia7f01ea23d325c97(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1021, a0, a1, v39, v487, splat(v962 as u32));
																		v1048 = bsl_r(v1021, ceq_r(v1046, R([vdupq_n_u32(0); 2])), v1019);
																		v1051 = v1048;
																		break 'b223;
																	} else {
																		v1051 = v1019;
																		break 'b223;
																	}
																}
																'b230: {
																	v1052 = v1051;
																	v1053 = bic_r(v976, v1052);
																	v1054 = any(&v1053);
																	if v1054 {
																		v1056 = ibe3eecbe2f21b2e3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1053, a0, a1, v39, splat(v962 as u32), (-1i64 as i32));
																		v1058 = bsl_r(v1053, ceq_r(v1056, R([vdupq_n_u32(0); 2])), v1051);
																		v1061 = v1058;
																		break 'b230;
																	} else {
																		v1061 = v1051;
																		break 'b230;
																	}
																}
																'b238: {
																	v1062 = v1061;
																	v1063 = and_r(v976, v1062);
																	v1064 = bic_r(v976, v1063);
																	v1065 = bic_r(v1064, v963);
																	v1066 = any(&v1065);
																	if v1066 {
																		v1068 = i0b2ad12ed5a382eb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1065, a0, a1, splat(v962 as u32), v523, a3, a4, v964);
																		v1069 = bsl_r(v1065, v1068, v964);
																		if a2 {
																			v1078 = bsl_r(v1065, v1068, v965);
																			v1079 = orr_r(v963, v1065);
																			(v1072, v1073, v1074) = (v1079, v1069, v1078);
																			break 'b238;
																		} else {
																			(v1072, v1073, v1074) = (v963, v1069, v965);
																			break 'b238;
																		}
																	} else {
																		(v1072, v1073, v1074) = (v963, v964, v965);
																		break 'b238;
																	}
																}
																v1075 = bic_r(v976, v1072);
																v1076 = any(&v1075);
																if v1076 {
																	v1082 = v962.wrapping_add(1u32);
																	(v961, v962, v963, v964, v965) = (v1075, v1082, v1072, v1073, v1074);
																	continue 'l181;
																} else {
																	(v968, v969, v970) = (v1072, v1073, v1074);
																	break 'b189;
																}
															} else {
																(v968, v969, v970) = (v963, v964, v965);
																break 'b189;
															}
														} else {
															(v968, v969, v970) = (v963, v964, v965);
															break 'b189;
														}
													}
													v971 = bic_r(v813, v968);
													v972 = bsl_r(v971, v969, v970);
													v59 = v972;
													break 'b5;
												}
											} else {
												v59 = v812;
												break 'b5;
											}
										}
									} else {
										v59 = v761;
										break 'b5;
									}
								} else {
									v59 = v676;
									break 'b5;
								}
							}
						} else {
							v59 = v554;
							break 'b5;
						}
					} else {
						v59 = v474;
						break 'b5;
					}
				} else {
					v59 = v388;
					break 'b5;
				}
			} else {
				v59 = v92;
				break 'b5;
			}
		} else {
			v59 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v59;
}

/// `ix_less`, called.
pub(super) unsafe fn i2fd450be3a85a74c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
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
					v44 = i43a050d0d47108d0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, v41, sub_r(v20, v42));
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = i8827454afa855c4f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, v45, bsl_r(v34, { let w0 = words2(a1); let w1 = words2(v46); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v44);
					v49 = lda_u32(v18, v34);
					v51 = i8827454afa855c4f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, v45, bsl_r(v34, { let w0 = words2(a2); let w1 = words2(v49); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v44);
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
						v87 = lda_u32(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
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
										v126 = i8827454afa855c4f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v110, v123, bsl_r(v110, { let w0 = words2(a1); let w1 = words2(v124); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v127 = lda_u32(v18, v110);
										v129 = i8827454afa855c4f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v110, v123, bsl_r(v110, { let w0 = words2(a2); let w1 = words2(v127); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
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
					v150 = lda_u64(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v92);
					v151 = lo::<2, 4>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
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

/// `merge_encplan_inner`, called.
pub(super) unsafe fn i30215f8f90cfd828(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v108 = cne_r(v76, splat(0u32 as u32));
			v109 = and_r(v95, v108);
			v110 = orr_r(v94, v109);
			v111 = bic_r(v95, v110);
			v112 = any(&v111);
			if v112 {
				v115 = (cx.fp as u64).wrapping_add(19968);
				v116 = (cx.fp as u64).wrapping_add(26624);
				ideedcaf93ef28f91(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v62, v65, false);
				v118 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 208);
				core::ptr::copy((v116 as u64) as *const u8, (v115 as u64) as *mut u8, 208);
				v121 = (cx.fp as u64).wrapping_add(33280);
				v122 = v62.wrapping_add(4u64);
				v123 = (((v122 as u64)) as *const u32).read_unaligned();
				v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v123);
				v125 = (cx.fp as u64).wrapping_add(20172);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				v127 = (cx.fp as u64).wrapping_add(35328);
				id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v124, v126);
				v129 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v129 as u64) as *const u8, (v127 as u64) as *mut u8, 64);
				core::ptr::copy((v127 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
				v132 = (((v122 as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v132);
				v134 = (cx.fp as u64).wrapping_add(37632);
				v136 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v136);
				v138 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v121 as u64) as *const u8, (v138 as u64) as *mut u8, 64);
				v140 = (((v138 as u64)) as *const u64).read_unaligned();
				v142 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v143 = (cx.fp as u64).wrapping_add(40960);
				i1641cc200686057e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v137, v115, v142);
				v145 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 104);
				core::ptr::copy((v143 as u64) as *const u8, (v134 as u64) as *mut u8, 104);
				v148 = (cx.fp as u64).wrapping_add(44288);
				i2b8cb5542aa9563d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v115, v121, v133, v134);
				v150 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 352);
				iaba0be67f63795d2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v148, v133, v73);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_ranges_items_inner`, called.
pub(super) unsafe fn i30568ccfe873eaa9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = i007380e9ad5dc784(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_open_inner`, called.
pub(super) unsafe fn i3058ba479d67ad6e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v118: R<2>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v151: u32;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: R<4>;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: bool;
	let mut v187: bool;
	let mut v184: u32;
	let mut v185: bool;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v197: u32;
	let mut v198: bool;
	let mut v205: bool;
	let mut v202: u32;
	let mut v203: bool;
	let mut v208: R<4>;
	let mut v210: R<4>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(93184);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			'b16: {
				v121 = fla((cx.fp as u64).wrapping_add(20992), 208);
				v122 = fla((cx.fp as u64).wrapping_add(27648), 208);
				i3c31f9e0ff724fbb(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v52, v66, v69, true);
				v124 = fla((cx.fp as u64).wrapping_add(95744), 208);
				cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(95744), &v7, 208);
				cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
				v127 = fla((cx.fp as u64).wrapping_add(34304), 64);
				v128 = v66.wrapping_add(4u64);
				v129 = (((v128 as u64)) as *const u32).read_unaligned();
				v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v52, v129);
				v131 = fla((cx.fp as u64).wrapping_add(21196), 208);
				v132 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
				v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v130, v132);
				v135 = fla((cx.fp as u64).wrapping_add(79360), 64);
				cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(79360), &v7, 64);
				cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
				v138 = (((v128 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v52, v138);
				i5f9b34569557beaf(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v127, a30, a31, a27);
				v141 = cne_r(a30, splat(0u32 as u32));
				v142 = v141;
				v143 = bic_r(v7, v142);
				v144 = any(&v143);
				if v144 {
					v146 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v143, 64);
					v148 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v149 = (((cx.fp as u64).wrapping_add(76288).wrapping_add(first(&v143) as u64 * 64)) as *const u64).read_unaligned();
					v151 = (((v149.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = bsl_r(v143, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), v141);
					v156 = v153;
					break 'b16;
				} else {
					v156 = v141;
					break 'b16;
				}
			}
			v157 = v156;
			v158 = and_r(v7, v157);
			v159 = bic_r(v7, v158);
			v160 = any(&v159);
			if v160 {
				'b21: {
					v162 = fla((cx.fp as u64).wrapping_add(38656), 104);
					v164 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v52, v164);
					v166 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v159, 64);
					v168 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v168, splat64(4u64 as u64)), v159);
					v171 = fla((cx.fp as u64).wrapping_add(41984), 104);
					i7146784786cd6205(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, splat64(v165 as u64), v121, v170);
					v173 = fla((cx.fp as u64).wrapping_add(101888), 104);
					cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(101888), &v159, 104);
					cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v159, 104);
					i5f199cbb2f7af2dc(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v121, v127, v139, v162, 3u32, v77);
					v177 = v77.wrapping_add(360u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					v179 = (v178 != 0u32);
					if v179 {
						v187 = v179;
						break 'b21;
					} else {
						v184 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v185 = (v184 != 0u32);
						v187 = v185;
						break 'b21;
					}
				}
				'b24: {
					if ((!v187)) {
						v190 = fla((cx.fp as u64).wrapping_add(45312), 472);
						i46422d0955d41c87(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v121, splat64(v139 as u64));
						v192 = fla((cx.fp as u64).wrapping_add(113152), 472);
						cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(113152), &v159, 472);
						i5e571081a4aa0ab5(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v139, v190, v77);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v197 = (((v177 as u64)) as *const u32).read_unaligned();
					v198 = (v197 != 0u32);
					if v198 {
						v205 = v198;
						break 'b27;
					} else {
						v202 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v203 = (v202 != 0u32);
						v205 = v203;
						break 'b27;
					}
				}
				if ((!v205)) {
					v208 = fla((cx.fp as u64).wrapping_add(60416), 472);
					i46422d0955d41c87(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v121, splat64(v139 as u64));
					v210 = fla((cx.fp as u64).wrapping_add(113152), 472);
					cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(113152), &v159, 472);
					i1c6ccfca4f8346e5(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v121, v139, v208, v77);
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

/// `clif_rows_put`, called.
pub(super) unsafe fn i3068a3214a870a52(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v95: bool;
	let mut v102: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v100: R<2>;
	let mut v123: bool;
	let mut v128: R<2>;
	'b5: {
		v6 = k;
		v24 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = idd811de641ee87f7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 2]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 2]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<2, 4>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 2]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 2]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<2, 4>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 2]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							ibe6753e3b123b8c1(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 2]));
						v109 = bsl_r(v64, ceq_r((lo::<2, 4>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 2]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							ibe6753e3b123b8c1(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v39); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn i3104dbf484b00503(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<4>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i3b0abaf5e8ec49dd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, splat64(a0 as u64), splat(v55.wrapping_add(40u32) as u32), splat(v97 as u32), splat(a3 as u32));
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i7fcb8437cff69f39(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

