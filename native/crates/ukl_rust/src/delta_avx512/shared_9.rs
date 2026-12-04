//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1062422226a3c16d(cx: Cx) {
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
	i6b20deedc0f63db8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_value`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10a67b5a1ad8fb21(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b5: {
		v1 = k;
		v15 = and_r(a5, splat(255u32 as u32));
		v17 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = ceq_r(v17, splat(255u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = ceq_r(v17, splat(6u32 as u32));
				v29 = orr_r(v26, ceq_r(v15, splat(255u32 as u32)));
				v30 = bic_r(v23, v29);
				v31 = any(&v30);
				if v31 {
					v36 = add_r(splat(4u32 as u32), v15);
					v38 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a4), v36)));
					v45 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v42), 1);
					v46 = bsl_r(v30, v45, splat(0u32 as u32));
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = i36f7b978492335e9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v23, a0, a1, a2, v17, v49, v19);
			v51 = bsl_w(v23, v50, a2);
			v34 = v51;
			break 'b5;
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10aca8de0d7f67f7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v13: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	'b3: {
		v0 = k;
		v13 = mul_r(splat(8u32 as u32), a2);
		v19 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v21 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v19)));
		v27 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v33 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v35 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v33)));
		v41 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v47 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v53 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v55 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v53)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v57 = (l64(v21)[first(&v0)] as u64);
		v59 = eq64(v21, splat64(v57 as u64));
		v60 = bic_r(v0, v59);
		v61 = (l64(v35)[first(&v0)] as u64);
		v63 = eq64(v35, splat64(v61 as u64));
		v64 = bic_r(v0, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(v55)[first(&v0)] as u64);
		v68 = eq64(v55, splat64(v66 as u64));
		v69 = bic_r(v0, v68);
		v70 = orr_r(v65, v69);
		v71 = (l64(a3)[first(&v0)] as u64);
		v73 = eq64(a3, splat64(v71 as u64));
		v74 = bic_r(v0, v73);
		v75 = orr_r(v70, v74);
		v76 = any(&v75);
		if v76 {
			ibbf5c4769502128e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, a3);
			v79 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i8d800daf8126877e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, v71);
			v83 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v86 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10ceaea0f7c2b105(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10f5057578de72d6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11029155e164acf9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: R<1>, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla(cx.fp as u64 + 9728, 280);
	cpy(at((cx.fp as u64 + 9728), iota(0), 280), [(a0 as u64); 16], &v0, 176);
	v16 = fla(cx.fp as u64 + 9904, 280);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64 + 9904)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 9912, 280);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 9912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 9920, 280);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64 + 9920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 9928, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64 + 9928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	cpy(at((cx.fp as u64 + 9728).wrapping_add(208u64), iota(0), 280), [(a5 as u64); 16], &v0, 48);
	v26 = fla(cx.fp as u64 + 9984, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 9988, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a7 as u32), |j| (((cx.fp as u64 + 9988)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 9992, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a8 as u32), |j| (((cx.fp as u64 + 9992)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 9996, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a9 as u32), |j| (((cx.fp as u64 + 9996)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10000, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a10 as u32), |j| (((cx.fp as u64 + 10000)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 10004, 280);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a11 as u32), |j| (((cx.fp as u64 + 10004)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 18944, 280);
	cpy(at((cx.fp as u64 + 18944), iota(0), 280), at((cx.fp as u64 + 9728), iota(0), 280), &v0, 280);
	return ;
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1120802d6257a8ab(cx: Cx) {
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
	i5283d61c2f64e206(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i119d1533d880df17(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v17: u32;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v99: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v262: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	v2 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v26 = (l64(a1)[first(&v2)] as u64);
	v28 = eq64(a1, splat64(v26 as u64));
	v29 = bic_r(v2, v28);
	v30 = any(&v29);
	if v30 {
		v32 = fla(cx.fp as u64 + 256, 480);
		cpy(at((cx.fp as u64 + 256), iota(0), 480), l64(a1), &v2, 480);
		(v37, v38, v39) = (v2, splat(0u32 as u32), v6);
		'l3: loop {
			v40 = any(&v37);
			if v40 {
				v42 = ld_u32(((cx.fp as u64 + 256)) as *const u8, iota(0), 480);
				v44 = clt_r(v38, v42);
				v45 = and_r(v37, v44);
				v46 = any(&v45);
				if v46 {
					v49 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, splat64(a0 as u64), v32, v38);
					v50 = add64(v32, splat64(16u64 as u64));
					v51 = cat_w(v38, R([vdupq_n_u32(0); 1]));
					v52 = mul64(v51, splat64(4u64 as u64));
					v54 = lda_u32(add64(v50, v52), v45);
					v55 = add_r(v49, splat(0u32 as u32));
					{ let i = words1(v55); stj_u32(v45, v54, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					(v61, v62) = (v45, splat(0u32 as u32));
					'l8: loop {
						'b13: {
							v63 = any(&v61);
							if v63 {
								v74 = clt_r(v62, v54);
								v75 = and_r(v61, v74);
								v76 = any(&v75);
								if v76 {
									v81 = add64(add64(splat64(a0 as u64), cat_w(v49, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
									v84 = add64(v81, cat_w(mul_r(splat(2u32 as u32), v62), R([vdupq_n_u32(0); 1])));
									v85 = add64(v32, splat64(56u64 as u64));
									v87 = add64(v85, mul64(v51, splat64(32u64 as u64)));
									v91 = lda_u32(add64(v87, mul64(cat_w(v62, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
									sta_u16(v84, v75, and_r(v91, splat(0xffff)));
									v94 = bic_r(v75, v39);
									v95 = any(&v94);
									if v95 {
										v99 = bsl_r(v94, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v94, v99);
										continue 'l8;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						'b20: {
							v65 = bic_r(v45, v39);
							v66 = fla(cx.fp as u64 + 260, 480);
							v67 = ld_u32(((cx.fp as u64 + 260)) as *const u8, iota(0), 480);
							v69 = cge_r(v38, v67);
							v70 = and_r(v65, v69);
							v71 = any(&v70);
							if v71 {
								'b21: {
									v104 = lda_u32(add64(add64(v32, splat64(36u64 as u64)), v52), v70);
									v107 = cne_r(and_r(v104, splat(2u32 as u32)), splat(0u32 as u32));
									v108 = and_r(v70, v107);
									v109 = bic_r(v70, v107);
									v110 = any(&v108);
									if v110 {
										v119 = fla(cx.fp as u64 + 476, 480);
										v120 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
										v123 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v120, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
										v126 = v123;
										break 'b21;
									} else {
										v126 = splat(v17 as u32);
										break 'b21;
									}
								}
								v127 = bsl_r(v109, splat(0u32 as u32), v126);
								v130 = cne_r(and_r(v104, splat(4u32 as u32)), splat(0u32 as u32));
								v131 = and_r(v70, v130);
								v132 = bic_r(v70, v130);
								v133 = fla(cx.fp as u64 + 476, 480);
								v134 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
								v135 = bsl_r(v132, splat(0u32 as u32), v134);
								v136 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
								v138 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v70, a2, 1u32, mul_r(splat(4u32 as u32), v136), 8u32);
								v140 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v70, a2, 1u32, mul_r(splat(8u32 as u32), v127), 8u32);
								v141 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v70, a2, 1u32, v135, 8u32);
								v142 = ceq_r(v138, splat(4294967295u32 as u32));
								v144 = orr_r(v142, ceq_r(v140, splat(4294967295u32 as u32)));
								v147 = orr_r(v144, ceq_r(v141, splat(4294967295u32 as u32)));
								v148 = and_r(v70, v147);
								v149 = orr_r(v39, v148);
								v150 = bic_r(v70, v149);
								v151 = any(&v150);
								if v151 {
									v153 = add_r(v49, splat(4u32 as u32));
									{ let i = words1(v153); stj_u32(v150, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v157 = add_r(v49, splat(40u32 as u32));
									v158 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v150, a0, v157, v138, v158, 4u32);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v150, a0, add_r(v49, splat(56u32 as u32)), v140, v127, 8u32);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v150, a0, add_r(v49, splat(72u32 as u32)), v141, v135, 1u32);
									(v113, v114) = (v150, v149);
									break 'b20;
								} else {
									(v113, v114) = (v6, v149);
									break 'b20;
								}
							} else {
								(v113, v114) = (v6, v39);
								break 'b20;
							}
						}
						'b28: {
							v115 = bic_r(v65, v113);
							v116 = bic_r(v115, v114);
							v117 = any(&v116);
							if v117 {
								'b29: {
									v166 = ceq_r(v54, splat(1u32 as u32));
									v167 = v166;
									v168 = and_r(v116, v167);
									v169 = fla(cx.fp as u64 + 472, 480);
									v170 = ld_u32(((cx.fp as u64 + 472)) as *const u8, iota(0), 480);
									v171 = add_r(v170, splat(32u32 as u32));
									v174 = ld_u32(base_on(&v168, 0u64.wrapping_add((a0 as u64))), ix_on(v168, v171), 1);
									v176 = and_r(v166, ceq_r(v174, splat(1u32 as u32)));
									v177 = v176;
									v178 = and_r(v116, v177);
									v179 = ld_u32(((cx.fp as u64 + 472)) as *const u8, iota(0), 480);
									v183 = ld_u16(base_on(&v178, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v178, v179), 1);
									v184 = v183;
									v185 = add64(v32, splat64(56u64 as u64));
									v189 = lda_u32(add64(add64(v185, mul64(v51, splat64(32u64 as u64))), splat64(0u64 as u64)), v178);
									v192 = and_r(v176, ceq_r(v184, v189));
									v193 = and_r(v116, v192);
									v194 = any(&v193);
									if v194 {
										v201 = add_r(v49, splat(4u32 as u32));
										{ let i = words1(v201); stj_u32(v193, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v205 = orr_r(v113, v193);
										v208 = v205;
										break 'b29;
									} else {
										v208 = v113;
										break 'b29;
									}
								}
								v209 = bic_r(v116, v208);
								v210 = bic_r(v209, v114);
								v211 = any(&v210);
								if v211 {
									v213 = fla(cx.fp as u64 + 484, 480);
									v214 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 480);
									v217 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v210, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v214, splat(1u32 as u32))), 8u32);
									v218 = fla(cx.fp as u64 + 476, 480);
									v219 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
									v221 = cgt_r(v219, splat(1u32 as u32));
									v222 = and_r(v210, v221);
									v223 = bic_r(v210, v221);
									v224 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
									v227 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v210, a2, 1u32, mul_r(splat(8u32 as u32), bsl_r(v223, splat(1u32 as u32), v224)), 8u32);
									v228 = ceq_r(v217, splat(4294967295u32 as u32));
									v231 = orr_r(v228, ceq_r(v227, splat(4294967295u32 as u32)));
									v232 = and_r(v210, v231);
									v233 = orr_r(v114, v232);
									v234 = bic_r(v210, v208);
									v235 = bic_r(v234, v233);
									v236 = any(&v235);
									if v236 {
										v239 = add_r(v49, splat(24u32 as u32));
										v241 = add64(splat64(a0 as u64), cat_w(v239, R([vdupq_n_u32(0); 1])));
										v242 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 480);
										{ let i = words1(v239); stj_u64(v235, cat_w(sub_r(v242, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v246 = add_r(v49, splat(32u32 as u32));
										v247 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 480);
										ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v235, a0, v246, v217, add_r(v247, splat(1u32 as u32)), 4u32);
										v250 = add_r(v49, splat(40u32 as u32));
										v251 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
										ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v235, a0, v250, v227, v251, 4u32);
										v253 = add_r(v49, splat(48u32 as u32));
										v254 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
										v256 = add_r(v227, mul_r(splat(4u32 as u32), v254));
										v257 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
										ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v235, a0, v253, v256, v257, 4u32);
										v197 = v233;
										break 'b28;
									} else {
										v197 = v233;
										break 'b28;
									}
								} else {
									v197 = v114;
									break 'b28;
								}
							} else {
								v197 = v114;
								break 'b28;
							}
						}
						v198 = bic_r(v45, v197);
						v199 = any(&v198);
						if v199 {
							v262 = bsl_r(v198, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39) = (v198, v262, v197);
							continue 'l3;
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
	} else {
		ief079122267fb23e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, v26, a2);
		return ;
	}
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11a3596de1a4a5ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11b13b671e030475(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = i048483d76f590b06(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = i048483d76f590b06(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = i048483d76f590b06(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<1, 2>(cat_w(v88, R([vdupq_n_u32(0); 1]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i5a84556780539c28(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11d88944befdde9f(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u64;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v114: u32;
	let mut v118: u64;
	let mut v121: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v155: R<1>;
	let mut v152: u32;
	let mut v153: bool;
	let mut v146: u32;
	let mut v147: bool;
	let mut v156: bool;
	let mut v164: R<1>;
	let mut v160: u32;
	let mut v162: R<1>;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v187: u32;
	let mut v189: u32;
	let mut v172: u32;
	let mut v166: i32;
	let mut v168: R<1>;
	let mut v194: u32;
	let mut v197: u32;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v208: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v625: u64;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v629: u64;
	let mut v630: u32;
	let mut v631: i64;
	let mut v635: i64;
	let mut v633: i64;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: u64;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v637: u64;
	let mut v639: u32;
	let mut v642: u64;
	let mut v645: u64;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: u32;
	let mut v260: bool;
	let mut v262: R<2>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v265: R<2>;
	let mut v305: R<1>;
	let mut v306: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: u32;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: u32;
	let mut v283: R<1>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v292: R<2>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v328: R<2>;
	let mut v329: R<1>;
	let mut v425: u32;
	let mut v432: u32;
	let mut v427: u32;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v351: R<1>;
	let mut v352: u32;
	let mut v480: u32;
	let mut v442: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: u32;
	let mut v481: bool;
	let mut v447: bool;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v406: u32;
	let mut v381: R<2>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v390: R<2>;
	let mut v394: u32;
	let mut v483: R<2>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v397: u32;
	let mut v398: u32;
	let mut v489: R<1>;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v449: R<1>;
	let mut v450: u32;
	let mut v401: u64;
	let mut v402: u32;
	let mut v404: u32;
	let mut v491: u32;
	let mut v498: u32;
	let mut v493: u32;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v475: R<1>;
	let mut v417: u32;
	let mut v499: u32;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v543: R<1>;
	let mut v545: R<2>;
	let mut v546: u64;
	let mut v547: u32;
	let mut v548: R<2>;
	let mut v553: R<1>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<1>;
	let mut v562: R<1>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v571: R<1>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v580: R<1>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<1>;
	let mut v589: R<1>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<1>;
	let mut v598: R<1>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<1>;
	let mut v607: R<1>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<1>;
	let mut v508: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v616: R<2>;
	let mut v617: R<1>;
	let mut v618: u32;
	let mut v619: u32;
	let mut v620: u32;
	let mut v513: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v515: R<1>;
	let mut v516: u32;
	let mut v535: R<1>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = (cx.tg as u64 + 0);
		v59 = 0u32;
		v67 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v73 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v77 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v73 >= v77)) {
				return;
			} else {
				v82 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v87 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v82 >= v87)) {
					return;
				} else {
					v91 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v96 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v91 >= v96)) {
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
	v101 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v102 = iota(cx.lid0);
	v103 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v104 = (cx.fp as u64 + 16896);
	v105 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v107 = (cx.fp as u64 + 52736);
	{ let f = [(v107 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v105 as u64) as *mut u8, 176); }
	{ let f = [(v105 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v104 as u64) as *mut u8, 176); }
	v110 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v101);
	if ((v110 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v114 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v110);
			v118 = v17.wrapping_add((((v110.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v121 = v18.wrapping_add(((v110.wrapping_mul(v69) as u64)));
			v127 = ((v110.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v128 = v20.wrapping_add(v127);
			v129 = v21.wrapping_add(v127);
			v130 = v101.wrapping_sub(v114);
			v132 = ceq_r(v102, splat(0u32 as u32));
			v133 = any(&v132);
			if v133 {
				'b17: {
					v135 = v49.wrapping_add(0u64);
					v140 = (((v128.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v141 = (v130 >= v140);
					if v141 {
						v155 = splat(if v141 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v152 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v153 = (v152 != 0u32);
							if v153 {
								v164 = splat(if v153 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v160 = (((v129.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v162 = bsl_r(v132, splat(if ((v160 != 0u32)) { u32::MAX } else { 0 }), splat(if v153 { u32::MAX } else { 0 }));
								v164 = v162;
								break 'b24;
							}
						}
						v166 = (words1(and_r(v164, splat(1)))[first(&v132)] as i32);
						v168 = bsl_r(v132, splat(if ((v166 != 0)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
						v155 = v168;
						break 'b17;
					}
				}
				'b27: {
					v156 = (words1(v155)[first(&v132)] != 0);
					if v156 {
						v172 = 1u32;
						break 'b27;
					} else {
						v172 = 0u32;
						break 'b27;
					}
				}
				(((v135 as u64)) as *mut u32).write_unaligned(v172);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v146 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v147 = (v146 != 0u32);
		if v147 {
			return;
		} else {
			'b28: {
				v176 = (cx.fp as u64 + 29184);
				{ let f = [(v121 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v176 as u64) as *mut u8, 24); }
				v179 = (((v118.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v179);
				v182 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v182);
				v184 = (((v176 as u64)) as *const u64).read_unaligned();
				v185 = (v184 as u32);
				v187 = (((v180.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v189 = (((v180.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v187 < v189)) {
					v194 = v187;
					break 'b28;
				} else {
					v194 = v189;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v194)) {
					(v197, v198, v199, v200) = (0u32, 4294967295u32, 0u32, 0u32);
					'l31: loop {
						'b37: {
							v201 = add_r(splat(v197 as u32), v102);
							v202 = clt_r(v201, splat(v194 as u32));
							v203 = v202;
							v204 = any(&v203);
							if v204 {
								v218 = (((v180.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v219 = mul_r(splat(4u32 as u32), v201);
								v224 = ld_u32((0u64.wrapping_add((v218 as u64)).wrapping_add((v180 as u64))) as *const u8, ix_on(v203, v219), 1);
								v226 = bsl_r(v203, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v224.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v202);
								v229 = v226;
								break 'b37;
							} else {
								v229 = v202;
								break 'b37;
							}
						}
						'b43: {
							v230 = v229;
							v231 = any(&v230);
							if v231 {
								v233 = (cx.fp as u64 + 29196);
								v234 = (((v233 as u64)) as *const u32).read_unaligned();
								v235 = fla(cx.fp as u64 + 32256, 12);
								v236 = ife98960f9aaf08dd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v230, splat64(v104 as u64), v185, v180, v201, v234, v235);
								v237 = bsl_r(v230, v236, splat(if false { u32::MAX } else { 0 }));
								v238 = (cx.fp as u64 + 29200);
								v239 = (((v238 as u64)) as *const u32).read_unaligned();
								v240 = fla(cx.fp as u64 + 32768, 12);
								v241 = ife98960f9aaf08dd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v230, splat64(v104 as u64), v185, v180, v201, v239, v240);
								v243 = bsl_r(v230, and_r(v241, v237), splat(if false { u32::MAX } else { 0 }));
								v244 = (cx.fp as u64 + 29204);
								v245 = (((v244 as u64)) as *const u32).read_unaligned();
								v246 = fla(cx.fp as u64 + 33280, 12);
								v247 = ife98960f9aaf08dd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v230, splat64(v104 as u64), v185, v180, v201, v245, v246);
								v249 = bsl_r(v230, and_r(v247, v243), splat(if false { u32::MAX } else { 0 }));
								v252 = v249;
								break 'b43;
							} else {
								v252 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v253 = fla(cx.fp as u64 + 34304, 8);
							v254 = v252;
							v255 = bic_r(v15, v254);
							v256 = bsl_r(v255, splat(0u32 as u32), splat(1u32 as u32));
							v257 = and_r(v102, splat(15));
							v258 = R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32(-4))));
							v259 = v103.checked_div(16u32).unwrap_or(0);
							v260 = (v259 <= 1u32);
							if v260 {
								v262 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v267, v268) = (v256, 1u32);
								'l46: loop {
									v269 = { let v = words1(v267); let l = words1(splat(v268 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v270 = iota(cx.lid0 % 32);
									v272 = cge_r(v270, splat(v268 as u32));
									v273 = bic_r(v15, v272);
									v274 = bsl_r(v273, v267, v269);
									v276 = cge_r(v257, splat(v268 as u32));
									v278 = bsl_r(v276, add_r(v267, v274), v267);
									v279 = v268.wrapping_shl(1u32 as u32);
									if ((v279 < 16u32)) {
										(v267, v268) = (v278, v279);
										continue 'l46;
									} else {
										v283 = { let v = words1(v278); let l = words1(splat(15u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v283; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
										v285 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v278, v256), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v288 = fla(cx.fp as u64 + 37636, 8);
										v289 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
										v290 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v290 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v292 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										break 'b52;
									}
								}
							} else {
								v265 = fla(cx.fp as u64 + 37888, 4);
								(v305, v306) = (v256, 1u32);
								'l47: loop {
									v307 = { let v = words1(v305); let l = words1(splat(v306 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v308 = iota(cx.lid0 % 32);
									v310 = cge_r(v308, splat(v306 as u32));
									v311 = bic_r(v15, v310);
									v312 = bsl_r(v311, v305, v307);
									v314 = cge_r(v257, splat(v306 as u32));
									v316 = bsl_r(v314, add_r(v305, v312), v305);
									v317 = v306.wrapping_shl(1u32 as u32);
									if ((v317 < 16u32)) {
										(v305, v306) = (v316, v317);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<1> = v316; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
											v323 = ceq_r(v257, splat(15u32 as u32));
											v324 = any(&v323);
											if v324 {
												v328 = add64(splat64(v49 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v329 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(v258); stj_u32(v323, v329, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v259 <= 16u32)) {
												v337 = clt_r(v257, splat(v259 as u32));
												v338 = bic_r(v15, v337);
												v342 = ld_u32(base_on(&v337, 0u64.wrapping_add((v49 as u64))), ix_on(v337, v257), 4);
												v343 = bsl_r(v338, splat(0u32 as u32), v342);
												(v351, v352) = (v343, 1u32);
												'l66: loop {
													v353 = { let v = words1(v351); let l = words1(splat(v352 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v355 = cge_r(v308, splat(v352 as u32));
													v356 = bic_r(v15, v355);
													v357 = bsl_r(v356, v351, v353);
													v359 = cge_r(v257, splat(v352 as u32));
													v361 = bsl_r(v359, add_r(v351, v357), v351);
													v362 = v352.wrapping_shl(1u32 as u32);
													if ((v362 < 16u32)) {
														(v351, v352) = (v361, v362);
														continue 'l66;
													} else {
														v366 = fla(cx.fp as u64 + 37632, 8);
														v367 = sub_r(v361, v343);
														v369 = { let v = words1(v367); let l = words1(and_r(v258, splat(15u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v370 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v369, v370), v256), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v374 = fla(cx.fp as u64 + 37636, 8);
														v375 = { let v = words1(v361); let l = words1(splat(15u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v375, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v133 {
														'b83: {
															if v133 {
																if ((0u32 < v259)) {
																	(v397, v398) = (0u32, 0u32);
																	'l88: loop {
																		v401 = v49.wrapping_add((((v397 as u64)).wrapping_mul(4u64)));
																		v402 = (((v401 as u64)) as *const u32).read_unaligned();
																		(((v401 as u64)) as *mut u32).write_unaligned(v398);
																		v404 = v398.wrapping_add(v402);
																		if v133 {
																			v417 = v397.wrapping_add(1u32);
																			if v133 {
																				if ((v417 < v259)) {
																					(v397, v398) = (v417, v404);
																					continue 'l88;
																				} else {
																					v406 = v404;
																					break 'b83;
																				}
																			} else {
																				v406 = v404;
																				break 'b83;
																			}
																		} else {
																			v406 = v404;
																			break 'b83;
																		}
																	}
																} else {
																	v406 = 0u32;
																	break 'b83;
																}
															} else {
																v406 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v259 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v406);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v381 = fla(cx.fp as u64 + 37632, 8);
												v385 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v258, 4);
												v386 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v385, v386), v256), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v390 = fla(cx.fp as u64 + 37636, 8);
												v394 = (((v49.wrapping_add((((v259 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v394 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b80;
											}
										}
										v347 = fla(cx.fp as u64 + 37632, 8);
										v348 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v295 = fla(cx.fp as u64 + 38912, 8);
							v296 = fla(cx.fp as u64 + 34560, 8);
							cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 38912), iota(0), 8), &v15, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 34560), iota(0), 8), &v15, 8);
							v301 = and_r(v229, ceq_r(v252, R([vdupq_n_u32(0); 1])));
							v302 = bic_r(v15, v301);
							v303 = bsl_r(v302, splat(4294967295u32 as u32), v201);
							if v260 {
								v425 = { let v = words1(v303); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v432 = v425;
								break 'b58;
							} else {
								'b65: {
									v427 = { let v = words1(v303); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v429 = ceq_r(v257, splat(0u32 as u32));
									v430 = any(&v429);
									if v430 {
										{ let i = words1(v258); stj_u32(v429, splat(v427 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v442 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v445, v446) = (v15, v257);
								'l70: loop {
									'b87: {
										v447 = any(&v445);
										if v447 {
											v454 = clt_r(v446, splat(v259 as u32));
											v455 = and_r(v445, v454);
											v456 = any(&v455);
											if v456 {
												v461 = add64(splat64(v49 as u64), mul64(cat_w(v446, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v462 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v455, v446), 4);
												v463 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												v465 = clt_r(v462, v463);
												v466 = and_r(v455, v465);
												v467 = bic_r(v455, v465);
												v468 = ld_u32(base_on(&v466, 0u64.wrapping_add((v49 as u64))), ix_on(v466, v446), 4);
												v469 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v455, bsl_r(v467, v469, v468), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v456 {
													v475 = bsl_r(v455, add_r(v446, splat(16u32 as u32)), v446);
													(v445, v446) = (v455, v475);
													continue 'l70;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v449 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v450 = { let v = words1(v449); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v432 = v450;
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v432 < v198)) {
								v480 = v432;
								break 'b69;
							} else {
								v480 = v198;
								break 'b69;
							}
						}
						'b84: {
							v481 = any(&v254);
							if v481 {
								v483 = fla(cx.fp as u64 + 33288, 12);
								v484 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v485 = R(core::array::from_fn(|r| vshlq_u32(v484.0[r], vdupq_n_s32(-3))));
								v488 = v485;
								break 'b84;
							} else {
								v488 = splat(v59 as u32);
								break 'b84;
							}
						}
						'b95: {
							v489 = bsl_r(v255, splat(0u32 as u32), v488);
							if v260 {
								v491 = { let v = words1(v489); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v498 = v491;
								break 'b95;
							} else {
								'b102: {
									v493 = { let v = words1(v489); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v495 = ceq_r(v257, splat(0u32 as u32));
									v496 = any(&v495);
									if v496 {
										{ let i = words1(v258); stj_u32(v495, splat(v493 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v508 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(16 * r), v.0[r]); } }
								(v511, v512) = (v15, v257);
								'l106: loop {
									'b113: {
										v513 = any(&v511);
										if v513 {
											v520 = clt_r(v512, splat(v259 as u32));
											v521 = and_r(v511, v520);
											v522 = any(&v521);
											if v522 {
												v528 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v521, v512), 4);
												v529 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v521, add_r(v529, v528), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v522 {
													v535 = bsl_r(v521, add_r(v512, splat(16u32 as u32)), v512);
													(v511, v512) = (v521, v535);
													continue 'l106;
												} else {
													break 'b113;
												}
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									}
									v515 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(16 * r))));
									v516 = { let v = words1(v515); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v498 = v516;
									break 'b95;
								}
							}
						}
						'b105: {
							v499 = v199.wrapping_add(v498);
							if v481 {
								v538 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v540 = mul_r(splat(8u32 as u32), add_r(splat(v200 as u32), v538));
								v543 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v540, splat(0u32 as u32))));
								v545 = add64(splat64(v183 as u64), cat_w(v543, R([vdupq_n_u32(0); 1])));
								v546 = (cx.fp as u64 + 29192);
								v547 = (((v546 as u64)) as *const u32).read_unaligned();
								v548 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v254, v180, v201, v547);
								{ let i = words1(v543); stj_u64(v254, v548, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v553 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v540, splat(1u32 as u32))));
								v555 = add64(splat64(v183 as u64), cat_w(v553, R([vdupq_n_u32(0); 1])));
								v556 = fla(cx.fp as u64 + 32256, 12);
								v557 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words1(v553); stj_u64(v254, cat_w(v557, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v562 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v540, splat(2u32 as u32))));
								v564 = add64(splat64(v183 as u64), cat_w(v562, R([vdupq_n_u32(0); 1])));
								v565 = fla(cx.fp as u64 + 32768, 12);
								v566 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words1(v562); stj_u64(v254, cat_w(v566, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v571 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v540, splat(3u32 as u32))));
								v573 = add64(splat64(v183 as u64), cat_w(v571, R([vdupq_n_u32(0); 1])));
								v574 = fla(cx.fp as u64 + 33280, 12);
								v575 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words1(v571); stj_u64(v254, cat_w(v575, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v580 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v540, splat(4u32 as u32))));
								v582 = add64(splat64(v183 as u64), cat_w(v580, R([vdupq_n_u32(0); 1])));
								v583 = fla(cx.fp as u64 + 32260, 12);
								v584 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words1(v580); stj_u64(v254, cat_w(v584, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v589 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v540, splat(5u32 as u32))));
								v591 = add64(splat64(v183 as u64), cat_w(v589, R([vdupq_n_u32(0); 1])));
								v592 = fla(cx.fp as u64 + 32264, 12);
								v593 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words1(v589); stj_u64(v254, cat_w(v593, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v598 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v540, splat(6u32 as u32))));
								v600 = add64(splat64(v183 as u64), cat_w(v598, R([vdupq_n_u32(0); 1])));
								v601 = fla(cx.fp as u64 + 32772, 12);
								v602 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words1(v598); stj_u64(v254, cat_w(v602, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v607 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v540, splat(7u32 as u32))));
								v609 = add64(splat64(v183 as u64), cat_w(v607, R([vdupq_n_u32(0); 1])));
								v610 = fla(cx.fp as u64 + 32776, 12);
								v611 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words1(v607); stj_u64(v254, cat_w(v611, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v616 = fla(cx.fp as u64 + 34308, 8);
						v617 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v618 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v619 = v200.wrapping_add(v618);
						v620 = v197.wrapping_add(v103);
						if ((v620 < v194)) {
							(v197, v198, v199, v200) = (v620, v480, v499, v619);
							continue 'l31;
						} else {
							(v206, v207, v208) = (v480, v619, v499);
							break 'b32;
						}
					}
				} else {
					(v206, v207, v208) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v211 = cne_r(v102, splat(0u32 as u32));
			v212 = bic_r(v15, v211);
			v213 = any(&v212);
			if v213 {
				'b42: {
					v625 = v183.wrapping_add(336u64);
					if ((v206 != 4294967295u32)) {
						v629 = (cx.fp as u64 + 29192);
						v630 = (((v629 as u64)) as *const u32).read_unaligned();
						v631 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v212, v180, v206, v630);
						v635 = v631;
						break 'b42;
					} else {
						v633 = (9223372036854775808u64 as i64);
						v635 = v633;
						break 'b42;
					}
				}
				(((v625 as u64)) as *mut i64).write_unaligned(v635);
				v637 = v183.wrapping_add(320u64);
				v639 = 32u32.wrapping_add(64u32.wrapping_mul(v207));
				(((v637 as u64)) as *mut u64).write_unaligned(((v639 as u64)));
				v642 = v183.wrapping_add(328u64);
				(((v642 as u64)) as *mut u64).write_unaligned(((v207 as u64)));
				v645 = v183.wrapping_add(344u64);
				(((v645 as u64)) as *mut u64).write_unaligned(((v208 as u64)));
				(((v129.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v639);
				return;
			} else {
				return;
			}
		}
	}
}

/// `po_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11ed4530ec4c06dd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: R<2>) -> R<1> {
	let mut v7: R<1>;
	let mut v17: R<1>;
	let mut v34: bool;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v85: u32;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v91: R<1>;
	let mut v97: bool;
	let mut v116: bool;
	let mut v99: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v137: bool;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v155: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v678: u32;
	let mut v679: R<1>;
	let mut v676: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v680: u64;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v308: R<1>;
	let mut v693: R<2>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v290: R<1>;
	let mut v329: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: u64;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v331: R<1>;
	let mut v702: u32;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v381: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<2>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v258: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v372: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v630: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v586: R<1>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<2>;
	let mut v655: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: u64;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: u64;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v665: R<2>;
	let mut v667: R<1>;
	let mut v473: R<2>;
	let mut v477: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v492: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v508: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v522: R<1>;
	let mut v562: R<1>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v559: R<1>;
	let mut v533: R<1>;
	let mut v560: R<1>;
	'b5: {
		v7 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v34 = false;
		v35 = (l64(a0)[first(&v7)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v7, v37);
		v39 = (l64(a1)[first(&v7)] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v7, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a4)[first(&v7)] as u64);
		v46 = eq64(a4, splat64(v44 as u64));
		v47 = bic_r(v7, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a5)[first(&v7)] as u64);
		v51 = eq64(a5, splat64(v49 as u64));
		v52 = bic_r(v7, v51);
		v53 = orr_r(v48, v52);
		v54 = (l64(a6)[first(&v7)] as u64);
		v56 = eq64(a6, splat64(v54 as u64));
		v57 = bic_r(v7, v56);
		v58 = orr_r(v53, v57);
		v59 = (l64(a8)[first(&v7)] as u64);
		v61 = eq64(a8, splat64(v59 as u64));
		v62 = bic_r(v7, v61);
		v63 = orr_r(v58, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v67 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
				v68 = add64(a1, splat64(52u64 as u64));
				v69 = lda_u32(v68, v7);
				v71 = ceq_r(v69, splat(64u32 as u32));
				v72 = bic_r(v7, v71);
				v73 = lda_u32(v68, v72);
				v77 = bsl_w(v72, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v73, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
				if a7 {
					v85 = 0u32;
					'l6: loop {
						sta_u8(add64(a6, cat_w(add_r(add_r(v67, splat(88u32 as u32)), splat(v85 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
						v91 = add_r(v67, splat(152u32 as u32));
						sta_u32(add64(a6, cat_w(add_r(v91, splat(4u32.wrapping_mul(v85) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
						v97 = any(&v7);
						if v97 {
							v99 = v85.wrapping_add(1u32);
							if v97 {
								if ((v99 < 64u32)) {
									v85 = v99;
									continue 'l6;
								} else {
									(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
									break 'b7;
								}
							} else {
								(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
								break 'b7;
							}
						} else {
							(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b7;
						}
					}
				} else {
					(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v7, a2, v17, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b7;
				}
			}
			'l7: loop {
				'b16: {
					v116 = any(&v107);
					if v116 {
						v122 = ne64(v108, v77);
						v123 = and_r(v107, v122);
						v124 = any(&v123);
						if v124 {
							(v129, v130, v131, v132, v133, v134, v135, v136) = (v123, splat(0u32 as u32), v108, v109, v110, v111, v112, splat(if false { u32::MAX } else { 0 }));
							'l19: loop {
								'b28: {
									v137 = any(&v129);
									if v137 {
										v148 = lda_u32(v68, v129);
										v150 = clt_r(v130, v148);
										v151 = and_r(v129, v150);
										v152 = any(&v151);
										if v152 {
											'b39: {
												v155 = cat_w(v130, R([vdupq_n_u32(0); 1]));
												v159 = ne64(and_r(shrv64(v131, and_r(lo::<1, 2>(v155), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
												v160 = and_r(v151, v159);
												v161 = bic_r(v151, v160);
												v162 = bic_r(v161, v132);
												v163 = any(&v162);
												if v163 {
													'b45: {
														v166 = fla(cx.fp as u64 + 13056, 4);
														v167 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v162, a0, a1, v130, v131, v166);
														v168 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(16 * r))));
														v169 = ceq_r(v168, splat(0u32 as u32));
														v170 = v169;
														v171 = bic_r(v162, v170);
														v172 = any(&v171);
														if v172 {
															v184 = i55d0110974efa630(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v171, a0, a1, v130, v131);
															v186 = bsl_r(v171, ceq_r(v184, R([vdupq_n_u32(0); 1])), v169);
															v189 = v186;
															break 'b45;
														} else {
															v189 = v169;
															break 'b45;
														}
													}
													v190 = v189;
													v191 = and_r(v162, v190);
													v192 = orr_r(v160, v191);
													v193 = bic_r(v162, v192);
													v194 = bic_r(v193, v132);
													v195 = any(&v194);
													if v195 {
														'b63: {
															v197 = fla(cx.fp as u64 + 13312, 48);
															v198 = fla(cx.fp as u64 + 14848, 48);
															v199 = (l64(a0)[first(&v194)] as u64);
															v201 = eq64(a0, splat64(v199 as u64));
															v202 = bic_r(v194, v201);
															v203 = (l64(a1)[first(&v194)] as u64);
															v205 = eq64(a1, splat64(v203 as u64));
															v206 = bic_r(v194, v205);
															v207 = orr_r(v202, v206);
															v208 = any(&v207);
															if v208 {
																i8487a996847a1b2f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v194, a0, a1, v130, v131);
																v212 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v194, 48);
																break 'b63;
															} else {
																i0fccaa79ad2ae87e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v194, v199, v203, v130, v131);
																v216 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v194, 48);
																break 'b63;
															}
														}
														cpy(at((cx.fp as u64 + 13312), iota(0), 48), at((cx.fp as u64 + 14848), iota(0), 48), &v194, 48);
														v220 = fla(cx.fp as u64 + 13356, 48);
														v221 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
														v223 = ceq_r(v221, splat(0u32 as u32));
														v224 = and_r(v194, v223);
														v225 = bsl_r(v224, splat(if false { u32::MAX } else { 0 }), v133);
														v226 = orr_r(v132, v224);
														v227 = bic_r(v194, v192);
														v228 = bic_r(v227, v226);
														v229 = any(&v228);
														if v229 {
															'b81: {
																v231 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v228, v197, v134, v135);
																v232 = bsl_w(v228, v231, v134);
																v233 = fla(cx.fp as u64 + 13320, 48);
																v234 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 48);
																v235 = ge64(splat64(4294967295u64 as u64), v135);
																v238 = and_r(v235, ge64(splat64(4294967295u64 as u64), v234));
																v239 = and_r(v228, v238);
																v241 = shr64(mul64(v135, v234), (16u64 as u32) % 64);
																v242 = bic_r(v228, v192);
																v243 = bic_r(v242, v239);
																v244 = any(&v243);
																if v244 {
																	v248 = ge64(v135, v234);
																	v249 = bic_r(v243, v248);
																	v250 = bsl_w(v249, v234, v135);
																	v251 = bsl_w(v249, v135, v234);
																	v253 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v243, shr64(v250, (16u64 as u32) % 64), v251);
																	v254 = bsl_w(v243, v253, v241);
																	v257 = v254;
																	break 'b81;
																} else {
																	v257 = v241;
																	break 'b81;
																}
															}
															'b94: {
																v258 = bsl_w(v228, v257, v135);
																if a7 {
																	v263 = add64(a6, cat_w(add_r(add_r(v67, splat(88u32 as u32)), v130), R([vdupq_n_u32(0); 1])));
																	v264 = fla(cx.fp as u64 + 13352, 48);
																	v265 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
																	sta_u8(v263, v228, and_r(v265, splat(0xff)));
																	v268 = add_r(v67, splat(152u32 as u32));
																	v272 = add64(a6, cat_w(add_r(v268, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1])));
																	v273 = fla(cx.fp as u64 + 13336, 48);
																	v274 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	v276 = lt64(splat64(4294967295u64 as u64), v274);
																	v277 = bic_r(v228, v276);
																	v278 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	sta_u32(v272, v228, bsl_r(v277, (lo::<1, 2>(v278)), splat(4294967295u32 as u32)));
																	break 'b94;
																} else {
																	break 'b94;
																}
															}
															v286 = bsl_w(v228, orr_r(v131, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v155), splat(63)))), v131);
															v287 = bsl_r(v228, splat(if true { u32::MAX } else { 0 }), v136);
															(v175, v176, v177, v178, v179, v180) = (v226, v286, v225, v232, v258, v287);
															break 'b39;
														} else {
															(v175, v176, v177, v178, v179, v180) = (v226, v131, v225, v134, v135, v136);
															break 'b39;
														}
													} else {
														(v175, v176, v177, v178, v179, v180) = (v132, v131, v133, v134, v135, v136);
														break 'b39;
													}
												} else {
													(v175, v176, v177, v178, v179, v180) = (v132, v131, v133, v134, v135, v136);
													break 'b39;
												}
											}
											v181 = bic_r(v151, v175);
											v182 = any(&v181);
											if v182 {
												v290 = bsl_r(v181, add_r(v130, splat(1u32 as u32)), v130);
												(v129, v130, v131, v132, v133, v134, v135, v136) = (v181, v290, v176, v175, v177, v178, v179, v180);
												continue 'l19;
											} else {
												(v139, v140, v141, v142, v143, v144) = (v175, v180, v176, v177, v178, v179);
												break 'b28;
											}
										} else {
											(v139, v140, v141, v142, v143, v144) = (v132, v136, v131, v133, v134, v135);
											break 'b28;
										}
									} else {
										(v139, v140, v141, v142, v143, v144) = (v132, v136, v131, v133, v134, v135);
										break 'b28;
									}
								}
								'b42: {
									v145 = bic_r(v123, v139);
									v146 = any(&v145);
									if v146 {
										v293 = v140;
										v294 = and_r(v145, v293);
										v295 = bic_r(v145, v294);
										v296 = bic_r(v295, v139);
										v297 = any(&v296);
										if v297 {
											v310 = fla(cx.fp as u64 + 13056, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v312 = fla(cx.fp as u64 + 13064, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v314 = fla(cx.fp as u64 + 13072, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v316 = fla(cx.fp as u64 + 13080, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v318 = fla(cx.fp as u64 + 13088, 48);
											{ let i = words1(iota(0)); stj_u64(v296, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v320 = fla(cx.fp as u64 + 13096, 48);
											{ let i = words1(iota(0)); stj_u32(v296, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v322 = fla(cx.fp as u64 + 13100, 48);
											{ let i = words1(iota(0)); stj_u32(v296, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											(v326, v327, v328) = (v296, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											'l48: loop {
												'b60: {
													v329 = any(&v326);
													if v329 {
														v333 = lda_u32(v68, v326);
														v334 = clt_r(v327, v333);
														v337 = and_r(v334, ceq_r(v328, R([vdupq_n_u32(0); 1])));
														v338 = and_r(v326, v337);
														v339 = any(&v338);
														if v339 {
															'b71: {
																v345 = eq64(and_r(shrv64(v141, and_r(lo::<1, 2>(cat_w(v327, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v346 = v345;
																v347 = and_r(v338, v346);
																v348 = any(&v347);
																if v348 {
																	v351 = ibfda3fd9cd8cfe9f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v347, a0, a1, v327);
																	v352 = bsl_r(v347, v351, v345);
																	v355 = v352;
																	break 'b71;
																} else {
																	v355 = v345;
																	break 'b71;
																}
															}
															'b82: {
																v356 = v355;
																v357 = and_r(v338, v356);
																v358 = any(&v357);
																if v358 {
																	v360 = i55d0110974efa630(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v357, a0, a1, v327, v141);
																	v361 = bsl_r(v357, v360, v355);
																	v364 = v361;
																	break 'b82;
																} else {
																	v364 = v355;
																	break 'b82;
																}
															}
															v365 = v364;
															v366 = and_r(v338, v365);
															v367 = bsl_r(v366, splat(if true { u32::MAX } else { 0 }), v328);
															v368 = bic_r(v338, v139);
															v369 = any(&v368);
															if v369 {
																v372 = bsl_r(v368, add_r(v327, splat(1u32 as u32)), v327);
																(v326, v327, v328) = (v368, v372, v367);
																continue 'l48;
															} else {
																v331 = v367;
																break 'b60;
															}
														} else {
															v331 = v328;
															break 'b60;
														}
													} else {
														v331 = v328;
														break 'b60;
													}
												}
												(v375, v376, v377, v378, v379, v380) = (v296, splat(0u32 as u32), v139, v142, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
												'l66: loop {
													'b80: {
														v381 = any(&v375);
														if v381 {
															v391 = clt_r(v376, splat(64u32 as u32));
															v392 = and_r(v375, v391);
															v393 = any(&v392);
															if v393 {
																'b91: {
																	v397 = ceq_r(a3, splat(2u32 as u32));
																	v398 = and_r(v392, v397);
																	v399 = bic_r(v392, v397);
																	v401 = lda_u64(add64(a1, splat64(16u64 as u64)), v398);
																	v406 = lda_u8(add64(v401, cat_w(add_r(add_r(v67, splat(24u32 as u32)), v376), R([vdupq_n_u32(0); 1]))), v398);
																	v408 = bsl_r(v399, v376, v406);
																	v409 = lda_u32(v68, v392);
																	v410 = cge_r(v408, v409);
																	v415 = orr_r(v410, ne64(and_r(shrv64(v141, and_r(lo::<1, 2>(cat_w(v408, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																	v416 = v415;
																	v417 = bic_r(v392, v416);
																	v418 = any(&v417);
																	if v418 {
																		v421 = ibfda3fd9cd8cfe9f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v417, a0, a1, v408);
																		v423 = bsl_r(v417, ceq_r(v421, R([vdupq_n_u32(0); 1])), v415);
																		v426 = v423;
																		break 'b91;
																	} else {
																		v426 = v415;
																		break 'b91;
																	}
																}
																'b101: {
																	v427 = v426;
																	v428 = and_r(v392, v427);
																	v429 = bic_r(v392, v428);
																	v430 = bic_r(v429, v377);
																	v431 = any(&v430);
																	if v431 {
																		'b103: {
																			v433 = v331;
																			v434 = and_r(v430, v433);
																			v435 = any(&v434);
																			if v435 {
																				v445 = i55d0110974efa630(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v434, a0, a1, v408, v141);
																				v447 = bsl_r(v434, ceq_r(v445, R([vdupq_n_u32(0); 1])), v331);
																				v450 = v447;
																				break 'b103;
																			} else {
																				v450 = v331;
																				break 'b103;
																			}
																		}
																		v451 = v450;
																		v452 = and_r(v430, v451);
																		v453 = orr_r(v428, v452);
																		v454 = bic_r(v430, v453);
																		v455 = bic_r(v454, v377);
																		v456 = any(&v455);
																		if v456 {
																			'b113: {
																				v458 = fla(cx.fp as u64 + 15616, 48);
																				v459 = fla(cx.fp as u64 + 17152, 48);
																				v460 = (l64(a0)[first(&v455)] as u64);
																				v462 = eq64(a0, splat64(v460 as u64));
																				v463 = bic_r(v455, v462);
																				v464 = (l64(a1)[first(&v455)] as u64);
																				v466 = eq64(a1, splat64(v464 as u64));
																				v467 = bic_r(v455, v466);
																				v468 = orr_r(v463, v467);
																				v469 = any(&v468);
																				if v469 {
																					i8487a996847a1b2f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v455, a0, a1, v408, v141);
																					v473 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v455, 48);
																					break 'b113;
																				} else {
																					i0fccaa79ad2ae87e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v455, v460, v464, v408, v141);
																					v477 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v455, 48);
																					break 'b113;
																				}
																			}
																			cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 17152), iota(0), 48), &v455, 48);
																			v481 = fla(cx.fp as u64 + 15660, 48);
																			v482 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																			v484 = ceq_r(v482, splat(0u32 as u32));
																			v485 = and_r(v455, v484);
																			v486 = bsl_r(v485, splat(if false { u32::MAX } else { 0 }), v378);
																			v487 = orr_r(v377, v485);
																			v488 = bic_r(v455, v453);
																			v489 = bic_r(v488, v487);
																			v490 = any(&v489);
																			if v490 {
																				'b120: {
																					v492 = fla(cx.fp as u64 + 18688, 4);
																					v493 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v489, a0, a1, v408, v141, v492);
																					v494 = cne_r(v493, splat(0u32 as u32));
																					v495 = and_r(v494, splat(1));
																					v497 = ceq_r(v379, splat(4294967295u32 as u32));
																					v498 = bic_r(v489, v497);
																					v499 = any(&v498);
																					if v499 {
																						'b123: {
																							v503 = cne_r(a3, splat(1u32 as u32));
																							v504 = bic_r(v498, v503);
																							v505 = any(&v504);
																							if v505 {
																								'b128: {
																									v515 = and_r(v494, ceq_r(v380, R([vdupq_n_u32(0); 1])));
																									v516 = v515;
																									v517 = bic_r(v504, v516);
																									v518 = any(&v517);
																									if v518 {
																										'b129: {
																											v525 = ceq_r(v495, and_r(v380, splat(1)));
																											v526 = v525;
																											v527 = and_r(v517, v526);
																											v528 = any(&v527);
																											if v528 {
																												v535 = fla(cx.fp as u64 + 19968, 48);
																												cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v527, 48);
																												v537 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																												v538 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v527, v537, 65536u64);
																												v539 = fla(cx.fp as u64 + 19976, 48);
																												v540 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																												v541 = add64(v538, v540);
																												v543 = lt64(v541, v538);
																												v544 = bic_r(v527, v543);
																												v545 = bsl_w(v544, v541, splat64(18446744073709551615u64 as u64));
																												cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 13056), iota(0), 48), &v527, 48);
																												v547 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																												v548 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v527, v547, 65536u64);
																												v549 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																												v550 = add64(v548, v549);
																												v552 = lt64(v550, v548);
																												v553 = bic_r(v527, v552);
																												v556 = bsl_r(v527, lt64(v545, bsl_w(v553, v550, splat64(18446744073709551615u64 as u64))), v525);
																												v559 = v556;
																												break 'b129;
																											} else {
																												v559 = v525;
																												break 'b129;
																											}
																										}
																										v560 = bsl_r(v517, v559, v515);
																										v531 = v560;
																										break 'b128;
																									} else {
																										v531 = v515;
																										break 'b128;
																									}
																								}
																								v533 = bsl_r(v504, and_r(v531, splat(1)), splat((0i64 as i32) as u32));
																								v521 = v533;
																								break 'b123;
																							} else {
																								v521 = splat((0i64 as i32) as u32);
																								break 'b123;
																							}
																						}
																						v522 = bsl_r(v498, v521, splat((1i64 as i32) as u32));
																						v508 = v522;
																						break 'b120;
																					} else {
																						v508 = splat((1i64 as i32) as u32);
																						break 'b120;
																					}
																				}
																				v510 = cne_r(v508, R([vdupq_n_u32(0); 1]));
																				v511 = and_r(v489, v510);
																				v512 = any(&v511);
																				if v512 {
																					v562 = bsl_r(v511, v408, v379);
																					v563 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v563, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v565 = fla(cx.fp as u64 + 15624, 48);
																					v566 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v566, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v568 = fla(cx.fp as u64 + 15632, 48);
																					v569 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v569, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v571 = fla(cx.fp as u64 + 15640, 48);
																					v572 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v572, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v574 = fla(cx.fp as u64 + 15648, 48);
																					v575 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v511, v575, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v577 = fla(cx.fp as u64 + 15656, 48);
																					v578 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u32(v511, v578, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v580 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u32(v511, v580, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v582 = bsl_r(v511, v494, v380);
																					(v438, v439, v440, v441) = (v487, v486, v562, v582);
																					break 'b101;
																				} else {
																					(v438, v439, v440, v441) = (v487, v486, v379, v380);
																					break 'b101;
																				}
																			} else {
																				(v438, v439, v440, v441) = (v487, v486, v379, v380);
																				break 'b101;
																			}
																		} else {
																			(v438, v439, v440, v441) = (v377, v378, v379, v380);
																			break 'b101;
																		}
																	} else {
																		(v438, v439, v440, v441) = (v377, v378, v379, v380);
																		break 'b101;
																	}
																}
																v442 = bic_r(v392, v438);
																v443 = any(&v442);
																if v443 {
																	v586 = bsl_r(v442, add_r(v376, splat(1u32 as u32)), v376);
																	(v375, v376, v377, v378, v379, v380) = (v442, v586, v438, v439, v440, v441);
																	continue 'l66;
																} else {
																	(v383, v384, v385, v386) = (v438, v440, v439, v441);
																	break 'b80;
																}
															} else {
																(v383, v384, v385, v386) = (v377, v379, v378, v380);
																break 'b80;
															}
														} else {
															(v383, v384, v385, v386) = (v377, v379, v378, v380);
															break 'b80;
														}
													}
													v387 = bic_r(v296, v383);
													v388 = any(&v387);
													if v388 {
														v590 = ceq_r(v384, splat(4294967295u32 as u32));
														v591 = and_r(v387, v590);
														v592 = bsl_r(v591, splat(if false { u32::MAX } else { 0 }), v385);
														v593 = orr_r(v383, v591);
														v594 = bic_r(v387, v294);
														v595 = bic_r(v594, v593);
														v596 = any(&v595);
														if v596 {
															'b102: {
																v600 = ceq_r(v386, R([vdupq_n_u32(0); 1]));
																v601 = and_r(v595, v600);
																v603 = bsl_r(v601, add_r(v113, splat(1u32 as u32)), v113);
																v604 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v595, v310, v143, v144);
																v605 = bsl_w(v595, v604, v143);
																v606 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 48);
																v607 = ge64(splat64(4294967295u64 as u64), v144);
																v610 = and_r(v607, ge64(splat64(4294967295u64 as u64), v606));
																v611 = and_r(v595, v610);
																v613 = shr64(mul64(v144, v606), (16u64 as u32) % 64);
																v614 = bic_r(v595, v294);
																v615 = bic_r(v614, v611);
																v616 = any(&v615);
																if v616 {
																	v620 = ge64(v144, v606);
																	v621 = bic_r(v615, v620);
																	v622 = bsl_w(v621, v606, v144);
																	v623 = bsl_w(v621, v144, v606);
																	v625 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v615, shr64(v622, (16u64 as u32) % 64), v623);
																	v626 = bsl_w(v615, v625, v613);
																	v629 = v626;
																	break 'b102;
																} else {
																	v629 = v613;
																	break 'b102;
																}
															}
															'b110: {
																v630 = bsl_w(v595, v629, v144);
																if a7 {
																	v635 = add64(a6, cat_w(add_r(add_r(v67, splat(88u32 as u32)), v384), R([vdupq_n_u32(0); 1])));
																	v636 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
																	sta_u8(v635, v595, and_r(v636, splat(0xff)));
																	v639 = add_r(v67, splat(152u32 as u32));
																	v643 = add64(a6, cat_w(add_r(v639, mul_r(splat(4u32 as u32), v384)), R([vdupq_n_u32(0); 1])));
																	v644 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	v646 = lt64(splat64(4294967295u64 as u64), v644);
																	v647 = bic_r(v595, v646);
																	v648 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	sta_u32(v643, v595, bsl_r(v647, (lo::<1, 2>(v648)), splat(4294967295u32 as u32)));
																	v655 = add64(a6, cat_w(add_r(add_r(v67, splat(24u32 as u32)), v114), R([vdupq_n_u32(0); 1])));
																	sta_u8(v655, v595, and_r(v384, splat(0xff)));
																	break 'b110;
																} else {
																	break 'b110;
																}
															}
															v661 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v384, R([vdupq_n_u32(0); 1]))), splat(63)));
															v663 = bsl_w(v595, orr_r(v115, v661), v115);
															v665 = bsl_w(v595, orr_r(v141, v661), v141);
															v667 = bsl_r(v595, add_r(v114, splat(1u32 as u32)), v114);
															(v300, v301, v302, v303, v304, v305, v306, v307) = (v593, v665, v592, v605, v630, v603, v667, v663);
															break 'b42;
														} else {
															(v300, v301, v302, v303, v304, v305, v306, v307) = (v593, v141, v592, v143, v144, v113, v114, v115);
															break 'b42;
														}
													} else {
														(v300, v301, v302, v303, v304, v305, v306, v307) = (v383, v141, v385, v143, v144, v113, v114, v115);
														break 'b42;
													}
												}
											}
										} else {
											(v300, v301, v302, v303, v304, v305, v306, v307) = (v139, v141, v142, v143, v144, v113, v114, v115);
											break 'b42;
										}
									} else {
										(v300, v301, v302, v303, v304, v305, v306, v307) = (v139, v141, v142, v143, v144, v113, v114, v115);
										break 'b42;
									}
								}
								v308 = bic_r(v123, v300);
								(v107, v108, v109, v110, v111, v112, v113, v114, v115) = (v308, v301, v300, v302, v303, v304, v305, v306, v307);
								continue 'l7;
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v118 = bic_r(v7, v109);
				v119 = any(&v118);
				if v119 {
					'b31: {
						if a7 {
							if v119 {
								(v678, v679) = (0u32, v114);
								'l36: loop {
									'b49: {
										v680 = (v678 as u64);
										v684 = eq64(and_r(shr64(v115, (v680 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v685 = and_r(v118, v684);
										v686 = any(&v685);
										if v686 {
											v693 = add64(a6, cat_w(add_r(add_r(v67, splat(24u32 as u32)), v679), R([vdupq_n_u32(0); 1])));
											sta_u8(v693, v685, splat(((v678 as u8)) as u32));
											v697 = bsl_r(v685, add_r(v679, splat(1u32 as u32)), v679);
											v700 = v697;
											break 'b49;
										} else {
											v700 = v679;
											break 'b49;
										}
									}
									if v119 {
										v702 = v678.wrapping_add(1u32);
										if v119 {
											if ((v702 < 64u32)) {
												(v678, v679) = (v702, v700);
												continue 'l36;
											} else {
												break 'b31;
											}
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								}
							} else {
								break 'b31;
							}
						} else {
							break 'b31;
						}
					}
					sta_u64(a4, v118, v111);
					sta_u32(a5, v118, v113);
					sta_u32(a8, v118, v114);
					v676 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v110);
					v81 = v676;
					break 'b5;
				} else {
					v81 = v110;
					break 'b5;
				}
			}
		} else {
			v79 = i92f710609a56b7fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v35, v39, a2, a3, v44, v49, v54, a7, v59);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

