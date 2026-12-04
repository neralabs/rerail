//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d81e59d69a1dbb6(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `sk_group_add_own_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dda7e8b42eb98f7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v13: bool;
	let mut v17: u32;
	v1 = k;
	if ((a3 < a4)) {
		v10 = a3;
		'l3: loop {
			v11 = i075cff12e57bcb6a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, v10, a2);
			id504223c85631459(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v11, 1u64);
			v13 = any(&v1);
			if v13 {
				v17 = v10.wrapping_add(1u32);
				if v13 {
					if ((v17 < a4)) {
						v10 = v17;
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

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4df0b849b206e891(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i473bcbace9c9f4c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i8c4b59c54a6242d6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i8c4b59c54a6242d6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, splat64(v28 as u64), a1);
			v31 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `by_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4df9810d5c93f8d9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v21: R<1>;
	let mut v52: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v10 as u64) as *mut u8, 104); }
	(v13, v14, v15, v16) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = (cx.fp as u64 + 96);
				v26 = (((v25 as u64)) as *const u32).read_unaligned();
				v28 = clt_r(v14, splat(v26 as u32));
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = v10.wrapping_add(80u64);
					v36 = add64(splat64(v33 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v37 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v29, v14), 4);
					v38 = ied65e4dd53a13bc0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a1, v37);
					v39 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v29, v14), 4);
					v40 = ied65e4dd53a13bc0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v52 = bsl_r(v47, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16) = (v47, v52, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e00b0f30f02f888(cx: Cx) {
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
	i87ee64609bcae41e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e9d7176605d0c6b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: i32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v44: u32;
	let mut v63: u32;
	let mut v54: u32;
	let mut v61: u32;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v63 = 0u32;
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v54.wrapping_mul(a1).wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, splat(v63 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v44 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
	{ let i = words1(v34); stj_u32(v2, splat((((((v44 as i32)).wrapping_mul(a4)) as u32)) as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		{ let i = words1(v77); stj_u32(v2, splat(a6 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eb9f44bea128d7f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 216);
		v9 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v14 = fla(cx.fp as u64 + 21248, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7636, 216);
		v19 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v20 = fla(cx.fp as u64 + 23296, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v35 = (((v15 as u64)) as *const u32).read_unaligned();
		v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v35);
		v37 = fla(cx.fp as u64 + 25600, 104);
		v39 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v40 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v39);
		v41 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v43 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(4u64 as u64)), v2);
		v46 = fla(cx.fp as u64 + 28928, 104);
		v48 = splat(if ((v40 == v40)) { u32::MAX } else { 0 });
		v49 = bic_r(v2, v48);
		v50 = (l64(v8)[first(&v2)] as u64);
		v52 = eq64(v8, splat64(v50 as u64));
		v53 = bic_r(v2, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v40 as u64), v8, v45);
			v58 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v40, v50, v45);
			v62 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v67 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
	v71 = cne_r(v69, splat(0u32 as u32));
	v72 = bic_r(v2, v71);
	v73 = fla(cx.fp as u64 + 25700, 104);
	v74 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v75 = fla(cx.fp as u64 + 25688, 104);
	v76 = ld_u32(((cx.fp as u64 + 25688)) as *const u8, iota(0), 104);
	return bsl_r(v72, mul_r(v74, v76), splat(0u32 as u32));
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f169dd64072348a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = ibdfba6a95dd40709(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f2823da95cfe187(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = ieec1b461b3a6f07c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

/// `ch_measure`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f2be9f62f162aec(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v157: i64;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	v4 = k;
	v24 = (l64(a0)[first(&v4)] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v4, v26);
	v28 = (l64(a1)[first(&v4)] as u64);
	v30 = eq64(a1, splat64(v28 as u64));
	v31 = bic_r(v4, v30);
	v32 = orr_r(v27, v31);
	v33 = any(&v32);
	if v33 {
		v36 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
		v38 = add64(a1, cat_w(v36, R([vdupq_n_u32(0); 1])));
		sta_u32(v38, v4, splat(0u32 as u32));
		v42 = add64(a1, cat_w(add_r(v36, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v42, v4, splat(0u32 as u32));
		v46 = add64(a1, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v46, v4, splat(0u32 as u32));
		v50 = add64(a1, cat_w(add_r(v36, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v50, v4, splat(0u32 as u32));
		v52 = i7d6cdc0355f9d086(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
		v54 = ceq_r(v52, splat(4294967295u32 as u32));
		v55 = and_r(v4, v54);
		v56 = bic_r(v4, v55);
		v57 = any(&v56);
		if v57 {
			v61 = add64(a0, splat64(176u64 as u64));
			v62 = lda_u32(v61, v56);
			v63 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v56, a0, v62, a2, splat(0u32 as u32));
			v64 = lda_u32(v61, v56);
			v65 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v56, a0, v64, a2, splat(1u32 as u32));
			v66 = i931691f3bb216dbe(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v56, a0, a1, v63, v65);
			v67 = i91467244a3ac41fd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v56, a0, v63, v65, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v56, v67, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l5: loop {
				'b10: {
					v80 = any(&v70);
					if v80 {
						v89 = cne_r(v71, splat(4294967295u32 as u32));
						v90 = and_r(v70, v89);
						v91 = any(&v90);
						if v91 {
							'b15: {
								v94 = add64(a0, splat64(180u64 as u64));
								v95 = lda_u32(v94, v90);
								v96 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v90, a0, v95, v71, splat(2u32 as u32));
								v97 = bsl_w(v90, v96, v72);
								v98 = lda_u32(v94, v90);
								v99 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v90, a0, v98, v71, splat(3u32 as u32));
								v100 = bsl_w(v90, v99, v73);
								v101 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v74);
								v102 = i8b53e32ad71a783e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v63, v65, v97, v100);
								v104 = bsl_r(v90, add_r(v75, splat(1u32 as u32)), v75);
								v106 = bsl_r(v90, add_r(v76, v102), v76);
								v107 = cgt_r(v102, splat(16u32 as u32));
								v110 = and_r(v107, ceq_r(v77, splat(0u32 as u32)));
								v111 = and_r(v90, v110);
								v112 = bsl_r(v111, splat(2u32 as u32), v77);
								v113 = lda_u32(v94, v90);
								v114 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v113, v71, splat(4u32 as u32));
								v116 = lda_u32(add64(a1, splat64(424u64 as u64)), v90);
								v119 = eq64(v114, cat_w(v116, R([vdupq_n_u32(0); 1])));
								v120 = and_r(v90, v119);
								v121 = bic_r(v90, v120);
								v122 = bic_r(v121, v55);
								v123 = any(&v122);
								if v123 {
									v127 = bsl_r(v122, add_r(v78, splat(1u32 as u32)), v78);
									v128 = lda_u32(v94, v122);
									v129 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v122, a0, v128, v71, splat(5u32 as u32));
									v130 = i0094954b5bae17ba(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v122, a1, v129, v102);
									v132 = ceq_r(v130, splat(4294967295u32 as u32));
									v133 = and_r(v122, v132);
									v134 = bic_r(v122, v132);
									v136 = bsl_r(v133, add_r(v79, splat(1u32 as u32)), v79);
									v137 = ceq_r(v66, R([vdupq_n_u32(0); 1]));
									v139 = and_r(v137, cne_r(v130, splat(6u32 as u32)));
									v142 = and_r(v139, ceq_r(v112, splat(0u32 as u32)));
									v143 = and_r(v134, v142);
									v144 = bsl_r(v143, splat(3u32 as u32), v112);
									(v147, v148, v149) = (v144, v127, v136);
									break 'b15;
								} else {
									(v147, v148, v149) = (v112, v78, v79);
									break 'b15;
								}
							}
							v150 = bic_r(v90, v55);
							v151 = any(&v150);
							if v151 {
								v153 = i91467244a3ac41fd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v150, a0, v63, v65, v101, v97, v100);
								v154 = bsl_r(v150, v153, v71);
								(v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v150, v154, v97, v100, v101, v104, v106, v147, v148, v149);
								continue 'l5;
							} else {
								(v82, v83, v84, v85, v86) = (v104, v147, v106, v148, v149);
								break 'b10;
							}
						} else {
							(v82, v83, v84, v85, v86) = (v75, v77, v76, v78, v79);
							break 'b10;
						}
					} else {
						(v82, v83, v84, v85, v86) = (v75, v77, v76, v78, v79);
						break 'b10;
					}
				}
				if v57 {
					'b20: {
						v157 = ((-1i64 as i32) as i64);
						v158 = i8b53e32ad71a783e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v56, a0, v63, v65, splat64(v157 as u64), splat64(v157 as u64));
						v160 = cgt_r(v82, splat(64u32 as u32));
						v161 = and_r(v56, v160);
						v162 = bic_r(v56, v160);
						v163 = bsl_r(v161, splat(1u32 as u32), v83);
						v164 = cgt_r(v158, splat(16u32 as u32));
						v167 = and_r(v164, ceq_r(v163, splat(0u32 as u32)));
						v168 = and_r(v162, v167);
						v169 = bsl_r(v168, splat(2u32 as u32), v163);
						v171 = cne_r(v169, splat(0u32 as u32));
						v172 = and_r(v56, v171);
						v173 = any(&v172);
						if v173 {
							sta_u32(v50, v172, v169);
							v177 = orr_r(v55, v172);
							v180 = v177;
							break 'b20;
						} else {
							v180 = v55;
							break 'b20;
						}
					}
					v181 = bic_r(v56, v180);
					v182 = any(&v181);
					if v182 {
						v184 = v66;
						v185 = bic_r(v181, v184);
						v187 = add_r(v82, bsl_r(v185, splat(1u32 as u32), splat(0u32 as u32)));
						v190 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v187, splat(1u32 as u32))));
						sta_u32(v38, v181, add_r(v190, mul_r(splat(4u32 as u32), add_r(v84, v158))));
						sta_u32(v42, v181, bsl_r(v185, add_r(splat(2u32 as u32), v85), splat(1u32 as u32)));
						sta_u32(v46, v181, orr_r(v187, R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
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
	} else {
		ic217bcebc75d2990(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v24, v28, a2);
		return ;
	}
}

/// `po_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f4adf8a3dc864a3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: i64;
	let mut v46: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v58: bool;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v107: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v98: R<1>;
	let mut v133: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v145: bool;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v175: R<1>;
	let mut v153: R<2>;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v171: R<1>;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v19 = (l64(a0)[first(&v4)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = (l64(a1)[first(&v4)] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v31 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
				v33 = cne_r(v31, splat(0u32 as u32));
				v34 = and_r(v4, v33);
				v35 = any(&v34);
				if v35 {
					v41 = add64(a1, splat64(24u64 as u64));
					v42 = lda_u64(v41, v34);
					v43 = add64(a1, splat64(32u64 as u64));
					v44 = lda_u64(v43, v34);
					v45 = ((-1i64 as i32) as i64);
					v46 = i8b53e32ad71a783e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, v42, v44, splat64(v45 as u64), splat64(v45 as u64));
					(v54, v55, v56, v57) = (v34, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v58 = any(&v54);
						if v58 {
							v61 = clt_r(v55, v46);
							v62 = and_r(v54, v61);
							v63 = any(&v62);
							if v63 {
								'b19: {
									v66 = lda_u64(v41, v62);
									v67 = lda_u64(v43, v62);
									v68 = i97d9f6a6cad0f389(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, a0, v66, v67, splat64(v45 as u64), splat64(v45 as u64), v55);
									v69 = cne_r(v68, splat(4294967295u32 as u32));
									v70 = v69;
									v71 = and_r(v62, v70);
									v72 = any(&v71);
									if v72 {
										v75 = lda_u64(v41, v71);
										v76 = cat_w(v68, R([vdupq_n_u32(0); 1]));
										v77 = fla(cx.fp as u64 + 10240, 8);
										v78 = i6214bde8b4f0799d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v71, a0, v75, v76, v77);
										v80 = bsl_r(v71, ceq_r(v78, splat(1u32 as u32)), v69);
										v83 = v80;
										break 'b19;
									} else {
										v83 = v69;
										break 'b19;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = fla(cx.fp as u64 + 10240, 8);
								v87 = ld64n((cx.fp as u64 + 10240) as u64);
								v90 = and_r(v83, eq64(v87, a2));
								v91 = and_r(v62, v90);
								v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v56);
								v93 = orr_r(v57, v91);
								v94 = bic_r(v62, v93);
								v95 = any(&v94);
								if v95 {
									v98 = bsl_r(v94, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v94, v98, v92, v93);
									continue 'l6;
								} else {
									(v49, v50) = (v93, v92);
									break 'b7;
								}
							} else {
								(v49, v50) = (v57, v56);
								break 'b7;
							}
						} else {
							(v49, v50) = (v57, v56);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v51 = bic_r(v4, v49);
			v52 = any(&v51);
			if v52 {
				(v103, v104, v105, v106) = (v51, splat(0u32 as u32), v49, v50);
				'l14: loop {
					'b22: {
						v107 = any(&v103);
						if v107 {
							v115 = lda_u32(add64(a1, splat64(52u64 as u64)), v103);
							v117 = clt_r(v104, v115);
							v118 = and_r(v103, v117);
							v119 = any(&v118);
							if v119 {
								'b28: {
									v126 = eq64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v104, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
									v127 = and_r(v118, v126);
									v128 = bic_r(v118, v127);
									v129 = bic_r(v128, v105);
									v130 = any(&v129);
									if v130 {
										v133 = i2075be578262df09(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v129, a0, a1, v104);
										(v141, v142, v143, v144) = (v129, splat(0u32 as u32), v106, v105);
										'l27: loop {
											v145 = any(&v141);
											if v145 {
												v148 = clt_r(v142, v133);
												v149 = and_r(v141, v148);
												v150 = any(&v149);
												if v150 {
													v153 = fla(cx.fp as u64 + 10240, 8);
													v154 = (words1(v142)[first(&v149)] as u32);
													v155 = i1d78fc713efa0a57(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v149, a0, a1, v104, v154, v153);
													v156 = ceq_r(v155, splat(1u32 as u32));
													v157 = v156;
													v158 = and_r(v149, v157);
													v159 = ld64n((cx.fp as u64 + 10240) as u64);
													v162 = and_r(v156, eq64(v159, a2));
													v163 = and_r(v149, v162);
													v164 = bsl_r(v163, splat(if true { u32::MAX } else { 0 }), v143);
													v165 = orr_r(v144, v163);
													v166 = bic_r(v149, v165);
													v167 = any(&v166);
													if v167 {
														v171 = bsl_r(v166, add_r(v142, splat(1u32 as u32)), v142);
														(v141, v142, v143, v144) = (v166, v171, v164, v165);
														continue 'l27;
													} else {
														(v136, v137) = (v165, v164);
														break 'b28;
													}
												} else {
													(v136, v137) = (v144, v143);
													break 'b28;
												}
											} else {
												(v136, v137) = (v144, v143);
												break 'b28;
											}
										}
									} else {
										(v136, v137) = (v105, v106);
										break 'b28;
									}
								}
								v138 = bic_r(v118, v136);
								v139 = any(&v138);
								if v139 {
									v175 = bsl_r(v138, add_r(v104, splat(1u32 as u32)), v104);
									(v103, v104, v105, v106) = (v138, v175, v136, v137);
									continue 'l14;
								} else {
									(v109, v110) = (v136, v137);
									break 'b22;
								}
							} else {
								(v109, v110) = (v105, v106);
								break 'b22;
							}
						} else {
							(v109, v110) = (v105, v106);
							break 'b22;
						}
					}
					v111 = bic_r(v51, v109);
					v112 = bsl_r(v111, splat(if false { u32::MAX } else { 0 }), v110);
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v50;
				break 'b5;
			}
		} else {
			v37 = i3032991a7e19bff4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v19, v23, a2, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f71221a7a5d2b49(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i40adf3d1dbd529ce(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ib403742a8af502a2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i9006433d3ff736fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `packed_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fae30445d3e08b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<1>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v29: R<2>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i473bcbace9c9f4c3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `layer_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fc6a3cb91d8e305(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: bool;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v41: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v113: u32;
	let mut v111: u32;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v145: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v166: R<1>;
	let mut v182: u64;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v200: R<1>;
	let mut v204: R<1>;
	'b4: {
		v7 = k;
		v22 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v30 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v31 = (((a0 as u64)) as *const u64).read_unaligned();
		v33 = ceq_r(a2, splat(0u32 as u32));
		v34 = and_r(v7, v33);
		v35 = bic_r(v7, v34);
		v36 = any(&v35);
		if v36 {
			v38 = cle_r(a2, splat(v22 as u32));
			(v43, v44, v45) = (v35, splat(0u32 as u32), v38);
			'l3: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v58 = and_r(clt_r(v44, a2), v45);
						v59 = and_r(v43, v58);
						v60 = any(&v59);
						if v60 {
							v65 = ld_u8((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v59, v44), 1);
							v66 = v65;
							v73 = bsl_r(v59, ceq_r(v66, and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v44), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v45);
							v74 = bic_r(v59, v34);
							v75 = any(&v74);
							if v75 {
								v79 = bsl_r(v74, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45) = (v74, v79, v73);
								continue 'l3;
							} else {
								v48 = v73;
								break 'b9;
							}
						} else {
							v48 = v45;
							break 'b9;
						}
					} else {
						v48 = v45;
						break 'b9;
					}
				}
				v49 = v48;
				v50 = and_r(v35, v49);
				v51 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v52 = orr_r(v34, v50);
				v53 = bic_r(v35, v52);
				v54 = any(&v53);
				if v54 {
					'b16: {
						v82 = ceq_r(a2, splat(1u32 as u32));
						v84 = and_r(v82, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
						v86 = and_r(v84, splat(if ((v28 != 2u32)) { u32::MAX } else { 0 }));
						v87 = v86;
						v88 = and_r(v53, v87);
						v89 = any(&v88);
						if v89 {
							v94 = ie73f3728a01d3c26(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v88, v26, and_r((lo::<1, 2>(a1)), splat(15u32 as u32)));
							v96 = bsl_r(v88, ne64(v94, splat64(0u64 as u64)), v86);
							v99 = v96;
							break 'b16;
						} else {
							v99 = v86;
							break 'b16;
						}
					}
					v100 = v99;
					v101 = and_r(v53, v100);
					v102 = bsl_r(v101, splat(if true { u32::MAX } else { 0 }), v51);
					v103 = orr_r(v52, v101);
					v104 = bic_r(v53, v103);
					v105 = any(&v104);
					if v105 {
						'b21: {
							if v30 {
								v113 = 0u32;
								break 'b21;
							} else {
								v111 = (((v31.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v113 = v111;
								break 'b21;
							}
						}
						(v115, v116, v117, v118) = (v104, splat(0u32 as u32), v103, v102);
						'l22: loop {
							'b27: {
								v119 = any(&v115);
								if v119 {
									v127 = clt_r(v116, splat(v113 as u32));
									v128 = and_r(v115, v127);
									v129 = any(&v128);
									if v129 {
										'b30: {
											v132 = (words1(v116)[first(&v128)] as u32);
											v133 = ic1941d70578c9e0d(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v128, a0, v132);
											v135 = (((v133.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
											v137 = (((v133.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
											v138 = (v137 == 2u32);
											if v138 {
												v145 = splat(if v138 { u32::MAX } else { 0 });
												break 'b30;
											} else {
												v143 = bsl_r(v128, splat(if ((v137 == 3u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
												v145 = v143;
												break 'b30;
											}
										}
										'b33: {
											v146 = v145;
											v147 = bic_r(v128, v146);
											v149 = and_r(cge_r(splat(v135 as u32), a2), splat(1));
											v150 = (v137 == 0u32);
											if v150 {
												v153 = bsl_r(v147, ceq_r(splat(v135 as u32), a2), splat(if v150 { u32::MAX } else { 0 }));
												v156 = v153;
												break 'b33;
											} else {
												v156 = splat(if v150 { u32::MAX } else { 0 });
												break 'b33;
											}
										}
										v159 = cne_r(bsl_r(v147, and_r(v156, splat(1)), v149), R([vdupq_n_u32(0); 1]));
										(v161, v162, v163) = (v128, splat(0u32 as u32), v159);
										'l34: loop {
											'b39: {
												v164 = any(&v161);
												if v164 {
													v177 = and_r(clt_r(v162, a2), v163);
													v178 = and_r(v161, v177);
													v179 = any(&v178);
													if v179 {
														v182 = v133.wrapping_add(8u64);
														v183 = mul_r(splat(2u32 as u32), v162);
														v186 = ld_u16((0u64.wrapping_add((v182 as u64))) as *const u8, ix_on(v178, v183), 1);
														v187 = v186;
														v194 = bsl_r(v178, ceq_r(v187, and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v162), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v163);
														v195 = bic_r(v178, v117);
														v196 = any(&v195);
														if v196 {
															v200 = bsl_r(v195, add_r(v162, splat(1u32 as u32)), v162);
															(v161, v162, v163) = (v195, v200, v194);
															continue 'l34;
														} else {
															v166 = v194;
															break 'b39;
														}
													} else {
														v166 = v163;
														break 'b39;
													}
												} else {
													v166 = v163;
													break 'b39;
												}
											}
											v167 = bic_r(v128, v117);
											v168 = v166;
											v169 = and_r(v167, v168);
											v170 = bsl_r(v169, splat(if true { u32::MAX } else { 0 }), v118);
											v171 = orr_r(v117, v169);
											v172 = bic_r(v128, v171);
											v173 = any(&v172);
											if v173 {
												v204 = bsl_r(v172, add_r(v116, splat(1u32 as u32)), v116);
												(v115, v116, v117, v118) = (v172, v204, v171, v170);
												continue 'l22;
											} else {
												(v121, v122) = (v171, v170);
												break 'b27;
											}
										}
									} else {
										(v121, v122) = (v117, v118);
										break 'b27;
									}
								} else {
									(v121, v122) = (v117, v118);
									break 'b27;
								}
							}
							v123 = bic_r(v104, v121);
							v124 = bsl_r(v123, splat(if false { u32::MAX } else { 0 }), v122);
							v41 = v124;
							break 'b4;
						}
					} else {
						v41 = v102;
						break 'b4;
					}
				} else {
					v41 = v51;
					break 'b4;
				}
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `phase_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fdbd6430f91b755(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v14: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v73: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v159: R<2>;
	let mut v160: u64;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v211: R<1>;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v241: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v262: u32;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v281: u64;
	let mut v284: u64;
	let mut v287: u64;
	let mut v292: u32;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v303: u32;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<1>;
	let mut v325: u64;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v331: R<1>;
	let mut v333: R<1>;
	v14 = k;
	v39 = (l64(a0)[first(&v14)] as u64);
	v41 = eq64(a0, splat64(v39 as u64));
	v42 = bic_r(v14, v41);
	v43 = (l64(a1)[first(&v14)] as u64);
	v45 = eq64(a1, splat64(v43 as u64));
	v46 = bic_r(v14, v45);
	v47 = orr_r(v42, v46);
	v48 = (l64(a3)[first(&v14)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v14, v50);
	v52 = orr_r(v47, v51);
	v53 = any(&v52);
	if v53 {
		v55 = add64(a0, splat64(184u64 as u64));
		v56 = lda_u64(v55, v14);
		v58 = lda_u32(add64(v56, splat64(0u64 as u64)), v14);
		v59 = lda_u64(a1, v14);
		v61 = lda_u32(add64(v59, splat64(0u64 as u64)), v14);
		v62 = lda_u64(a1, v14);
		v64 = lda_u32(add64(v62, splat64(4u64 as u64)), v14);
		v65 = sub_r(v61, v64);
		(v69, v70) = (v14, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v71 = any(&v69);
				if v71 {
					v115 = clt_r(v70, v58);
					v116 = and_r(v69, v115);
					v117 = any(&v116);
					if v117 {
						v120 = fla(cx.fp as u64 + 14080, 64);
						v123 = add64(v120, mul64(cat_w(v70, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v124 = lda_u64(v55, v116);
						v128 = lda_u8(add64(v124, cat_w(add_r(splat(32u32 as u32), v70), R([vdupq_n_u32(0); 1]))), v116);
						v131 = ceq_r(v128, splat(1u32 as u32));
						v132 = bic_r(v116, v131);
						sta_u32(v123, v116, bsl_r(v132, splat(65540u32 as u32), splat(8u32 as u32)));
						if v117 {
							v138 = bsl_r(v116, add_r(v70, splat(1u32 as u32)), v70);
							(v69, v70) = (v116, v138);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v73 = (cx.fp as u64 + 16128);
			core::ptr::write_bytes((v73 as u64) as *mut u8, 0, 24);
			(((v73 as u64)) as *mut u32).write_unaligned(65540u32);
			v76 = (cx.fp as u64 + 16132);
			(((v76 as u64)) as *mut u32).write_unaligned(8u32);
			v78 = (cx.fp as u64 + 16136);
			(((v78 as u64)) as *mut u32).write_unaligned(4u32);
			v80 = (cx.fp as u64 + 16140);
			(((v80 as u64)) as *mut u32).write_unaligned(4u32);
			v82 = (cx.fp as u64 + 16144);
			(((v82 as u64)) as *mut u32).write_unaligned(4u32);
			v84 = (cx.fp as u64 + 16148);
			(((v84 as u64)) as *mut u32).write_unaligned(4u32);
			v86 = (cx.fp as u64 + 16896);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 8);
			(((v86 as u64)) as *mut u32).write_unaligned(65540u32);
			v89 = (cx.fp as u64 + 16900);
			(((v89 as u64)) as *mut u32).write_unaligned(4u32);
			v91 = fla(cx.fp as u64 + 14080, 64);
			v92 = lda_u64(v55, v14);
			v94 = lda_u8(add64(v92, splat64(48u64 as u64)), v14);
			v95 = v94;
			v96 = (words1(v58)[first(&v14)] as u32);
			v97 = (words1(v95)[first(&v14)] as u32);
			v98 = (words1(v64)[first(&v14)] as u32);
			v99 = ia9d10f7102456e20(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v91, v96, v97, v98);
			v100 = (words1(v61)[first(&v14)] as u32);
			v101 = ia2297970bcfefb32(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v73, 6u32, 0u32, v100);
			v102 = (words1(v65)[first(&v14)] as u32);
			v103 = ia2297970bcfefb32(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v86, 2u32, 0u32, v102);
			v104 = ceq_r(v99, splat(4294967295u32 as u32));
			v106 = orr_r(v104, ceq_r(v101, splat(4294967295u32 as u32)));
			v109 = orr_r(v106, ceq_r(v103, splat(4294967295u32 as u32)));
			v110 = and_r(v14, v109);
			v111 = bic_r(v14, v110);
			v112 = any(&v111);
			if v112 {
				'b17: {
					v141 = add64(a0, splat64(208u64 as u64));
					v142 = lda_u32(v141, v111);
					v144 = cne_r(v142, splat(4294967295u32 as u32));
					v145 = and_r(v111, v144);
					v146 = any(&v145);
					if v146 {
						'b18: {
							v149 = fla(cx.fp as u64 + 17920, 80);
							v150 = lda_u32(v141, v145);
							v151 = fla(cx.fp as u64 + 20480, 80);
							v152 = (l64(a0)[first(&v145)] as u64);
							v154 = eq64(a0, splat64(v152 as u64));
							v155 = bic_r(v145, v154);
							v156 = any(&v155);
							if v156 {
								i58938a7268705b63(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v145, a0, v150);
								v167 = fla(cx.fp as u64 + 34816, 80);
								cpy(at((cx.fp as u64 + 20480), iota(0), 80), at((cx.fp as u64 + 34816), iota(0), 80), &v145, 80);
								break 'b18;
							} else {
								if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v145, v152, v150);
								v171 = fla(cx.fp as u64 + 34816, 80);
								cpy(at((cx.fp as u64 + 20480), iota(0), 80), at((cx.fp as u64 + 34816), iota(0), 80), &v145, 80);
								break 'b18;
							}
						}
						cpy(at((cx.fp as u64 + 17920), iota(0), 80), at((cx.fp as u64 + 20480), iota(0), 80), &v145, 80);
						v175 = lda_u32(v141, v145);
						v176 = lda_u32(v141, v145);
						v177 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v145, a0, v176);
						v179 = lda_u64(add64(v177, splat64(336u64 as u64)), v145);
						v180 = lo::<1, 2>(v179);
						v181 = fla(cx.fp as u64 + 17968, 80);
						v182 = ld_u32(((cx.fp as u64 + 17968)) as *const u8, iota(0), 80);
						v183 = add_r(v99, splat(8u32 as u32));
						{ let i = words1(v183); stj_u32(v145, v182, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v187 = add_r(v99, splat(208u32 as u32));
						{ let i = words1(v187); stj_u32(v145, v175, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v191 = add_r(v99, splat(144u32 as u32));
						v193 = add64(splat64(a2 as u64), cat_w(v191, R([vdupq_n_u32(0); 1])));
						{ let i = words1(v191); stj_u64(v145, cat_w(v180, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v196 = add_r(v99, splat(4u32 as u32));
						v198 = add64(splat64(a2 as u64), cat_w(v196, R([vdupq_n_u32(0); 1])));
						v199 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v145, v196), 1);
						{ let i = words1(v196); stj_u32(v145, orr_r(v199, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b21: {
					v159 = fla(cx.fp as u64 + 17920, 216);
					v160 = (l64(a0)[first(&v111)] as u64);
					v162 = eq64(a0, splat64(v160 as u64));
					v163 = bic_r(v111, v162);
					v164 = any(&v163);
					if v164 {
						i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, a0);
						v204 = fla(cx.fp as u64 + 41984, 216);
						cpy(at((cx.fp as u64 + 17920), iota(0), 216), at((cx.fp as u64 + 41984), iota(0), 216), &v111, 216);
						break 'b21;
					} else {
						ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v160);
						v208 = fla(cx.fp as u64 + 41984, 216);
						cpy(at((cx.fp as u64 + 17920), iota(0), 216), at((cx.fp as u64 + 41984), iota(0), 216), &v111, 216);
						break 'b21;
					}
				}
				'b24: {
					v211 = ld_u32(((cx.fp as u64 + 17920)) as *const u8, iota(0), 216);
					v212 = (((cx.fp as u64 + 17920).wrapping_add(first(&v111) as u64 * 216)) as *const u32).read_unaligned();
					v213 = i13d8791caa1dfa60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, a2, a5, 1u32, v99, v212, true);
					v214 = ceq_r(v213, R([vdupq_n_u32(0); 1]));
					v215 = v214;
					v216 = bic_r(v111, v215);
					v217 = any(&v216);
					if v217 {
						v219 = i13d8791caa1dfa60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v216, a2, a5, 1u32, v101, 0u32, false);
						v221 = bsl_r(v216, ceq_r(v219, R([vdupq_n_u32(0); 1])), v214);
						v224 = v221;
						break 'b24;
					} else {
						v224 = v214;
						break 'b24;
					}
				}
				'b27: {
					v225 = v224;
					v226 = bic_r(v111, v225);
					v227 = any(&v226);
					if v227 {
						v229 = i13d8791caa1dfa60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v226, a2, a5, 1u32, v103, 0u32, false);
						v231 = bsl_r(v226, ceq_r(v229, R([vdupq_n_u32(0); 1])), v224);
						v234 = v231;
						break 'b27;
					} else {
						v234 = v224;
						break 'b27;
					}
				}
				v235 = v234;
				v236 = and_r(v111, v235);
				v237 = orr_r(v110, v236);
				v238 = bic_r(v111, v237);
				v239 = any(&v238);
				if v239 {
					'b32: {
						v241 = lda_u64(v55, v238);
						v243 = lda_u32(add64(v241, splat64(12u64 as u64)), v238);
						v244 = cne_r(v243, splat(0u32 as u32));
						v245 = ceq_r(v244, R([vdupq_n_u32(0); 1]));
						v246 = v245;
						v247 = and_r(v238, v246);
						v248 = any(&v247);
						if v248 {
							v251 = (words1(v64)[first(&v247)] as u32);
							v252 = i7f6800ede004d88c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v247, a2, a5, 1u32, v99, v251);
							v254 = bsl_r(v247, ceq_r(v252, R([vdupq_n_u32(0); 1])), v245);
							v257 = v254;
							break 'b32;
						} else {
							v257 = v245;
							break 'b32;
						}
					}
					'b35: {
						v258 = v257;
						v259 = bic_r(v238, v258);
						v260 = any(&v259);
						if v260 {
							v262 = (words1(v65)[first(&v259)] as u32);
							v263 = i7f6800ede004d88c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v259, a2, a5, 1u32, v103, v262);
							v265 = bsl_r(v259, ceq_r(v263, R([vdupq_n_u32(0); 1])), v257);
							v268 = v265;
							break 'b35;
						} else {
							v268 = v257;
							break 'b35;
						}
					}
					v269 = v268;
					v270 = and_r(v238, v269);
					v271 = orr_r(v237, v270);
					v272 = bic_r(v238, v271);
					v273 = any(&v272);
					if v273 {
						'b41: {
							(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
							(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
							(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
							v281 = a2.wrapping_add(336u64);
							(((v281 as u64)) as *mut u64).write_unaligned((l64(cat_w(v99, R([vdupq_n_u32(0); 1])))[last(&v272)] as u64));
							v284 = a2.wrapping_add(344u64);
							(((v284 as u64)) as *mut u64).write_unaligned((l64(cat_w(v101, R([vdupq_n_u32(0); 1])))[last(&v272)] as u64));
							v287 = a2.wrapping_add(352u64);
							(((v287 as u64)) as *mut u64).write_unaligned((l64(cat_w(v103, R([vdupq_n_u32(0); 1])))[last(&v272)] as u64));
							if v273 {
								v292 = 360u32;
								'l40: loop {
									(((a2.wrapping_add(((v292 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v273 {
										v303 = v292.wrapping_add(4u32);
										if v273 {
											if ((v303 < 432u32)) {
												v292 = v303;
												continue 'l40;
											} else {
												break 'b41;
											}
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								}
							} else {
								break 'b41;
							}
						}
						'b50: {
							v297 = v244;
							v298 = and_r(v272, v297);
							v299 = any(&v298);
							if v299 {
								v311 = (words1(v64)[first(&v298)] as u32);
								v312 = i4870ec6e3fe70f1e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v298, a0, a2, v311, a5);
								v314 = ceq_r(v312, splat(4294967295u32 as u32));
								v315 = and_r(v298, v314);
								v316 = orr_r(v271, v315);
								v317 = bic_r(v298, v316);
								v318 = any(&v317);
								if v318 {
									v325 = a2.wrapping_add(392u64);
									(((v325 as u64)) as *mut u64).write_unaligned((l64(cat_w(v312, R([vdupq_n_u32(0); 1])))[last(&v317)] as u64));
									v321 = v316;
									break 'b50;
								} else {
									v321 = v316;
									break 'b50;
								}
							} else {
								v321 = v271;
								break 'b50;
							}
						}
						v322 = bic_r(v272, v321);
						v323 = any(&v322);
						if v323 {
							v331 = lda_u32(add64(a3, splat64(32u64 as u64)), v322);
							v333 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v322, a5, a4, cat_w(v331, R([vdupq_n_u32(0); 1])));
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
	} else {
		id9ec32e95c6dbd03(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, v39, v43, a2, v48, a4, a5);
		return ;
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fe43e6d8ebc1b10(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `intern_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i503038fa348502e0(cx: Cx) {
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
	i92f7770f6a8d9654(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i504c2812794b531d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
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
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b5: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(1u32 as u32));
			v19 = and_r(v0, v18);
			v20 = bic_r(v0, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v28 = ceq_r(a1, splat(2u32 as u32));
					v29 = and_r(v20, v28);
					v30 = any(&v29);
					if v30 {
						v33 = add64(a0, splat64(8u64 as u64));
						v34 = lda_u64(v33, v29);
						v35 = add64(a0, splat64(32u64 as u64));
						v36 = lda_u64(v33, v29);
						v37 = i4f71221a7a5d2b49(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v29, v34, v35, v36, a2);
						v38 = bsl_r(v29, v37, a2);
						v39 = orr_r(v19, v29);
						(v42, v43) = (v39, v38);
						break 'b8;
					} else {
						(v42, v43) = (v19, a2);
						break 'b8;
					}
				}
				v44 = bic_r(v20, v42);
				v46 = ceq_r(a1, splat(3u32 as u32));
				v47 = and_r(v44, v46);
				v48 = bsl_r(v47, splat(0u32 as u32), v43);
				v49 = orr_r(v42, v47);
				v50 = bic_r(v44, v49);
				v51 = bsl_r(v50, splat(4294967295u32 as u32), v48);
				v25 = v51;
				break 'b5;
			} else {
				v25 = a2;
				break 'b5;
			}
		} else {
			v23 = ib87b6922efc41b5f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i505126bae0fdb3bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i82141349528a2365(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50b85ae37046307f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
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

/// `order_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50c3ac8a150f215b(cx: Cx) {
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
	i40f1a953885ac72f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50ff94b51fcf463d(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v23: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i16e0f0985e5c5e07(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, v32);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `bloom_x`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i513207331a6d07f1(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v21: R<1>;
	let mut v53: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	(v12, v13, v14, v15, v16) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v12);
			if v17 {
				v25 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v27 = clt_r(v13, splat(v25 as u32));
				v28 = and_r(v12, v27);
				v29 = any(&v28);
				if v29 {
					v33 = add_r(splat(64u32 as u32), mul_r(v13, splat(16u32 as u32)));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v28, v33), 1);
					v37 = ceq_r(v36, splat(16u32 as u32));
					v38 = v37;
					v39 = and_r(v28, v38);
					v41 = bsl_r(v39, sub_r(v14, splat(1u32 as u32)), v14);
					v44 = bsl_r(v39, ceq_r(v14, splat(0u32 as u32)), v37);
					v45 = and_r(v28, v44);
					v46 = bsl_r(v45, v13, v15);
					v47 = orr_r(v16, v45);
					v48 = bic_r(v28, v47);
					v49 = any(&v48);
					if v49 {
						v53 = bsl_r(v48, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16) = (v48, v53, v41, v46, v47);
						continue 'l1;
					} else {
						(v19, v20) = (v47, v46);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v1, v19);
		return bsl_r(v21, splat(4294967295u32 as u32), v20);
	}
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i516c8065a29b29e5(cx: Cx) {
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
	i3e6a79d164af6f15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_run_bucket`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i518dea331c738b2f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v41: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v104: bool;
	let mut v93: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v106: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v134: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	'b3: {
		v2 = k;
		v24 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v24.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v30 == 0u32)) {
			v41 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v34 = i91d3d634c8e5dfaf(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, v28, a1);
			v36 = 328u32.wrapping_add(4u32.wrapping_mul(v30));
			v39 = (((v26.wrapping_add(((v36 as u64))) as u64)) as *const u32).read_unaligned();
			(v43, v44, v45) = (v2, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l4: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v55 = clt_r(v44, splat(v39 as u32));
						v58 = and_r(v55, ceq_r(v45, splat(4294967295u32 as u32)));
						v59 = and_r(v43, v58);
						v60 = any(&v59);
						if v60 {
							'b14: {
								v63 = v36.wrapping_add(4u32);
								v64 = mul_r(splat(5u32 as u32), v44);
								v67 = add_r(splat(v63 as u32), mul_r(splat(4u32 as u32), add_r(v64, splat(0u32 as u32))));
								v70 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v59, v67), 1);
								v71 = ceq_r(v70, a2);
								v72 = v71;
								v73 = and_r(v59, v72);
								v74 = any(&v73);
								if v74 {
									v79 = add_r(splat(v63 as u32), mul_r(splat(4u32 as u32), add_r(v64, splat(1u32 as u32))));
									v82 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v73, v79), 1);
									v84 = bsl_r(v73, ceq_r(v82, v34), v71);
									v87 = v84;
									break 'b14;
								} else {
									v87 = v71;
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v59, v88);
							v90 = bsl_r(v89, v44, v45);
							if v60 {
								v93 = bsl_r(v59, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45) = (v59, v93, v90);
								continue 'l4;
							} else {
								v48 = v90;
								break 'b9;
							}
						} else {
							v48 = v45;
							break 'b9;
						}
					} else {
						v48 = v45;
						break 'b9;
					}
				}
				v50 = ceq_r(v48, splat(4294967295u32 as u32));
				v51 = and_r(v2, v50);
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					v98 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v101, v102, v103) = (v52, splat(0u32 as u32), v98);
					'l15: loop {
						'b22: {
							v104 = any(&v101);
							if v104 {
								v136 = add_r(a1, splat(8u32 as u32));
								v139 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v101, v136), 1);
								v141 = clt_r(v102, v139);
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									'b25: {
										v149 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v102.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v150 = and_r(v142, v149);
										v151 = any(&v150);
										if v151 {
											v158 = i441e4226f1ccdb66(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v150, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v102)))));
											v159 = v158;
											v163 = bsl_r(v150, mul_r(eor_r(v103, (lo::<1, 2>(v159))), splat(2246822519u32 as u32)), v103);
											v168 = bsl_r(v150, mul_r(eor_r(v163, (lo::<1, 2>(shr64(v159, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v103);
											v171 = v168;
											break 'b25;
										} else {
											v171 = v103;
											break 'b25;
										}
									}
									v172 = bic_r(v142, v51);
									v173 = any(&v172);
									if v173 {
										v176 = bsl_r(v172, add_r(v102, splat(1u32 as u32)), v102);
										(v101, v102, v103) = (v172, v176, v171);
										continue 'l15;
									} else {
										v106 = v171;
										break 'b22;
									}
								} else {
									v106 = v103;
									break 'b22;
								}
							} else {
								v106 = v103;
								break 'b22;
							}
						}
						v108 = eor_r(v106, R(core::array::from_fn(|r| vshlq_u32(v106.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v109 = v36.wrapping_add(4u32);
						v110 = mul_r(splat(5u32 as u32), v48);
						v113 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(4u32 as u32))));
						v116 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v113), 1);
						(((a3 as u64)) as *mut u32).write_unaligned((words1(v116)[last(&v52)] as u32));
						v120 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(3u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v120), 1);
						v126 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(2u32 as u32))));
						v129 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v126), 1);
						v134 = bsl_r(v52, add_r(v123, mul_r(splat(4u32 as u32), and_r(v108, sub_r(v129, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v41 = v134;
						break 'b3;
					}
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b3;
				}
			}
		}
	}
	return v41;
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51acba47c0e5954a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: i64, a5: i64, a6: i64, a7: i64) {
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
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64 + 3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i42ede89136b70b0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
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
				i29b01635f7e9d19e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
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

/// `work_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52579fc71ee38056(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: u32;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v71: u32;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	v1 = k;
	v8 = fla(cx.fp as u64 + 512, 64);
	v9 = (!63u32);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a0.wrapping_add(((((623u32 & v9)) as u64))) as u64), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 520, 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(a1 as u32), |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 524, 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0) as u32), |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 528, 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = 4u32.wrapping_mul(a1);
	v26 = (64u32.wrapping_add(v23).wrapping_add(63u32) & v9);
	v27 = fla(cx.fp as u64 + 532, 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(v26 as u32), |j| (((cx.fp as u64 + 532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = (v26.wrapping_add(v23).wrapping_add(63u32) & v9);
	v32 = fla(cx.fp as u64 + 536, 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(v31 as u32), |j| (((cx.fp as u64 + 536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = (v31.wrapping_add(v23).wrapping_add(63u32) & v9);
	v37 = fla(cx.fp as u64 + 540, 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(v36 as u32), |j| (((cx.fp as u64 + 540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla(cx.fp as u64 + 544, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64 + 544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla(cx.fp as u64 + 548, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64 + 548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, splat(v23 as u32)), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla(cx.fp as u64 + 552, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64 + 552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, splat(v23 as u32)), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla(cx.fp as u64 + 556, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64 + 556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, splat(v23 as u32)), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla(cx.fp as u64 + 560, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64 + 560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v74 = and_r(add_r(add_r(v67, splat(v71 as u32)), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla(cx.fp as u64 + 564, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64 + 564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, splat(v23 as u32)), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla(cx.fp as u64 + 568, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64 + 568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, splat(v71 as u32)), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla(cx.fp as u64 + 572, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64 + 572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla(cx.fp as u64 + 3072, 64);
	cpy(at((cx.fp as u64 + 3072), iota(0), 64), at((cx.fp as u64 + 512), iota(0), 64), &v1, 64);
	return ;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52b18dd1e90a7dd1(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla(cx.fp as u64 + 8192, 368);
			v18 = fla(cx.fp as u64 + 19968, 368);
			i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = fla(cx.fp as u64 + 63488, 368);
			cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v0, 368);
			v23 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, a0, v13, v28, 2u32);
							v39 = eq64(v38, a3);
							v40 = v39;
							v41 = and_r(v34, v40);
							v42 = any(&v41);
							if v42 {
								v45 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v41, a0, v13, v28, 3u32);
								v47 = bsl_r(v41, eq64(v45, a4), v39);
								v50 = v47;
								break 'b11;
							} else {
								v50 = v39;
								break 'b11;
							}
						}
						v51 = v50;
						v52 = and_r(v34, v51);
						v54 = bsl_r(v52, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v56 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, v17);
							v57 = bsl_r(v34, v56, v28);
							(v27, v28, v29) = (v34, v57, v54);
							continue 'l4;
						} else {
							v25 = v54;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52fb688ab0f84e24(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v45: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52fde9814d58a8cf(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = idf09f6f46445b4b8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i2f5ea72d291808fc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i822b17182c91f6ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `po_free`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i530b1b1f8ad91252(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v30: R<1>;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v31: R<1>;
	let mut v50: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			v19 = i2075be578262df09(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
			(v25, v26, v27) = (v1, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v28 = any(&v25);
					if v28 {
						v34 = clt_r(v26, v19);
						v35 = and_r(v25, v34);
						v36 = any(&v35);
						if v36 {
							v39 = fla(cx.fp as u64 + 9984, 8);
							{ let i = words1(iota(0)); stj_u64(v35, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v41 = (words1(v26)[first(&v35)] as u32);
							v42 = i1d78fc713efa0a57(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v35, a0, a1, a2, v41, v39);
							v44 = ceq_r(v42, splat(6u32 as u32));
							v45 = and_r(v35, v44);
							v46 = bsl_r(v45, splat(1u32 as u32), v27);
							if v36 {
								v50 = bsl_r(v35, add_r(v26, splat(1u32 as u32)), v26);
								(v25, v26, v27) = (v35, v50, v46);
								continue 'l3;
							} else {
								v30 = v46;
								break 'b9;
							}
						} else {
							v30 = v27;
							break 'b9;
						}
					} else {
						v30 = v27;
						break 'b9;
					}
				}
				v31 = cne_r(v30, splat(0u32 as u32));
				v23 = v31;
				break 'b4;
			}
		} else {
			v21 = iaa25d37287f7df02(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, a2);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5340ab61083355c1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i536bd470a8eff99b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

