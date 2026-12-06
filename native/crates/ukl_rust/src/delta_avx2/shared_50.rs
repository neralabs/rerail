//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9f570c063394ef3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<1, 2>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words1(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words1(a7)[first(&v43) & 7] as u32);
					v45 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa3aeee8a9f7570b(cx: Cx) {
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
	i310dc5c64e2a58fc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa7b3198bb354ad7(cx: Cx) {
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
	icaad9500c8ecb18b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaab36161509a0af1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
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
				v38 = ie28e000b26e792db(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i26a799406461a8c6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i233c4be73b3041f8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `text_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaf0c50499a994f2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = i2a1592d8d0f6af4d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = i2a1592d8d0f6af4d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `wv_held_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab7490ee85dd7124(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a1)[first(&v3) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v24 = ceq_r(a4, splat(4294967295u32 as u32));
			v25 = and_r(v3, v24);
			v26 = bic_r(v3, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(6656), 368);
					v35 = lda_u32(add64(a1, splat64(320u64 as u64)), v26);
					v37 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v35));
					v39 = lda_u32(add64(a1, splat64(324u64 as u64)), v26);
					v42 = add_r(v37, mul_r(mul_r(splat(8u32 as u32), v39), a2));
					v43 = fla((cx.fp as u64).wrapping_add(18432), 368);
					v44 = (l64(a0)[first(&v26) & 7] as u64);
					v46 = eq64(a0, splat64(v44 as u64));
					v47 = bic_r(v26, v46);
					v48 = (l64(a1)[first(&v26) & 7] as u64);
					v50 = eq64(a1, splat64(v48 as u64));
					v51 = bic_r(v26, v50);
					v52 = orr_r(v47, v51);
					v53 = any(&v52);
					if v53 {
						i088d1631b48be12b(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v26, a0, a4, a1, v42, a3);
						v57 = fla((cx.fp as u64).wrapping_add(61440), 368);
						cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(61440), &v26, 368);
						break 'b8;
					} else {
						i23dbf216a8fe8133(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v26, v44, a4, v48, v42, a3);
						v61 = fla((cx.fp as u64).wrapping_add(61440), 368);
						cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(61440), &v26, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v26, 368);
				v65 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v26, v33);
				v66 = bsl_r(v26, v65, splat(4294967295u32 as u32));
				v31 = v66;
				break 'b5;
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i575930648d854c91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, v16, a2, a3, a4);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab7a5e3bae83f580(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v71: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v72: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<1>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(184u64 as u64));
			v20 = lda_u32(v19, v1);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v1, v22);
			v24 = bic_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((cx.fp as u64).wrapping_add(8192), 368);
					v32 = lda_u32(v19, v24);
					v33 = fla((cx.fp as u64).wrapping_add(39680), 368);
					v34 = fla((cx.fp as u64).wrapping_add(51456), 368);
					v35 = (l64(a0)[first(&v24) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v24, a0, v32);
						v43 = fla((cx.fp as u64).wrapping_add(93184), 368);
						cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v24, 368);
						break 'b8;
					} else {
						i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v24, v35, v32);
						v47 = fla((cx.fp as u64).wrapping_add(93184), 368);
						cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v24, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v24, 368);
				v51 = fla((cx.fp as u64).wrapping_add(39984), 368);
				{ let i = words1(iota(0)); stj_u32(v24, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v53 = fla((cx.fp as u64).wrapping_add(39960), 368);
				{ let i = words1(iota(0)); stj_u64(v24, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v55 = fla((cx.fp as u64).wrapping_add(39944), 368);
				{ let i = words1(iota(0)); stj_u64(v24, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v57 = fla((cx.fp as u64).wrapping_add(39952), 368);
				{ let i = words1(iota(0)); stj_u64(v24, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v59 = fla((cx.fp as u64).wrapping_add(63488), 368);
				cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v24, 368);
				v61 = fla((cx.fp as u64).wrapping_add(19968), 368);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v24, 368);
				cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v24, 368);
				v64 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v24, v31);
				(v66, v67, v68) = (v24, v64, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v69 = any(&v66);
						if v69 {
							v75 = cne_r(v67, splat(4294967295u32 as u32));
							v76 = and_r(v66, v75);
							v77 = any(&v76);
							if v77 {
								'b17: {
									v80 = lda_u32(v19, v76);
									v81 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v76, a0, v80, v67, splat(2u32 as u32));
									v82 = eq64(v81, a3);
									v83 = v82;
									v84 = and_r(v76, v83);
									v85 = any(&v84);
									if v85 {
										v88 = lda_u32(v19, v84);
										v89 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v84, a0, v88, v67, splat(3u32 as u32));
										v91 = bsl_r(v84, eq64(v89, a4), v82);
										v94 = v91;
										break 'b17;
									} else {
										v94 = v82;
										break 'b17;
									}
								}
								v95 = v94;
								v96 = and_r(v76, v95);
								v98 = bsl_r(v96, add_r(v68, splat(1u32 as u32)), v68);
								v99 = bic_r(v76, v23);
								v100 = any(&v99);
								if v100 {
									v102 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v99, v31);
									(v66, v67, v68) = (v99, v102, v98);
									continue 'l9;
								} else {
									v71 = v98;
									break 'b14;
								}
							} else {
								v71 = v68;
								break 'b14;
							}
						} else {
							v71 = v68;
							break 'b14;
						}
					}
					v72 = bsl_r(v24, v71, splat(0u32 as u32));
					v29 = v72;
					break 'b5;
				}
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i7dc88feb7b27530b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, a1, a2, a3, a4);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabd939ae2dccd8cf(cx: Cx) {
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
	icfbe05e76538e0f4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `named_blocks_named_blocks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac0ccec472a80e7b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v107: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v121: R<1>;
	let mut v146: R<1>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v159: u32;
	let mut v160: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: u64;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	let mut v252: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v254: u32;
	let mut v283: u32;
	v6 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(8704);
	v56 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, a29);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v81 = a29.wrapping_sub(v65);
			v83 = ceq_r(a30, splat(0u32 as u32));
			v84 = and_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v87 = a27.wrapping_add(0u64);
					v92 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v93 = (v81 >= v92);
					if v93 {
						v107 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v104 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v105 = (v104 != 0u32);
							if v105 {
								v120 = splat(if v105 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v116 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v118 = bsl_r(v84, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
								v120 = v118;
								break 'b13;
							}
						}
						v121 = bsl_r(v84, v120, splat(if v93 { u32::MAX } else { 0 }));
						v107 = v121;
						break 'b8;
					}
				}
				v108 = v107;
				v109 = bic_r(v84, v108);
				v111 = (words1(bsl_r(v109, splat(0u32 as u32), splat(1u32 as u32)))[first(&v84) & 7] as u32);
				(((v87 as u64)) as *mut u32).write_unaligned(v111);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v98 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v99 = (v98 != 0u32);
		if v99 {
			return ;
		} else {
			'b16: {
				v124 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v72 as u64) as *const u8, (v124 as u64) as *mut u8, 40);
				v127 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v128 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v55, v127);
				v130 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v131 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v55, v130);
				v132 = (((v124 as u64)) as *const u64).read_unaligned();
				v133 = (v132 as u32);
				v134 = (cx.fp as u64).wrapping_add(28160);
				core::ptr::copy((v55 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
				if ((v133 == 4294967295u32)) {
					v146 = splat(0u32 as u32);
					break 'b16;
				} else {
					v139 = fla((cx.fp as u64).wrapping_add(34048), 80);
					ia9ecd16a4d8f395e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v134, v133);
					v141 = fla((cx.fp as u64).wrapping_add(46080), 80);
					cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(46080), &v6, 80);
					v144 = ld_u32(((cx.fp as u64).wrapping_add(34048).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v146 = v144;
					break 'b16;
				}
			}
			(v148, v149, v150, v151) = (v6, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l17: loop {
				'b22: {
					v152 = any(&v148);
					if v152 {
						v163 = clt_r(splat(v149 as u32), v146);
						v164 = and_r(v148, v163);
						v165 = any(&v164);
						if v165 {
							'b25: {
								v168 = add_r(splat(v149 as u32), a30);
								v169 = fla((cx.fp as u64).wrapping_add(24320), 12);
								zrob((cx.fp as u64).wrapping_add(24320), &v164, 12);
								{ let i = words1(iota(0)); stj_u32(v164, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24320)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v172 = fla((cx.fp as u64).wrapping_add(24324), 12);
								{ let i = words1(iota(0)); stj_u32(v164, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24324)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v174 = fla((cx.fp as u64).wrapping_add(24328), 12);
								{ let i = words1(iota(0)); stj_u32(v164, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24328)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v176 = clt_r(v168, v146);
								v177 = v176;
								v178 = and_r(v164, v177);
								v179 = any(&v178);
								if v179 {
									v182 = i694b1ec482453e3a(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v178, v55, v133, v168);
									v183 = bsl_r(v178, v182, v176);
									v186 = v183;
									break 'b25;
								} else {
									v186 = v176;
									break 'b25;
								}
							}
							'b28: {
								v187 = v186;
								v188 = and_r(v164, v187);
								v189 = any(&v188);
								if v189 {
									v191 = i00d1aa21e7f560fc(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v188, splat64(v55 as u64), splat64(v124 as u64), v168, v169);
									v192 = bsl_r(v188, v191, splat(0u32 as u32));
									v195 = v192;
									break 'b28;
								} else {
									v195 = splat(0u32 as u32);
									break 'b28;
								}
							}
							'b32: {
								v196 = and_r(v195, splat(1u32 as u32));
								v199 = add_r(v196, and_r(R(core::array::from_fn(|r| vshlq_u32(v195.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
								v202 = add_r(v199, and_r(R(core::array::from_fn(|r| vshlq_u32(v195.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
								v205 = and_r(v186, cne_r(and_r(v195, splat(3u32 as u32)), splat(3u32 as u32)));
								v206 = fla((cx.fp as u64).wrapping_add(25856), 8);
								v207 = fla((cx.fp as u64).wrapping_add(26112), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v164, v202, a30, a31, a27);
								v209 = fla((cx.fp as u64).wrapping_add(31232), 8);
								cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(31232), &v164, 8);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(26112), &v164, 8);
								v212 = fla((cx.fp as u64).wrapping_add(26368), 8);
								v213 = v205;
								v214 = bic_r(v164, v213);
								v215 = bsl_r(v214, splat(0u32 as u32), splat(1u32 as u32));
								v216 = fla((cx.fp as u64).wrapping_add(26624), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v164, v215, a30, a31, a27);
								cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(31232), &v164, 8);
								cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(26624), &v164, 8);
								if v165 {
									(v221, v222) = (0u32, splat(0u32 as u32));
									'l31: loop {
										'b37: {
											v226 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v195.0[r], vdupq_n_s32(-(((v221 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
											v227 = and_r(v164, v226);
											v228 = any(&v227);
											if v228 {
												v235 = ld_u32(((cx.fp as u64).wrapping_add(25856)) as *const u8, iota(0), 8);
												v236 = add_r(v150, v235);
												v238 = bsl_r(v227, add_r(v222, splat(1u32 as u32)), v222);
												v239 = add_r(v236, v222);
												v241 = ((v221 as u64)).wrapping_mul(4u64);
												v243 = ld_u32(((cx.fp as u64).wrapping_add(24320).wrapping_add((v241 as u64))) as *const u8, iota(0), 12);
												v244 = cat_w(v243, R([vdupq_n_u32(0); 1]));
												v246 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v239));
												{ let i = words1(v246); stj_u64(v227, v244, |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v252 = v238;
												break 'b37;
											} else {
												v252 = v222;
												break 'b37;
											}
										}
										if v165 {
											v254 = v221.wrapping_add(1u32);
											if v165 {
												if ((v254 < 3u32)) {
													(v221, v222) = (v254, v252);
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
							'b38: {
								v230 = and_r(v164, v213);
								v231 = any(&v230);
								if v231 {
									v262 = ld_u32(((cx.fp as u64).wrapping_add(26368)) as *const u8, iota(0), 8);
									v263 = add_r(v151, v262);
									v264 = (cx.fp as u64).wrapping_add(21012);
									v265 = (((v264 as u64)) as *const u32).read_unaligned();
									v266 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v230, v55, v133, v168, v265);
									v268 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v263));
									{ let i = words1(v268); stj_u64(v230, v266, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b38;
								} else {
									break 'b38;
								}
							}
							v274 = fla((cx.fp as u64).wrapping_add(25860), 8);
							v275 = ld_u32(((cx.fp as u64).wrapping_add(25860)) as *const u8, iota(0), 8);
							v277 = bsl_r(v164, add_r(v150, v275), v150);
							v278 = fla((cx.fp as u64).wrapping_add(26372), 8);
							v279 = ld_u32(((cx.fp as u64).wrapping_add(26372)) as *const u8, iota(0), 8);
							v281 = bsl_r(v164, add_r(v151, v279), v151);
							if v165 {
								v283 = v149.wrapping_add(a31);
								(v148, v149, v150, v151) = (v164, v283, v277, v281);
								continue 'l17;
							} else {
								(v154, v155) = (v277, v281);
								break 'b22;
							}
						} else {
							(v154, v155) = (v150, v151);
							break 'b22;
						}
					} else {
						(v154, v155) = (v150, v151);
						break 'b22;
					}
				}
				v157 = (words1(v154)[first(&v6) & 7] as u32);
				v158 = i557d7a1fc2154f22(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v128, v157, a30, a31, a27);
				v159 = (words1(v155)[first(&v6) & 7] as u32);
				v160 = i557d7a1fc2154f22(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v131, v159, a30, a31, a27);
				return ;
			}
		}
	}
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac157c8903c865f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac31e852b076e68c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i3565ad1108c435d3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac38d53465b6333a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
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
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v251: R<1>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v248: u32;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v212: R<1>;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: bool;
	let mut v308: bool;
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
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: bool;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v312: u32;
	let mut v323: u64;
	let mut v324: u64;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v354: u64;
	let mut v357: u64;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u32;
	let mut v369: u32;
	let mut v370: u64;
	let mut v372: u64;
	let mut v375: i64;
	let mut v377: i64;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v233: u32;
	let mut v385: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v738: R<1>;
	let mut v739: u32;
	let mut v740: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v316: u32;
	let mut v388: R<2>;
	let mut v392: bool;
	let mut v445: bool;
	let mut v728: u32;
	let mut v742: u32;
	let mut v743: u32;
	let mut v744: u64;
	let mut v746: u64;
	let mut v747: u32;
	let mut v748: u32;
	let mut v751: u32;
	let mut v752: u64;
	let mut v754: u64;
	let mut v756: u64;
	let mut v758: u64;
	let mut v760: u64;
	let mut v762: u64;
	let mut v764: u64;
	let mut v766: u64;
	let mut v768: u64;
	let mut v770: u64;
	let mut v772: bool;
	let mut v225: u32;
	let mut v317: bool;
	let mut v395: u64;
	let mut v398: u64;
	let mut v400: u64;
	let mut v402: u64;
	let mut v405: u64;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u32;
	let mut v417: u32;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u64;
	let mut v426: u64;
	let mut v428: u64;
	let mut v430: u64;
	let mut v432: u64;
	let mut v434: u64;
	let mut v436: u32;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: bool;
	let mut v779: R<1>;
	let mut v783: R<1>;
	let mut v781: bool;
	let mut v320: R<1>;
	let mut v455: u64;
	let mut v448: u64;
	let mut v449: u64;
	let mut v450: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v784: R<1>;
	let mut v785: bool;
	let mut v787: u32;
	let mut v789: u32;
	let mut v802: u64;
	let mut v804: bool;
	let mut v456: u64;
	let mut v457: bool;
	let mut v716: u32;
	let mut v717: u32;
	let mut v718: R<1>;
	let mut v720: R<1>;
	let mut v723: R<1>;
	let mut v843: u32;
	let mut v808: R<1>;
	let mut v459: bool;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v811: u32;
	let mut v813: u32;
	let mut v815: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v818: u32;
	let mut v834: u64;
	let mut v836: bool;
	let mut v840: R<1>;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v471: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v579: u32;
	let mut v580: u32;
	let mut v590: u32;
	let mut v591: bool;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v604: u64;
	let mut v607: R<2>;
	let mut v608: R<1>;
	let mut v610: u32;
	let mut v611: u32;
	let mut v618: u32;
	let mut v628: u64;
	let mut v631: u64;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v640: u32;
	let mut v641: u32;
	let mut v648: u32;
	let mut v658: u64;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v666: bool;
	let mut v667: u64;
	let mut v668: u64;
	let mut v500: u64;
	let mut v502: u32;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v674: u32;
	let mut v675: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: u32;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v687: u32;
	let mut v688: R<1>;
	let mut v542: u64;
	let mut v543: u32;
	let mut v535: u64;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v510: u32;
	let mut v511: u64;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v570: u32;
	let mut v513: u32;
	let mut v514: u32;
	let mut v520: u32;
	let mut v521: u64;
	let mut v529: u64;
	let mut v532: u32;
	let mut v557: u64;
	let mut v550: u64;
	let mut v551: u64;
	let mut v552: u64;
	let mut v553: u64;
	let mut v555: u64;
	let mut v559: u64;
	let mut v561: u32;
	let mut v564: u32;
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
						v87 = (cx.fp as u64).wrapping_add(12800);
						icf702d26895f444c(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, v51, v76, v86);
						v89 = (cx.fp as u64).wrapping_add(49664);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (cx.fp as u64).wrapping_add(44544);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (cx.fp as u64).wrapping_add(44592);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						ia587b37378151649(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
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
								v177 = (cx.fp as u64).wrapping_add(44544);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (cx.fp as u64).wrapping_add(44584);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (cx.fp as u64).wrapping_add(44640);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (cx.fp as u64).wrapping_add(47104);
								id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v9, v52, v188);
								v191 = (cx.fp as u64).wrapping_add(55808);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (cx.fp as u64).wrapping_add(52224);
								core::ptr::copy((v189 as u64) as *const u8, (v193 as u64) as *mut u8, 88);
								v195 = (cx.fp as u64).wrapping_add(55040);
								i78b31828aa24956d(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v193, 4294967295u32, v195);
								v197 = (cx.fp as u64).wrapping_add(62976);
								iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v195);
								v199 = (cx.fp as u64).wrapping_add(79872);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (cx.fp as u64).wrapping_add(65024);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (cx.fp as u64).wrapping_add(45056);
								core::ptr::copy((v201 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (cx.fp as u64).wrapping_add(50176);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = (cx.fp as u64).wrapping_add(13568);
								core::ptr::copy((v205 as u64) as *const u8, (v207 as u64) as *mut u8, 64);
								v209 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a1, v51, v176, v207, 0u32, v154, 0u32, v173, a2);
								if ((!v209)) {
									v218 = orr_r(v174, v9);
									v221 = v218;
									break 'b52;
								} else {
									v221 = v174;
									break 'b52;
								}
							}
							v222 = bic_r(v9, v221);
							v223 = any(&v222);
							if v223 {
								v225 = v173.wrapping_add(1u32);
								if v223 {
									if ((v225 < v62)) {
										(v173, v174) = (v225, v221);
										continue 'l32;
									} else {
										v212 = v221;
										break 'b33;
									}
								} else {
									v212 = v221;
									break 'b33;
								}
							} else {
								v212 = v221;
								break 'b33;
							}
						}
					} else {
						v212 = v155;
						break 'b33;
					}
				}
				v213 = bic_r(v9, v212);
				v214 = any(&v213);
				if v214 {
					v233 = v154.wrapping_add(1u32);
					if v214 {
						if ((v233 < v60)) {
							(v154, v155) = (v233, v212);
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
				(v241, v242, v243, v244, v245, v246) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v248 = v141.wrapping_add(v242.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v264 = v56.wrapping_add(v242);
								v265 = (cx.fp as u64).wrapping_add(13824);
								v266 = (cx.fp as u64).wrapping_add(44544);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v268 = (cx.fp as u64).wrapping_add(44584);
								v269 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v270 = (cx.fp as u64).wrapping_add(44640);
								v271 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v277 = v269.wrapping_add(v242.wrapping_mul(v271).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v278 = (cx.fp as u64).wrapping_add(17920);
								id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v277);
								v280 = (cx.fp as u64).wrapping_add(48128);
								if any(&v241) { core::ptr::copy((v280 as u64) as *const u8, (v278 as u64) as *mut u8, 88); }
								v282 = v60.wrapping_add(v264);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v284 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v285 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v295 = (((base_on(&v241, (v52.wrapping_add(((v284.wrapping_add(v282.wrapping_mul(v285).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v296 = (cx.fp as u64).wrapping_add(15872);
								i05695d655e254ac5(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v278, v295);
								v298 = (cx.fp as u64).wrapping_add(59904);
								if any(&v241) { core::ptr::copy((v298 as u64) as *const u8, (v296 as u64) as *mut u8, 64); }
								if any(&v241) { core::ptr::copy((v296 as u64) as *const u8, (v265 as u64) as *mut u8, 64); }
								v302 = (((base_on(&v241, (v296.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v303 = bsl_r(v241, splat(v302 as u32), v243);
								v304 = v248.wrapping_add(8u32);
								v305 = v302;
								v306 = (v305 == 5u32);
								if v306 {
									v312 = 2u32;
									break 'b46;
								} else {
									v312 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v306 {
									v316 = v264;
									break 'b67;
								} else {
									v316 = 0u32;
									break 'b67;
								}
							}
							v317 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a1, v51, v304, v265, v312, v242, v316, 0u32, a2);
							if ((!v317)) {
								v320 = orr_r(v244, v241);
								(v257, v258, v259, v260) = (v320, v303, v245, v246);
								break 'b49;
							} else {
								(v257, v258, v259, v260) = (v244, v303, v245, v246);
								break 'b49;
							}
						} else {
							v308 = any(&v241);
							if v308 {
								'b59: {
									v323 = (cx.fp as u64).wrapping_add(13568);
									v324 = (cx.fp as u64).wrapping_add(44544);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v326 = (cx.fp as u64).wrapping_add(44584);
									v327 = (((v326 as u64)) as *const u32).read_unaligned();
									v328 = (cx.fp as u64).wrapping_add(44640);
									v329 = (((v328 as u64)) as *const u32).read_unaligned();
									v335 = v327.wrapping_add(v242.wrapping_mul(v329).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v336 = (cx.fp as u64).wrapping_add(47104);
									id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v241, v52, v335);
									v338 = (cx.fp as u64).wrapping_add(55808);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
									v340 = (cx.fp as u64).wrapping_add(52224);
									core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
									v342 = (cx.fp as u64).wrapping_add(55040);
									i78b31828aa24956d(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v340, 4294967295u32, v342);
									v344 = (cx.fp as u64).wrapping_add(62976);
									iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v342);
									v346 = (cx.fp as u64).wrapping_add(79872);
									core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v348 = (cx.fp as u64).wrapping_add(65024);
									core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
									v350 = (cx.fp as u64).wrapping_add(45056);
									core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
									v352 = (cx.fp as u64).wrapping_add(50176);
									core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
									v354 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v352 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
									core::ptr::copy((v354 as u64) as *const u8, (v323 as u64) as *mut u8, 64);
									v357 = (cx.fp as u64).wrapping_add(17664);
									core::ptr::copy((v323 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
									v359 = (cx.fp as u64).wrapping_add(19712);
									core::ptr::copy((v323 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v362 = (((v326 as u64)) as *const u32).read_unaligned();
									v363 = (((v328 as u64)) as *const u32).read_unaligned();
									v369 = v362.wrapping_add(v242.wrapping_mul(v363).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v370 = (cx.fp as u64).wrapping_add(25600);
									id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v369);
									v372 = (cx.fp as u64).wrapping_add(48128);
									core::ptr::copy((v372 as u64) as *const u8, (v370 as u64) as *mut u8, 88);
									v375 = (((v370.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v377 = (((v370.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v378 = bsl_w(v241, splat64(v375 as u64), v245);
									v379 = bsl_w(v241, splat64(v377 as u64), v246);
									v380 = i03f37c1a4e82ebe8(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v50, v60, v242);
									if ((v64 > 16u32)) {
										v385 = (words1(ge64s(v379, v378))[first(&v241) & 7] != 0);
										if v385 {
											v388 = v379;
											v392 = (words1(ge64(sub64(v388, v378), splat64(262144u64 as u64)))[first(&v241) & 7] != 0);
											if v392 {
												'b91: {
													v395 = (cx.fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v395 as u64) as *mut u8, 0, 12);
													(((v395 as u64)) as *mut u32).write_unaligned(1u32);
													v398 = (cx.fp as u64).wrapping_add(29188);
													(((v398 as u64)) as *mut u32).write_unaligned(3u32);
													v400 = (cx.fp as u64).wrapping_add(29192);
													(((v400 as u64)) as *mut u32).write_unaligned(4u32);
													v402 = (cx.fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v402 as u64) as *mut u8, 0, 12);
													(((v402 as u64)) as *mut u32).write_unaligned(3u32);
													v405 = (cx.fp as u64).wrapping_add(29700);
													(((v405 as u64)) as *mut u32).write_unaligned(4u32);
													v407 = (cx.fp as u64).wrapping_add(29704);
													(((v407 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v410 = (((v326 as u64)) as *const u32).read_unaligned();
													v411 = (((v328 as u64)) as *const u32).read_unaligned();
													v417 = v410.wrapping_add(v242.wrapping_mul(v411).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v418 = (cx.fp as u64).wrapping_add(32512);
													ie47ae43103c67bf9(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, 0u32, v64, v417);
													v420 = (cx.fp as u64).wrapping_add(67584);
													core::ptr::copy((v420 as u64) as *const u8, (v418 as u64) as *mut u8, 88);
													v422 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v418 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
													v424 = (cx.fp as u64).wrapping_add(47360);
													i78b31828aa24956d(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v422, 4294967295u32, v424);
													v426 = (cx.fp as u64).wrapping_add(55296);
													iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v424);
													v428 = (cx.fp as u64).wrapping_add(72192);
													core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
													v430 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
													v432 = (cx.fp as u64).wrapping_add(30464);
													core::ptr::copy((v430 as u64) as *const u8, (v432 as u64) as *mut u8, 64);
													v434 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v432 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
													v436 = (((v434 as u64)) as *const u32).read_unaligned();
													if ((v436 == 0u32)) {
														v455 = 0u64;
														break 'b91;
													} else {
														v448 = (cx.fp as u64).wrapping_add(44592);
														v449 = (((v448 as u64)) as *const u64).read_unaligned();
														v450 = (cx.fp as u64).wrapping_add(44600);
														v451 = (((v450 as u64)) as *const u64).read_unaligned();
														v453 = 8u64.wrapping_mul(v449.wrapping_add(v451));
														v455 = v453;
														break 'b91;
													}
												}
												'b105: {
													v456 = v455.wrapping_add(128u64);
													v457 = (v380 != 0u32);
													if v457 {
														v459 = i193ab814b96be0f8(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, v64);
														v460 = bsl_r(v241, splat(if v459 { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
														v463 = v460;
														break 'b105;
													} else {
														v463 = splat(if v457 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v308 {
														(v465, v466, v467, v468) = (v241, 0u32, splat64(v456 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v469 = (v466 > 0u32);
																if v469 {
																	v478 = bsl_r(v465, splat(if ((v380 == 0u32)) { u32::MAX } else { 0 }), splat(if v469 { u32::MAX } else { 0 }));
																	v481 = v478;
																	break 'b118;
																} else {
																	v481 = splat(if v469 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v482 = v481;
																v483 = bic_r(v465, v482);
																v484 = (v466 == 1u32);
																if v484 {
																	v487 = bsl_r(v483, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 }), splat(if v484 { u32::MAX } else { 0 }));
																	v490 = v487;
																	break 'b125;
																} else {
																	v490 = splat(if v484 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v493 = orr_r(v481, and_r(v490, v463));
																v494 = and_r(v465, v493);
																v495 = bic_r(v465, v494);
																v496 = bic_r(v495, v244);
																v497 = any(&v496);
																if v497 {
																	'b136: {
																		v500 = ((v466 as u64)).wrapping_mul(4u64);
																		v502 = (((v395.wrapping_add(v500) as u64)) as *const u32).read_unaligned();
																		if v497 {
																			v542 = v402.wrapping_add(v500);
																			v543 = (((v542 as u64)) as *const u32).read_unaligned();
																			if ((v502 < v543)) {
																				(v510, v511) = (v502, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																						v513 = (((v326 as u64)) as *const u32).read_unaligned();
																						v514 = (((v328 as u64)) as *const u32).read_unaligned();
																						v520 = v513.wrapping_add(v242.wrapping_mul(v514).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v510).wrapping_mul(128u32));
																						v521 = (cx.fp as u64).wrapping_add(38400);
																						ie47ae43103c67bf9(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v496, a0, v242, v510, v64, v520);
																						core::ptr::copy((v420 as u64) as *const u8, (v521 as u64) as *mut u8, 88);
																						core::ptr::copy((v521 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
																						i78b31828aa24956d(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v422, 4294967295u32, v424);
																						iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v424);
																						core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
																						core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
																						v529 = (cx.fp as u64).wrapping_add(36352);
																						core::ptr::copy((v430 as u64) as *const u8, (v529 as u64) as *mut u8, 64);
																						core::ptr::copy((v529 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
																						v532 = (((v434 as u64)) as *const u32).read_unaligned();
																						if ((v532 == 0u32)) {
																							v557 = 0u64;
																							break 'b146;
																						} else {
																							v550 = (cx.fp as u64).wrapping_add(44592);
																							v551 = (((v550 as u64)) as *const u64).read_unaligned();
																							v552 = (cx.fp as u64).wrapping_add(44600);
																							v553 = (((v552 as u64)) as *const u64).read_unaligned();
																							v555 = 8u64.wrapping_mul(v551.wrapping_add(v553));
																							v557 = v555;
																							break 'b146;
																						}
																					}
																					v559 = v511.wrapping_add(v557.wrapping_add(128u64));
																					if v497 {
																						v561 = v510.wrapping_add(1u32);
																						if v497 {
																							v564 = (((v542 as u64)) as *const u32).read_unaligned();
																							if ((v561 < v564)) {
																								(v510, v511) = (v561, v559);
																								continue 'l139;
																							} else {
																								v535 = v559;
																								break 'b136;
																							}
																						} else {
																							v535 = v559;
																							break 'b136;
																						}
																					} else {
																						v535 = v559;
																						break 'b136;
																					}
																				}
																			} else {
																				v535 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v535 = 0u64;
																			break 'b136;
																		}
																	}
																	v537 = lt64(splat64(v535 as u64), v467);
																	v538 = and_r(v496, v537);
																	v539 = bsl_w(v538, splat64(v535 as u64), v467);
																	v540 = bsl_r(v538, splat(v466 as u32), v468);
																	(v505, v506) = (v539, v540);
																	break 'b133;
																} else {
																	(v505, v506) = (v467, v468);
																	break 'b133;
																}
															}
															v507 = bic_r(v465, v244);
															v508 = any(&v507);
															if v508 {
																v570 = v466.wrapping_add(1u32);
																if v508 {
																	if ((v570 < 3u32)) {
																		(v465, v466, v467, v468) = (v507, v570, v505, v506);
																		continue 'l112;
																	} else {
																		v471 = v506;
																		break 'b113;
																	}
																} else {
																	v471 = v506;
																	break 'b113;
																}
															} else {
																v471 = v506;
																break 'b113;
															}
														}
													} else {
														v471 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v472 = bic_r(v241, v244);
												v473 = any(&v472);
												if v473 {
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v579 = (((v326 as u64)) as *const u32).read_unaligned();
													v580 = (((v328 as u64)) as *const u32).read_unaligned();
													v590 = (((v52.wrapping_add(((v579.wrapping_add(v242.wrapping_mul(v580).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v591 = (v590 != 0u32);
													v592 = clt_r(v471, splat(3u32 as u32));
													v593 = ceq_r(v471, splat(1u32 as u32));
													v599 = and_r(v592, ceq_r(and_r(and_r(v593, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 })), splat(if v591 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v600 = and_r(v472, v599);
													v601 = any(&v600);
													if v601 {
														'b126: {
															v604 = (cx.fp as u64).wrapping_add(35840);
															v607 = add64(splat64(v395 as u64), mul64(cat_w(v471, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v608 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
															v610 = (((v326 as u64)) as *const u32).read_unaligned();
															v611 = (((v328 as u64)) as *const u32).read_unaligned();
															v618 = (words1(add_r(splat(v610 as u32), mul_r(add_r(splat(v242.wrapping_mul(v611).wrapping_add(0u32).wrapping_mul(6u32) as u32), v608), splat(128u32 as u32))))[first(&v600) & 7] as u32);
															id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v600, v52, v618);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
															core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
															i78b31828aa24956d(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v340, 4294967295u32, v342);
															iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v342);
															core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
															core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
															v628 = (cx.fp as u64).wrapping_add(37888);
															core::ptr::copy((v352 as u64) as *const u8, (v628 as u64) as *mut u8, 64);
															core::ptr::copy((v628 as u64) as *const u8, (v604 as u64) as *mut u8, 64);
															v631 = (cx.fp as u64).wrapping_add(39936);
															v632 = v593;
															v633 = bic_r(v600, v632);
															v634 = any(&v633);
															if v634 {
																v637 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v633, v471), 4);
																v638 = add_r(v637, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																v640 = (((v326 as u64)) as *const u32).read_unaligned();
																v641 = (((v328 as u64)) as *const u32).read_unaligned();
																v648 = (words1(add_r(splat(v640 as u32), mul_r(add_r(splat(v242.wrapping_mul(v641).wrapping_add(0u32).wrapping_mul(6u32) as u32), v638), splat(128u32 as u32))))[first(&v633) & 7] as u32);
																id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v633, v52, v648);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
																core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
																i78b31828aa24956d(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v340, 4294967295u32, v342);
																iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v342);
																core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
																core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
																core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
																v658 = (cx.fp as u64).wrapping_add(41984);
																core::ptr::copy((v352 as u64) as *const u8, (v658 as u64) as *mut u8, 64);
																v660 = bsl_w(v633, splat64(v658 as u64), splat64(v604 as u64));
																v663 = v660;
																break 'b126;
															} else {
																v663 = splat64(v604 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v663); core::ptr::copy(f[first(&v600) & 7] as *const u8, (v631 as u64) as *mut u8, 64); }
														v666 = (words1(cne_r(v471, splat(1u32 as u32)))[first(&v600) & 7] != 0);
														v667 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v604, v631, v666);
														v668 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v323, v323, false);
														if ((v667 < v668)) {
															core::ptr::copy((v604 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
															core::ptr::copy((v631 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
															v674 = (words1(bsl_r(v633, splat(18u32 as u32), splat(0u32 as u32)))[first(&v600) & 7] as u32);
															v675 = bsl_r(v600, splat(v674 as u32), splat(0u32 as u32));
															v677 = ceq_r(v471, splat(0u32 as u32));
															v678 = bic_r(v600, v677);
															v680 = (words1(bsl_r(v678, splat(1u32 as u32), splat(0u32 as u32)))[first(&v600) & 7] as u32);
															v681 = bsl_r(v600, splat(v680 as u32), splat(0u32 as u32));
															v682 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															v683 = bsl_r(v600, v682, splat(0u32 as u32));
															v684 = ld_u32(base_on(&v633, 0u64.wrapping_add((v395 as u64))), ix_on(v633, v471), 4);
															v687 = (words1(bsl_r(v633, add_r(v684, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v600) & 7] as u32);
															v688 = bsl_r(v600, splat(v687 as u32), splat(0u32 as u32));
															(v440, v441, v442, v443, v444) = (v472, v675, v681, v683, v688);
															break 'b59;
														} else {
															(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v445 = any(&v440);
								if v445 {
									(((a1.wrapping_add(((v248.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v441)[last(&v440)] as u32));
									(((a1.wrapping_add(((v248.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v442)[last(&v440)] as u32));
									v699 = v248.wrapping_add(8u32);
									v700 = (words1(v443)[first(&v440) & 7] as u32);
									v701 = i27e8a24b263ae175(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v440, a1, v51, v699, v357, 0u32, v242, v700, 0u32, a2);
									v703 = ceq_r(v701, R([vdupq_n_u32(0); 1]));
									v704 = and_r(v440, v703);
									v705 = orr_r(v244, v704);
									v706 = bic_r(v440, v705);
									v707 = any(&v706);
									if v707 {
										'b100: {
											v710 = cne_r(v441, splat(0u32 as u32));
											v711 = v710;
											v712 = and_r(v706, v711);
											v713 = any(&v712);
											if v713 {
												v716 = v248.wrapping_add(72u32);
												v717 = (words1(v444)[first(&v712) & 7] as u32);
												v718 = i27e8a24b263ae175(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v712, a1, v51, v716, v359, 0u32, v242, v717, 0u32, a2);
												v720 = bsl_r(v712, ceq_r(v718, R([vdupq_n_u32(0); 1])), v710);
												v723 = v720;
												break 'b100;
											} else {
												v723 = v710;
												break 'b100;
											}
										}
										v724 = v723;
										v725 = and_r(v706, v724);
										v726 = orr_r(v705, v725);
										(v257, v258, v259, v260) = (v726, v243, v378, v379);
										break 'b49;
									} else {
										(v257, v258, v259, v260) = (v705, v243, v378, v379);
										break 'b49;
									}
								} else {
									(v257, v258, v259, v260) = (v244, v243, v378, v379);
									break 'b49;
								}
							} else {
								(v257, v258, v259, v260) = (v244, v243, v245, v246);
								break 'b49;
							}
						}
					}
					v261 = bic_r(v241, v257);
					v262 = any(&v261);
					if v262 {
						v728 = v242.wrapping_add(1u32);
						if v262 {
							if ((v728 < v60)) {
								(v241, v242, v243, v244, v245, v246) = (v261, v728, v258, v257, v259, v260);
								continue 'l18;
							} else {
								v251 = v257;
								break 'b19;
							}
						} else {
							v251 = v257;
							break 'b19;
						}
					} else {
						v251 = v257;
						break 'b19;
					}
				}
			} else {
				v251 = v18;
				break 'b19;
			}
		}
		v252 = bic_r(v9, v251);
		v253 = any(&v252);
		if v253 {
			if v253 {
				if v74 {
					(v738, v739, v740) = (v252, 0u32, v251);
					'l62: loop {
						'b86: {
							v742 = v151.wrapping_add(v739.wrapping_mul(200u32));
							v743 = v742.wrapping_add(8u32);
							v744 = (cx.fp as u64).wrapping_add(44544);
							if any(&v738) { core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104); }
							v746 = (cx.fp as u64).wrapping_add(44592);
							v747 = (((base_on(&v738, (v746 as u64)) as u64)) as *const u32).read_unaligned();
							v748 = 2u32.wrapping_mul(v739);
							v751 = v747.wrapping_add(v748.wrapping_add(0u32).wrapping_mul(128u32));
							v752 = (cx.fp as u64).wrapping_add(47104);
							id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v751);
							v754 = (cx.fp as u64).wrapping_add(55808);
							if any(&v738) { core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88); }
							v756 = (cx.fp as u64).wrapping_add(52224);
							if any(&v738) { core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88); }
							v758 = (cx.fp as u64).wrapping_add(55040);
							i78b31828aa24956d(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
							v760 = (cx.fp as u64).wrapping_add(62976);
							iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
							v762 = (cx.fp as u64).wrapping_add(79872);
							if any(&v738) { core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64); }
							v764 = (cx.fp as u64).wrapping_add(65024);
							if any(&v738) { core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64); }
							v766 = (cx.fp as u64).wrapping_add(45056);
							if any(&v738) { core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64); }
							v768 = (cx.fp as u64).wrapping_add(50176);
							if any(&v738) { core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64); }
							v770 = (cx.fp as u64).wrapping_add(13568);
							if any(&v738) { core::ptr::copy((v768 as u64) as *const u8, (v770 as u64) as *mut u8, 64); }
							v772 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v743, v770, 1u32, v739, 0u32, 0u32, a2);
							if ((!v772)) {
								v779 = orr_r(v740, v738);
								v783 = v779;
								break 'b86;
							} else {
								v781 = any(&v738);
								if v781 {
									v787 = v742.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
									v789 = (((v746 as u64)) as *const u32).read_unaligned();
									id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v789.wrapping_add(v748.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
									core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
									i78b31828aa24956d(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
									iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
									core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
									core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
									core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
									core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
									v802 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v768 as u64) as *const u8, (v802 as u64) as *mut u8, 64);
									v804 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v787, v802, 1u32, v739, 1u32, 0u32, a2);
									if ((!v804)) {
										v808 = orr_r(v740, v738);
										v783 = v808;
										break 'b86;
									} else {
										if v781 {
											v811 = v742.wrapping_add(136u32);
											v813 = v60.wrapping_add(v66).wrapping_add(v739);
											core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
											v815 = (cx.fp as u64).wrapping_add(44584);
											v816 = (((v815 as u64)) as *const u32).read_unaligned();
											v817 = (cx.fp as u64).wrapping_add(44640);
											v818 = (((v817 as u64)) as *const u32).read_unaligned();
											id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v816.wrapping_add(v813.wrapping_mul(v818).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
											core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
											i78b31828aa24956d(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
											iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
											core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
											core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
											core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
											core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
											v834 = (cx.fp as u64).wrapping_add(17664);
											core::ptr::copy((v768 as u64) as *const u8, (v834 as u64) as *mut u8, 64);
											v836 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v811, v834, 0u32, v813, 0u32, 0u32, a2);
											if ((!v836)) {
												v840 = orr_r(v740, v738);
												v783 = v840;
												break 'b86;
											} else {
												v783 = v740;
												break 'b86;
											}
										} else {
											v783 = v740;
											break 'b86;
										}
									}
								} else {
									v783 = v740;
									break 'b86;
								}
							}
						}
						v784 = bic_r(v738, v783);
						v785 = any(&v784);
						if v785 {
							v843 = v739.wrapping_add(1u32);
							if v785 {
								if ((v843 < v56)) {
									(v738, v739, v740) = (v784, v843, v783);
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

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac875c67b829b288(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v11: R<1>;
	let mut v18: R<1>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u8;
	let mut v59: bool;
	let mut v53: u8;
	let mut v54: u32;
	let mut v56: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u8;
	let mut v67: bool;
	let mut v69: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: i64;
	let mut v96: u32;
	let mut v92: u64;
	let mut v93: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v113: bool;
	let mut v118: u32;
	let mut v171: u32;
	let mut v245: u64;
	let mut v247: bool;
	let mut v399: u32;
	let mut v401: bool;
	let mut v404: bool;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v172: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v251: R<1>;
	let mut v252: u64;
	let mut v253: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v405: bool;
	let mut v178: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v254: u64;
	let mut v255: i64;
	let mut v256: u64;
	let mut v258: i64;
	let mut v259: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v326: u64;
	let mut v331: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v269: bool;
	let mut v272: bool;
	let mut v333: u64;
	let mut v297: bool;
	let mut v339: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v294: bool;
	let mut v351: u64;
	let mut v352: u64;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v201: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v215: u64;
	let mut v218: u64;
	let mut v221: u64;
	let mut v222: u64;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v283: u64;
	let mut v231: u64;
	let mut v305: u64;
	let mut v362: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v372: u64;
	let mut v375: u64;
	let mut v376: u64;
	let mut v306: u64;
	let mut v307: i64;
	let mut v308: u64;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v315: u64;
	let mut v385: u64;
	'b3: {
		v11 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = false;
		v39 = (cx.fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v39 as u64) as *mut u8, 0, 24);
		(((v39 as u64)) as *mut u64).write_unaligned(a1);
		v42 = (cx.fp as u64).wrapping_add(1288);
		(((v42 as u64)) as *mut u32).write_unaligned(a2);
		v44 = (cx.fp as u64).wrapping_add(1292);
		(((v44 as u64)) as *mut u32).write_unaligned(a3);
		v46 = (cx.fp as u64).wrapping_add(1296);
		(((v46 as u64)) as *mut u8).write_unaligned((true as u8));
		v48 = i1a290e22f3b18bfb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
		if ((((v48 as u32)) != 1u32)) {
			v59 = false;
			break 'b3;
		} else {
			v53 = i1a290e22f3b18bfb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
			v54 = (v53 as u32);
			icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, a0);
			v56 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
			(((a0 as u64)) as *mut u64).write_unaligned(v56);
			v61 = 0u32;
			'l4: loop {
				'b9: {
					v62 = a0.wrapping_add(80u64);
					v64 = v62.wrapping_add(((v61 as u64)));
					v65 = i1a290e22f3b18bfb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
					(((v64 as u64)) as *mut u8).write_unaligned(v65);
					v67 = any(&v11);
					if v67 {
						v69 = v61.wrapping_add(1u32);
						if v67 {
							if ((v69 < 256u32)) {
								v61 = v69;
								continue 'l4;
							} else {
								v77 = 0u32;
								break 'b9;
							}
						} else {
							v77 = 0u32;
							break 'b9;
						}
					} else {
						v77 = 0u32;
						break 'b9;
					}
				}
				'l9: loop {
					'b16: {
						v78 = a0.wrapping_add(336u64);
						v81 = v78.wrapping_add((((v77 as u64)).wrapping_mul(4u64)));
						v82 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
						v84 = (v82.wrapping_shr(1u64 as u32) as i64);
						(((v81 as u64)) as *mut i32).write_unaligned(((((v84 ^ (((((v82 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v67 {
							v96 = v77.wrapping_add(1u32);
							if v67 {
								if ((v96 < 256u32)) {
									v77 = v96;
									continue 'l9;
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
					v92 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
					v93 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v93)) {
						v59 = false;
						break 'b3;
					} else {
						'b27: {
							if ((v54 == 0u32)) {
								if ((v92 > 64u64)) {
									(v111, v112) = (v18, false);
									break 'b27;
								} else {
									if ((0u64 < v92)) {
										v118 = 0u32;
										'l36: loop {
											v119 = a0.wrapping_add(1360u64);
											v122 = v119.wrapping_add((((v118 as u64)).wrapping_mul(16u64)));
											v123 = v122.wrapping_add(0u64);
											v124 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
											v126 = (v124.wrapping_shr(1u64 as u32) as i64);
											(((v123 as u64)) as *mut i64).write_unaligned(((v126 ^ (((((v124 & 1u64)) as i64)).wrapping_neg()))));
											v132 = v122.wrapping_add(8u64);
											v133 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
											(((v132 as u64)) as *mut i64).write_unaligned(((v133 as i64)));
											v136 = a0.wrapping_add(16u64);
											v137 = v118.wrapping_add(1u32);
											v138 = (v137 as u64);
											(((v136 as u64)) as *mut u64).write_unaligned(v138);
											if v67 {
												if v67 {
													if ((v138 < v92)) {
														v118 = v137;
														continue 'l36;
													} else {
														(v111, v112) = (v11, v36);
														break 'b27;
													}
												} else {
													(v111, v112) = (v11, v36);
													break 'b27;
												}
											} else {
												(v111, v112) = (v11, v36);
												break 'b27;
											}
										}
									} else {
										(v111, v112) = (v11, v36);
										break 'b27;
									}
								}
							} else {
								if ((v54 == 1u32)) {
									'b38: {
										v150 = a0.wrapping_add(24u64);
										v151 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
										v153 = (v151.wrapping_shr(1u64 as u32) as i64);
										(((v150 as u64)) as *mut i64).write_unaligned(((v153 ^ (((((v151 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v171 = 0u32;
											'l37: loop {
												v172 = a0.wrapping_add(2384u64);
												(((v172.wrapping_add((((v171 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v67 {
													v178 = v171.wrapping_add(1u32);
													if v67 {
														if ((v178 < 4096u32)) {
															v171 = v178;
															continue 'l37;
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												} else {
													break 'b38;
												}
											}
										} else {
											break 'b38;
										}
									}
									'b59: {
										v165 = a0.wrapping_add(32u64);
										v166 = a0.wrapping_add(40u64);
										(((v166 as u64)) as *mut u64).write_unaligned(0u64);
										(((v165 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v92)) {
											(v186, v187, v188, v189) = (0u64, 0u64, v18, v36);
											'l58: loop {
												'b105: {
													'b93: {
														'b83: {
															v190 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
															v191 = v186.wrapping_add(v190);
															if ((v187 > 0u64)) {
																if ((v190 == 0u64)) {
																	break 'b93;
																} else {
																	break 'b83;
																}
															} else {
																break 'b83;
															}
														}
														if ((v191 >= 4096u64)) {
															break 'b93;
														} else {
															v211 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
															v212 = a0.wrapping_add(2384u64);
															v215 = v212.wrapping_add((((v191 as u64)).wrapping_mul(4u64)));
															(((v215 as u64)) as *mut u32).write_unaligned(((v211 as u32)));
															v218 = (((v165 as u64)) as *const u64).read_unaligned();
															(((v165 as u64)) as *mut u64).write_unaligned(v218.wrapping_add(1u64));
															v221 = v211.wrapping_mul(v211);
															v222 = (((v166 as u64)) as *const u64).read_unaligned();
															(((v166 as u64)) as *mut u64).write_unaligned(v222.wrapping_add(v221));
															(v226, v227) = (v188, v189);
															break 'b105;
														}
													}
													v201 = orr_r(v188, v11);
													(v226, v227) = (v201, false);
													break 'b105;
												}
												v228 = bic_r(v11, v226);
												v229 = any(&v228);
												if v229 {
													v231 = v187.wrapping_add(1u64);
													if v229 {
														if ((v231 < v92)) {
															(v186, v187, v188, v189) = (v191, v231, v226, v227);
															continue 'l58;
														} else {
															(v194, v195) = (v226, v227);
															break 'b59;
														}
													} else {
														(v194, v195) = (v226, v227);
														break 'b59;
													}
												} else {
													(v194, v195) = (v226, v227);
													break 'b59;
												}
											}
										} else {
											(v194, v195) = (v18, v36);
											break 'b59;
										}
									}
									v196 = bic_r(v11, v194);
									v197 = any(&v196);
									if v197 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v111, v112) = (v196, v195);
										break 'b27;
									} else {
										(v111, v112) = (v196, v195);
										break 'b27;
									}
								} else {
									if ((v54 == 2u32)) {
										'b51: {
											v245 = (cx.fp as u64).wrapping_add(2560);
											core::ptr::copy((v39 as u64) as *const u8, (v245 as u64) as *mut u8, 24);
											v247 = (0u64 < v92);
											if v247 {
												(v251, v252, v253) = (v18, 0u64, v36);
												'l50: loop {
													'b74: {
														v254 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
														v255 = (v254 as i64);
														v256 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
														v258 = (((v255 as u64)) as i64);
														v259 = (v258 >= (0i64 as i64));
														if v259 {
															v269 = (((v258 as u64)) < 4294967296u64);
															v272 = v269;
															break 'b74;
														} else {
															v272 = v259;
															break 'b74;
														}
													}
													'b96: {
														if ((!v272)) {
															v275 = orr_r(v251, v11);
															(v278, v279) = (v275, false);
															break 'b96;
														} else {
															(v278, v279) = (v251, v253);
															break 'b96;
														}
													}
													v280 = bic_r(v11, v278);
													v281 = any(&v280);
													if v281 {
														v283 = v252.wrapping_add(1u64);
														if v281 {
															if ((v283 < v92)) {
																(v251, v252, v253) = (v278, v283, v279);
																continue 'l50;
															} else {
																(v261, v262) = (v278, v279);
																break 'b51;
															}
														} else {
															(v261, v262) = (v278, v279);
															break 'b51;
														}
													} else {
														(v261, v262) = (v278, v279);
														break 'b51;
													}
												}
											} else {
												(v261, v262) = (v18, v36);
												break 'b51;
											}
										}
										v263 = bic_r(v11, v261);
										v264 = any(&v263);
										if v264 {
											'b86: {
												if ((v92 > 1024u64)) {
													break 'b86;
												} else {
													v297 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v297)) {
														break 'b86;
													} else {
														if v264 {
															i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, a0);
															if v264 {
																if v247 {
																	v305 = 0u64;
																	'l126: loop {
																		v306 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, v245);
																		v307 = (v306 as i64);
																		v308 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, v245);
																		i9b72ac0fac2942ea(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, a0, v307, v308);
																		if v264 {
																			v315 = v305.wrapping_add(1u64);
																			if v264 {
																				if ((v315 < v92)) {
																					v305 = v315;
																					continue 'l126;
																				} else {
																					(v111, v112) = (v263, v262);
																					break 'b27;
																				}
																			} else {
																				(v111, v112) = (v263, v262);
																				break 'b27;
																			}
																		} else {
																			(v111, v112) = (v263, v262);
																			break 'b27;
																		}
																	}
																} else {
																	(v111, v112) = (v263, v262);
																	break 'b27;
																}
															} else {
																(v111, v112) = (v263, v262);
																break 'b27;
															}
														} else {
															(v111, v112) = (v263, v262);
															break 'b27;
														}
													}
												}
											}
											v294 = if any(&v263) { false } else { v262 };
											(v111, v112) = (v18, v294);
											break 'b27;
										} else {
											(v111, v112) = (v263, v262);
											break 'b27;
										}
									} else {
										if ((v54 == 3u32)) {
											'b65: {
												if ((!a4)) {
													v326 = (a0 as u64);
													v331 = 0u32;
													'l64: loop {
														v333 = ((v326 as u64)).wrapping_add(51536u64);
														(((v333.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v67 {
															v339 = v331.wrapping_add(1u32);
															if v67 {
																if ((v339 < 8192u32)) {
																	v331 = v339;
																	continue 'l64;
																} else {
																	break 'b65;
																}
															} else {
																break 'b65;
															}
														} else {
															break 'b65;
														}
													}
												} else {
													break 'b65;
												}
											}
											'b92: {
												if ((0u64 < v92)) {
													(v347, v348, v349, v350) = (0u64, 0u64, v18, v36);
													'l91: loop {
														'b127: {
															'b119: {
																'b112: {
																	v351 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
																	v352 = v347.wrapping_add(v351);
																	if ((v348 > 0u64)) {
																		if ((v351 == 0u64)) {
																			break 'b119;
																		} else {
																			break 'b112;
																		}
																	} else {
																		break 'b112;
																	}
																}
																if ((v352 >= 8192u64)) {
																	break 'b119;
																} else {
																	v372 = a0.wrapping_add(51536u64);
																	v375 = v372.wrapping_add((((v352 as u64)).wrapping_mul(4u64)));
																	v376 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
																	(((v375 as u64)) as *mut u32).write_unaligned(((v376 as u32)));
																	(v380, v381) = (v349, v350);
																	break 'b127;
																}
															}
															v362 = orr_r(v349, v11);
															(v380, v381) = (v362, false);
															break 'b127;
														}
														v382 = bic_r(v11, v380);
														v383 = any(&v382);
														if v383 {
															v385 = v348.wrapping_add(1u64);
															if v383 {
																if ((v385 < v92)) {
																	(v347, v348, v349, v350) = (v352, v385, v380, v381);
																	continue 'l91;
																} else {
																	(v355, v356) = (v380, v381);
																	break 'b92;
																}
															} else {
																(v355, v356) = (v380, v381);
																break 'b92;
															}
														} else {
															(v355, v356) = (v380, v381);
															break 'b92;
														}
													}
												} else {
													(v355, v356) = (v18, v36);
													break 'b92;
												}
											}
											v357 = bic_r(v11, v355);
											v358 = any(&v357);
											if v358 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v111, v112) = (v357, v356);
												break 'b27;
											} else {
												(v111, v112) = (v357, v356);
												break 'b27;
											}
										} else {
											v59 = false;
											break 'b3;
										}
									}
								}
							}
						}
						'b43: {
							v113 = ((((base_on(&v111, (v46 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v113 {
								v399 = (((base_on(&v111, (v42 as u64)) as u64)) as *const u32).read_unaligned();
								v401 = if any(&v111) { ((v399 == a3)) } else { v113 };
								v404 = v401;
								break 'b43;
							} else {
								v404 = v113;
								break 'b43;
							}
						}
						v405 = if any(&v111) { v404 } else { v112 };
						v59 = v405;
						break 'b3;
					}
				}
			}
		}
	}
	return v59;
}

