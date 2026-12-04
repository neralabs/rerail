//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife623c37addb15b1(cx: Cx) {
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
	iefdeeb8aa3baee28(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_label_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife6ac61744a9c5a2(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			ia867c0a3bcca229a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = if48e2bf030296a06(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `sk_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife6c623e706fd671(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	v4 = k;
	v14 = lo::<1, 2>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words1(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeb4eb58cff7cb18(cx: Cx) {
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
	i522e5f211585e0ff(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeeef3cd204cee70(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(200u64 as u64));
				v17 = lda_u64(v16, v2);
				v18 = eq64(v17, splat64((0i64 as i64) as u64));
				v19 = v18;
				v20 = bic_r(v2, v19);
				v21 = any(&v20);
				if v21 {
					v27 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v20, a0, a1);
					v30 = bsl_r(v20, cne_r(and_r(v27, splat(65535u32 as u32)), splat(18u32 as u32)), v18);
					v33 = v30;
					break 'b6;
				} else {
					v33 = v18;
					break 'b6;
				}
			}
			v34 = v33;
			v35 = and_r(v2, v34);
			v36 = bic_r(v2, v35);
			v37 = any(&v36);
			if v37 {
				'b11: {
					v39 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v36, a0, a1, 2u32);
					v40 = cne_r(v39, splat(4294967295u32 as u32));
					v41 = v40;
					v42 = and_r(v36, v41);
					v43 = any(&v42);
					if v43 {
						v46 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v42, a0, v39);
						v47 = lda_u64(v16, v42);
						v49 = bsl_r(v42, eq64(v46, v47), v40);
						v52 = v49;
						break 'b11;
					} else {
						v52 = v40;
						break 'b11;
					}
				}
				v53 = bsl_r(v36, v52, splat(if false { u32::MAX } else { 0 }));
				v25 = v53;
				break 'b5;
			} else {
				v25 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v23 = i07a523b2d9a32606(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff045e865c06f23c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `change_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff3d651fb8576be1(cx: Cx) {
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
	i8078cf3ac2742428(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff43fc8dbf21a81a(cx: Cx) {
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
	i2e4a1a9c90aaacc8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff4949d74d81c376(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v42: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v43: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	'b5: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v21 = cne_r(lda_u8(add64(a0, splat64(88u64 as u64)), v4), R([vdupq_n_u32(0); 1]));
			v22 = v21;
			v23 = and_r(v4, v22);
			v24 = bic_r(v4, v23);
			v25 = any(&v24);
			if v25 {
				(v33, v34, v35, v36, v37, v38, v39) = (v24, splat(1u32 as u32), splat(v9 as u32), splat64(v7 as u64), splat64(v7 as u64), splat64(0u64 as u64), splat64(v7 as u64));
				'l6: loop {
					'b11: {
						v40 = any(&v33);
						if v40 {
							v45 = add64(a0, splat64(160u64 as u64));
							v46 = lda_u32(v45, v33);
							v48 = clt_r(v46, splat(32u32 as u32));
							v49 = and_r(v33, v48);
							v50 = bic_r(v33, v48);
							v51 = lda_u32(v45, v49);
							v53 = bsl_r(v50, splat(32u32 as u32), bsl_r(v49, v51, v35));
							v55 = clt_r(v34, v53);
							v56 = and_r(v33, v55);
							v57 = any(&v56);
							if v57 {
								'b14: {
									v61 = lda_u32(add64(a0, splat64(84u64 as u64)), v56);
									v62 = cat_w(v61, R([vdupq_n_u32(0); 1]));
									v63 = cat_w(v34, R([vdupq_n_u32(0); 1]));
									v68 = bsl_w(v56, add64(shr64(add64(mul64(v62, v63), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), v36);
									v69 = add64(a0, splat64(240u64 as u64));
									v70 = lda_u64(v69, v56);
									v72 = ge64(v68, v70);
									v73 = and_r(v56, v72);
									v74 = bic_r(v56, v73);
									v75 = bic_r(v74, v23);
									v76 = any(&v75);
									if v76 {
										v79 = lda_u64(v69, v75);
										v82 = mul64(sub64(sub64(v79, v68), splat64(1u64 as u64)), splat64(64u64 as u64));
										v83 = lda_u32(v45, v75);
										v84 = cat_w(v83, R([vdupq_n_u32(0); 1]));
										v85 = bsl_w(v75, { let w0 = l64(v82); let w1 = l64(v84); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
										v86 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v63), splat(63)));
										v88 = lt64(v86, v85);
										v89 = and_r(v75, v88);
										v90 = bic_r(v75, v88);
										v92 = bsl_w(v90, v85, bsl_w(v89, v86, v37));
										v94 = lt64(v38, v92);
										v95 = and_r(v75, v94);
										v96 = bic_r(v75, v94);
										v98 = bsl_w(v96, v38, bsl_w(v95, v92, v39));
										v99 = bsl_w(v75, v98, v38);
										(v102, v103, v104) = (v92, v99, v98);
										break 'b14;
									} else {
										(v102, v103, v104) = (v37, v38, v39);
										break 'b14;
									}
								}
								v105 = bic_r(v56, v23);
								v106 = any(&v105);
								if v106 {
									v109 = bsl_r(v105, add_r(v34, splat(1u32 as u32)), v34);
									(v33, v34, v35, v36, v37, v38, v39) = (v105, v109, v53, v68, v102, v103, v104);
									continue 'l6;
								} else {
									v42 = v103;
									break 'b11;
								}
							} else {
								v42 = v38;
								break 'b11;
							}
						} else {
							v42 = v38;
							break 'b11;
						}
					}
					v43 = bsl_w(v24, v42, splat64(0u64 as u64));
					v29 = v43;
					break 'b5;
				}
			} else {
				v29 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v27 = i93a5858f25351d99(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14);
			v29 = splat64(v27 as u64);
			break 'b5;
		}
	}
	return v29;
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff679e1f709ab253(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v69: R<1>;
	'b5: {
		v1 = k;
		v6 = 0u32;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(0u32 as u32));
			v19 = and_r(v1, v18);
			v20 = bic_r(v1, v19);
			v21 = any(&v20);
			if v21 {
				(v29, v30, v31, v32, v33, v34) = (v20, splat(0u32 as u32), splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v19);
				'l6: loop {
					'b11: {
						v35 = any(&v29);
						if v35 {
							v43 = lda_u32(add64(a0, splat64(320u64 as u64)), v29);
							v44 = bsl_r(v29, v43, v31);
							v46 = clt_r(v30, v44);
							v47 = and_r(v29, v46);
							v48 = any(&v47);
							if v48 {
								v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v30), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v47);
								v58 = bsl_r(v47, v57, v32);
								v60 = ceq_r(v58, a1);
								v61 = and_r(v47, v60);
								v62 = bsl_r(v61, v30, v33);
								v63 = orr_r(v34, v61);
								v64 = bic_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v69 = bsl_r(v64, add_r(v30, splat(1u32 as u32)), v30);
									(v29, v30, v31, v32, v33, v34) = (v64, v69, v44, v58, v62, v63);
									continue 'l6;
								} else {
									(v37, v38) = (v63, v62);
									break 'b11;
								}
							} else {
								(v37, v38) = (v34, v33);
								break 'b11;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b11;
						}
					}
					v39 = bic_r(v20, v37);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v38);
					v25 = v40;
					break 'b5;
				}
			} else {
				v25 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v23 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `ch_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff6e54bf57e43ff6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v7 = 0u32;
		v9 = R([vdupq_n_u32(0); 1]);
		v20 = (((a0.wrapping_add(188u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		(((a3 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v28 = i4a9573740f0bb229(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v1, a0, v20, a1, a2);
		v30 = cne_r(v28, splat(4294967295u32 as u32));
		v31 = and_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v31, a0, v20, v28, 2u32);
			(((a3 as u64)) as *mut i64).write_unaligned((l64(v34)[last(&v31)] as i64));
			(v38, v39) = (v31, 1u32);
			break 'b3;
		} else {
			(v38, v39) = (v9, v7);
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v1, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = i4a9573740f0bb229(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v40, a0, v22, a1, a2);
				v44 = bsl_r(v40, v43, v28);
				v46 = cne_r(v44, splat(4294967295u32 as u32));
				v47 = and_r(v40, v46);
				v48 = any(&v47);
				if v48 {
					v53 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v47, a0, v22, v44, 2u32);
					(((a3 as u64)) as *mut i64).write_unaligned((l64(v53)[last(&v47)] as i64));
					v55 = bsl_r(v47, splat(4u32 as u32), splat(v39 as u32));
					v56 = orr_r(v38, v47);
					(v59, v60) = (v56, v55);
					break 'b9;
				} else {
					(v59, v60) = (v38, splat(v39 as u32));
					break 'b9;
				}
			}
			v61 = bic_r(v40, v59);
			v62 = any(&v61);
			if v62 {
				'b14: {
					v64 = i4a9573740f0bb229(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v61, a0, v24, a1, a2);
					v65 = bsl_r(v61, v64, v44);
					v67 = cne_r(v65, splat(4294967295u32 as u32));
					v68 = and_r(v61, v67);
					v69 = any(&v68);
					if v69 {
						v72 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v68, a0, v24, v65, 2u32);
						(((a3 as u64)) as *mut i64).write_unaligned((l64(v72)[last(&v68)] as i64));
						v74 = bsl_r(v68, splat(5u32 as u32), v60);
						v75 = orr_r(v59, v68);
						(v78, v79) = (v75, v74);
						break 'b14;
					} else {
						(v78, v79) = (v59, v60);
						break 'b14;
					}
				}
				v80 = bic_r(v61, v78);
				v81 = any(&v80);
				if v81 {
					v83 = i4a9573740f0bb229(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v80, a0, v26, a1, a2);
					v85 = cne_r(v83, splat(4294967295u32 as u32));
					v86 = and_r(v80, v85);
					v87 = bsl_r(v86, splat(6u32 as u32), v79);
					v88 = orr_r(v78, v86);
					v89 = bic_r(v80, v88);
					v90 = bsl_r(v89, splat(0u32 as u32), v87);
					v51 = v90;
					break 'b8;
				} else {
					v51 = v79;
					break 'b8;
				}
			} else {
				v51 = v60;
				break 'b8;
			}
		} else {
			v51 = splat(v39 as u32);
			break 'b8;
		}
	}
	return v51;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff7d81e9e793d626(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla(cx.fp as u64 + 8192, 368);
					v34 = lda_u32(v21, v26);
					v35 = fla(cx.fp as u64 + 19968, 368);
					v36 = (l64(a0)[first(&v26)] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words1(v34)[first(&v26)] as u32);
						ifcdee67b45af4554(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, a0, v43, 0u32, a1, 1u32, a2);
						v45 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v26, 368);
						break 'b8;
					} else {
						v48 = (words1(v34)[first(&v26)] as u32);
						i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v36, v48, 0u32, a1, 1u32, a2);
						v50 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v26, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v26, 368);
				v54 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v33);
				(v56, v57, v58, v59) = (v26, v54, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v60 = any(&v56);
						if v60 {
							v68 = cne_r(v57, splat(4294967295u32 as u32));
							v69 = and_r(v56, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v21, v69);
									v74 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v69, a0, v73, v57, splat(2u32 as u32));
									v75 = eq64(v74, a3);
									v76 = v75;
									v77 = and_r(v69, v76);
									v78 = any(&v77);
									if v78 {
										v81 = lda_u32(v21, v77);
										v82 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v77, a0, v81, v57, splat(3u32 as u32));
										v84 = bsl_r(v77, eq64(v82, a4), v75);
										v87 = v84;
										break 'b17;
									} else {
										v87 = v75;
										break 'b17;
									}
								}
								'b20: {
									v88 = v87;
									v89 = and_r(v69, v88);
									v90 = any(&v89);
									if v90 {
										v92 = lda_u32(v21, v89);
										v93 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v89, a0, v92, v57, splat(4u32 as u32));
										v96 = bsl_r(v89, eq64(v93, cat_w(a5, R([vdupq_n_u32(0); 1]))), v87);
										v99 = v96;
										break 'b20;
									} else {
										v99 = v87;
										break 'b20;
									}
								}
								'b23: {
									v100 = v99;
									v101 = and_r(v69, v100);
									v102 = any(&v101);
									if v102 {
										v104 = lda_u32(v21, v101);
										v105 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v101, a0, v104, v57, splat(5u32 as u32));
										v107 = bsl_r(v101, (lo::<1, 2>(v105)), v58);
										v108 = orr_r(v59, v101);
										(v111, v112) = (v108, v107);
										break 'b23;
									} else {
										(v111, v112) = (v59, v58);
										break 'b23;
									}
								}
								v113 = bic_r(v69, v111);
								v114 = any(&v113);
								if v114 {
									v116 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v113, v33);
									v117 = bsl_r(v113, v116, v57);
									(v56, v57, v58, v59) = (v113, v117, v112, v111);
									continue 'l9;
								} else {
									(v62, v63) = (v111, v112);
									break 'b14;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b14;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b14;
						}
					}
					v64 = bic_r(v26, v62);
					v65 = bsl_r(v64, splat(4294967295u32 as u32), v63);
					v31 = v65;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i5b654367c14e102d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `live_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffa49bb24b1130a9(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21) = (v0, splat(a1 as u32), splat(v5 as u32), v4);
			'l3: loop {
				'b9: {
					v22 = any(&v18);
					if v22 {
						v28 = cne_r(v19, splat(4294967295u32 as u32));
						v29 = and_r(v18, v28);
						v30 = any(&v29);
						if v30 {
							'b12: {
								v33 = fla(cx.fp as u64 + 7680, 80);
								v34 = fla(cx.fp as u64 + 10240, 80);
								v35 = (l64(a0)[first(&v29)] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v29, a0, v19);
									v43 = fla(cx.fp as u64 + 22528, 80);
									cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 22528), iota(0), 80), &v29, 80);
									break 'b12;
								} else {
									i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v29, v35, v19);
									v47 = fla(cx.fp as u64 + 22528, 80);
									cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 22528), iota(0), 80), &v29, 80);
									break 'b12;
								}
							}
							'b15: {
								cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v29, 80);
								v51 = i9be02a1d962f6884(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v29, a0, v33, a2);
								v52 = cne_r(v51, splat(4294967295u32 as u32));
								v53 = v52;
								v54 = and_r(v29, v53);
								v55 = any(&v54);
								if v55 {
									v57 = if95ffba7cba35ed2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v54, a0, splat(a1 as u32), v51);
									v58 = bsl_r(v54, v57, v52);
									v61 = v58;
									break 'b15;
								} else {
									v61 = v52;
									break 'b15;
								}
							}
							v62 = v61;
							v63 = and_r(v29, v62);
							v64 = bsl_r(v63, v51, v20);
							v65 = orr_r(v21, v63);
							v66 = bic_r(v29, v65);
							v67 = fla(cx.fp as u64 + 7732, 80);
							v68 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
							v69 = bsl_r(v66, v68, v19);
							(v18, v19, v20, v21) = (v66, v69, v64, v65);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v24 = bic_r(v0, v21);
				v25 = bsl_r(v24, splat(4294967295u32 as u32), v20);
				v16 = v25;
				break 'b4;
			}
		} else {
			v14 = i048231b358564b5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffc794fbff9ed30d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v187: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73728);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 216);
				v107 = fla(cx.fp as u64 + 26880, 216);
				i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v94, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v94, 216);
				v112 = fla(cx.fp as u64 + 33792, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20180, 216);
				v117 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v118 = fla(cx.fp as u64 + 35840, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 38144, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 41472, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v94, 104);
				v165 = fla(cx.fp as u64 + 44800, 360);
				v166 = (l64(v112)[first(&v94)] as u64);
				v168 = eq64(v112, splat64(v166 as u64));
				v169 = bic_r(v94, v168);
				v170 = orr_r(v152, v169);
				v172 = splat(if ((v135 == v135)) { u32::MAX } else { 0 });
				v173 = bic_r(v94, v172);
				v174 = orr_r(v170, v173);
				v175 = (l64(v136)[first(&v94)] as u64);
				v177 = eq64(v136, splat64(v175 as u64));
				v178 = bic_r(v94, v177);
				v179 = orr_r(v174, v178);
				v180 = any(&v179);
				if v180 {
					i31ff3599f8ba7a49(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				} else {
					i322eb6f509b41e3a(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v149, v166, v135, v175);
					v187 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				}
			}
			i5c3e19c7645a223c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v165, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffeacd76a8ae0403(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: bool;
	let mut v132: u64;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 38400);
	{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			'b13: {
				v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v105, v58, v118);
				v120 = (((v75 as u64)) as *const u64).read_unaligned();
				v121 = v119.wrapping_add(336u64);
				v122 = (((v121 as u64)) as *const u64).read_unaligned();
				v123 = (v122 == 0u64);
				v124 = splat(if v123 { u32::MAX } else { 0 });
				v125 = and_r(v105, v124);
				v126 = v119.wrapping_add(328u64);
				v127 = (((base_on(&v125, (v126 as u64)) as u64)) as *const u64).read_unaligned();
				v129 = (v123 & ((v127 == v120)));
				(((v119.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
				v132 = v119.wrapping_add(344u64);
				v133 = splat(if v129 { u32::MAX } else { 0 });
				v134 = bic_r(v105, v133);
				(((v132 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v105)] as u64));
				v139 = splat(if ((!v129)) { u32::MAX } else { 0 });
				v140 = and_r(v105, v139);
				v141 = any(&v140);
				if v141 {
					(((v119.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
					(((v119.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
					(((v119.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
					(((v119.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
					(((v126 as u64)) as *mut u64).write_unaligned(0u64);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			(((v121 as u64)) as *mut u64).write_unaligned(1u64);
			return ;
		} else {
			return ;
		}
	}
}

