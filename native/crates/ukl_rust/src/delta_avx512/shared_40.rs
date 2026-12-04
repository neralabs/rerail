//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_segments_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69928155bc96de6e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v6 = fla(cx.fp as u64 + 7424, 208);
		v7 = fla(cx.fp as u64 + 14080, 208);
		i5021e769131be813(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
		v9 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
		v12 = fla(cx.fp as u64 + 20736, 64);
		v13 = a1.wrapping_add(4u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
		v16 = fla(cx.fp as u64 + 7628, 208);
		v17 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v18 = fla(cx.fp as u64 + 22784, 64);
		v20 = splat(if ((v15 == v15)) { u32::MAX } else { 0 });
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, splat64(v15 as u64), v17);
			v25 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
	v33 = (((v13 as u64)) as *const u32).read_unaligned();
	v34 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v33);
	v35 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
	return v35;
}

/// `wave_retract_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69d7224c09b5e51b(cx: Cx) {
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
	ib0f7f76d30e9f6dc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a63324b6036d8cc(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `ow_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a9e6fa15f7de9f0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	'b4: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a2)[first(&v0)] as u64);
		v15 = eq64(a2, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				v28 = any(&v25);
				if v28 {
					v31 = clt_r(v26, a3);
					v32 = and_r(v25, v31);
					v33 = any(&v32);
					if v33 {
						v36 = lda_u64(a0, v32);
						v40 = lda_u32(add64(a2, mul64(cat_w(v26, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v32);
						v41 = i702277b71e6acdec(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, a0, a1, v40);
						v43 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, v36, 0u32, v27, v41);
						v44 = bsl_w(v32, v43, v27);
						if v33 {
							v48 = bsl_r(v32, add_r(v26, splat(1u32 as u32)), v26);
							(v25, v26, v27) = (v32, v48, v44);
							continue 'l3;
						} else {
							v23 = v44;
							break 'b4;
						}
					} else {
						v23 = v27;
						break 'b4;
					}
				} else {
					v23 = v27;
					break 'b4;
				}
			}
		} else {
			v21 = ic1953587f5c80e5c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, v13, a3);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aa11efaba25c5eb(cx: Cx) {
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
	i665255e88e448808(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b160cc2acb95006(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla(cx.fp as u64 + 1536, 24);
	zro(at((cx.fp as u64 + 1536), iota(0), 24), &v3, 24);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64 + 1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 1544, 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64 + 1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 1548, 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64 + 1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 1552, 24);
	{ let i = words1(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 2560, 24);
	cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v3, 24);
	return ;
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b22238ceb273ff8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1854f91567e69c3f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b3597a661af19bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i8e84c6305cf35b24(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3436d86aa8c70e67(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b4ed8f7cbd7d542(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ibcaca8951a6a4425(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ifaf5c2df4510a860(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ix_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b617629d8e8f082(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v41: R<2>;
	v1 = k;
	v8 = fla(cx.fp as u64 + 6912, 472);
	v9 = fla(cx.fp as u64 + 22016, 216);
	ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
	v11 = fla(cx.fp as u64 + 67584, 216);
	cpy(at((cx.fp as u64 + 22016), iota(0), 216), at((cx.fp as u64 + 67584), iota(0), 216), &v1, 216);
	cpy(at((cx.fp as u64 + 6912), iota(0), 472), at((cx.fp as u64 + 22016), iota(0), 216), &v1, 216);
	v14 = fla(cx.fp as u64 + 7128, 472);
	v16 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v1, splat(((v16 as u32)) as u32), |j| (((cx.fp as u64 + 7128)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v19 = add64(v8, splat64(232u64 as u64));
	v20 = fla(cx.fp as u64 + 28928, 240);
	i19bc7c7b4ee6fc41(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, a1);
	v22 = fla(cx.fp as u64 + 69120, 240);
	cpy(at((cx.fp as u64 + 28928), iota(0), 240), at((cx.fp as u64 + 69120), iota(0), 240), &v1, 240);
	cpy(at((cx.fp as u64 + 6912).wrapping_add(232u64), iota(0), 472), at((cx.fp as u64 + 28928), iota(0), 240), &v1, 240);
	v25 = fla(cx.fp as u64 + 7132, 472);
	v26 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v19);
	{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 7132)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 7136, 472);
	v29 = ld_u32(((cx.fp as u64 + 7128)) as *const u8, iota(0), 472);
	v30 = add_r(v29, splat(8u32 as u32));
	v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v30), 1);
	{ let i = words1(iota(0)); stj_u32(v1, v33, |j| (((cx.fp as u64 + 7136)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 7140, 472);
	{ let i = words1(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v38 = v1;
	'l1: loop {
		'b6: {
			v39 = any(&v38);
			if v39 {
				v44 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
				v45 = ld_u32(((cx.fp as u64 + 7132)) as *const u8, iota(0), 472);
				v47 = clt_r(v44, v45);
				v48 = and_r(v38, v47);
				v49 = any(&v48);
				if v49 {
					v52 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
					{ let i = words1(iota(0)); stj_u32(v48, mul_r(v52, splat(2u32 as u32)), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
					v38 = v48;
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v41 = fla(cx.fp as u64 + 36864, 472);
		cpy(at((cx.fp as u64 + 36864), iota(0), 472), at((cx.fp as u64 + 6912), iota(0), 472), &v1, 472);
		return ;
	}
}

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b9346a767c2320f(cx: Cx) {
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
	ib9ff901ba2bbede0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bae8d760afdef2c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bb5dd80e89b8b7a(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	'b5: {
		v2 = k;
		v17 = (l64(a0)[first(&v2)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a3)[first(&v2)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 7424, 208);
				v29 = fla(cx.fp as u64 + 14080, 208);
				v30 = any(&v20);
				if v30 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v17, a1, a2, true);
					v41 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v45 = fla(cx.fp as u64 + 20736, 64);
				v46 = a1.wrapping_add(4u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v47 as u32));
				v49 = fla(cx.fp as u64 + 7628, 208);
				v50 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v51 = fla(cx.fp as u64 + 22784, 64);
				v52 = (l64(v48)[first(&v2)] as u64);
				v54 = eq64(v48, splat64(v52 as u64));
				v55 = bic_r(v2, v54);
				v56 = any(&v55);
				if v56 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v50);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v52, v50);
					v63 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v67 = (((v46 as u64)) as *const u32).read_unaligned();
			v68 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v67 as u32));
			v69 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v71 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v2);
			v75 = cne_r(v73, splat(0u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = any(&v76);
			if v77 {
				'b14: {
					cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
					v80 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v82 = lda_u32(add64(v80, splat64(0u64 as u64)), v76);
					v83 = fla(cx.fp as u64 + 25088, 216);
					v84 = (l64(v28)[first(&v76)] as u64);
					v86 = eq64(v28, splat64(v84 as u64));
					v87 = bic_r(v76, v86);
					v88 = any(&v87);
					if v88 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v92 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b14;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v96 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b14;
					}
				}
				'b17: {
					v99 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v100 = fla(cx.fp as u64 + 32000, 216);
					if v88 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v103 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b17;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v107 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b17;
					}
				}
				v111 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
				v114 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v76);
				v117 = mul_r(v112, v116);
				v119 = cgt_r(v82, v117);
				v120 = bic_r(v76, v119);
				v121 = bsl_r(v120, v117, v82);
				v122 = fla(cx.fp as u64 + 7608, 208);
				v123 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
				v124 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v123);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
				v126 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v128 = lda_u32(add64(v126, splat64(4u64 as u64)), v76);
				v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v128, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v133, v134) = (v76, splat(1u32 as u32));
				'l18: loop {
					'b23: {
						v135 = any(&v133);
						if v135 {
							v145 = clt_r(v134, v131);
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								v151 = bsl_r(v146, mul_r(v134, splat(2u32 as u32)), v134);
								(v133, v134) = (v146, v151);
								continue 'l18;
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					v137 = mul_r(v124, v134);
					v139 = cgt_r(v121, v137);
					v140 = bic_r(v76, v139);
					v142 = bsl_r(v76, bsl_r(v140, v137, v121), splat(0u32 as u32));
					v34 = v142;
					break 'b5;
				}
			} else {
				v34 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v32 = ie031073a8642e141(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, a1, a2, v21, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bb8fe46b2054db4(cx: Cx) {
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
	i3ee8184f22d8c5f9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bf9d7499bcf8061(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<1>;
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
			{ let b = bits(&v3); let xs = words1(splat(v31 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bfb215d249259c1(cx: Cx) {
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
	id94e82d9879420fe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_print`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c2436609506d033(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v30: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v32: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v34: R<1>;
	let mut v54: R<1>;
	'b4: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a2)[first(&v1)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
			'l3: loop {
				'b9: {
					v30 = any(&v27);
					if v30 {
						v37 = clt_r(v28, a3);
						v38 = and_r(v27, v37);
						v39 = any(&v38);
						if v39 {
							v45 = lda_u32(add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v38);
							v46 = i702277b71e6acdec(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v38, a0, a1, v45);
							v50 = bsl_w(v38, mul64(eor_r(v29, v46), splat64(15485907386658061715u64 as u64)), v29);
							if v39 {
								v54 = bsl_r(v38, add_r(v28, splat(1u32 as u32)), v28);
								(v27, v28, v29) = (v38, v54, v50);
								continue 'l3;
							} else {
								v32 = v50;
								break 'b9;
							}
						} else {
							v32 = v29;
							break 'b9;
						}
					} else {
						v32 = v29;
						break 'b9;
					}
				}
				v34 = lo::<1, 2>(shr64(v32, (56u64 as u32) % 64));
				v25 = v34;
				break 'b4;
			}
		} else {
			v23 = icac05cafbf7b4f56(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, v15, a3);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `semi_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c5a71905b26a59d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: R<1>, a4: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v88: R<1>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v102: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v127: R<1>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (cx.fp as u64 + 6656);
		v20 = (cx.fp as u64 + 9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64 + 9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64 + 10240);
		{ let f = [(v20 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v32 = (cx.fp as u64 + 6912);
		{ let f = [(v30 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v32 as u64) as *mut u8, 8); }
		{ let f = [(v32 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v19 as u64) as *mut u8, 8); }
		v35 = (cx.fp as u64 + 7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		{ let f = [(v20 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v46 = (cx.fp as u64 + 7424);
		{ let f = [(v30 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v46 as u64) as *mut u8, 8); }
		{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 8); }
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = (cx.fp as u64 + 6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 1])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				(((a4 as u64)) as *mut u32).write_unaligned(v64);
				v66 = (!a2);
				if v66 {
					v88 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v75 = (((v35 as u64)) as *const u32).read_unaligned();
					v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v78 = (((v19 as u64)) as *const u32).read_unaligned();
					v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v81 = i1f380180fbffb6b4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v61, a0, splat(v78 as u32), a3, splat(v80 as u32));
					v82 = if1a17fa33deb1494(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v61, a0, v75, v77, v81);
					v86 = bsl_r(v61, cne_r(and_r(cne_r(v82, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v88 = v86;
					break 'b6;
				}
			}
			v89 = v88;
			v90 = bic_r(v61, v89);
			v91 = bsl_r(v90, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v91);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b14: {
				v93 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v95 = and_r(v57, v93);
				v96 = and_r(v71, v95);
				v97 = any(&v96);
				if v97 {
					'b15: {
						v102 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v102);
						v104 = (!a2);
						if v104 {
							v127 = splat(if v104 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v113 = (cx.fp as u64 + 7172);
							v114 = (((v113 as u64)) as *const u32).read_unaligned();
							v116 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v117 = (((v55 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v120 = i1f380180fbffb6b4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, a0, splat(v117 as u32), a3, splat(v119 as u32));
							v121 = if1a17fa33deb1494(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v96, a0, v114, v116, v120);
							v125 = bsl_r(v96, cne_r(and_r(cne_r(v121, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v104 { u32::MAX } else { 0 }));
							v127 = v125;
							break 'b15;
						}
					}
					v128 = v127;
					v129 = bic_r(v96, v128);
					v131 = bsl_r(v96, bsl_r(v129, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v132 = orr_r(v69, v96);
					(v107, v108) = (v132, v131);
					break 'b14;
				} else {
					(v107, v108) = (v69, v70);
					break 'b14;
				}
			}
			v109 = bic_r(v71, v107);
			v110 = any(&v109);
			if v110 {
				v136 = orr_r(v93, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v137 = and_r(v109, v136);
				v138 = bsl_r(v137, splat((0i64 as i32) as u32), v108);
				v139 = orr_r(v107, v137);
				v140 = bic_r(v109, v139);
				v141 = any(&v140);
				if v141 {
					v144 = (((v55 as u64)) as *const u32).read_unaligned();
					(((a4 as u64)) as *mut u32).write_unaligned(v144);
					v146 = (((v55 as u64)) as *const u32).read_unaligned();
					v148 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v149 = i1f380180fbffb6b4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v140, a0, splat(v146 as u32), a3, splat(v148 as u32));
					v150 = (((v35 as u64)) as *const u32).read_unaligned();
					v151 = a1.wrapping_add(44u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = if1a17fa33deb1494(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v150, v152, v149);
					v155 = and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1));
					v156 = (cx.fp as u64 + 7172);
					v157 = (((v156 as u64)) as *const u32).read_unaligned();
					v158 = (((v151 as u64)) as *const u32).read_unaligned();
					v159 = if1a17fa33deb1494(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v157, v158, v149);
					v161 = and_r(cne_r(v159, splat(4294967295u32 as u32)), splat(1));
					v163 = ceq_r(v161, v155);
					v164 = and_r(v140, v163);
					v165 = bsl_r(v164, splat((0i64 as i32) as u32), v138);
					v166 = orr_r(v139, v164);
					v167 = bic_r(v140, v166);
					v169 = cne_r(v161, splat(v52 as u32));
					v170 = bic_r(v167, v169);
					v172 = bsl_r(v167, bsl_r(v170, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v165);
					v100 = v172;
					break 'b11;
				} else {
					v100 = v138;
					break 'b11;
				}
			} else {
				v100 = v108;
				break 'b11;
			}
		} else {
			v100 = v70;
			break 'b11;
		}
	}
	return v100;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c620c548f488c2b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c6bc168358c9e81(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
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
	let mut v22: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21, v22) = (v0, a1, splat(v5 as u32), splat(v5 as u32), v4);
			'l3: loop {
				'b9: {
					v23 = any(&v18);
					if v23 {
						v29 = cne_r(v19, splat(4294967295u32 as u32));
						v30 = and_r(v18, v29);
						v31 = any(&v30);
						if v31 {
							'b12: {
								v34 = fla(cx.fp as u64 + 6400, 80);
								v35 = fla(cx.fp as u64 + 8960, 80);
								v36 = (l64(a0)[first(&v30)] as u64);
								v38 = eq64(a0, splat64(v36 as u64));
								v39 = bic_r(v30, v38);
								v40 = any(&v39);
								if v40 {
									i410364107f662e32(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, a0, v19);
									v44 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v30, 80);
									break 'b12;
								} else {
									i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, v36, v19);
									v48 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v30, 80);
									break 'b12;
								}
							}
							cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v30, 80);
							v52 = fla(cx.fp as u64 + 6444, 80);
							v53 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
							v55 = cge_r(a2, v53);
							v56 = and_r(v30, v55);
							v57 = fla(cx.fp as u64 + 6448, 80);
							v58 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
							v60 = clt_r(a2, v58);
							v61 = and_r(v56, v60);
							v62 = bic_r(v56, v60);
							v64 = bsl_r(v62, splat(4294967295u32 as u32), bsl_r(v61, v19, v20));
							v65 = bsl_r(v56, v64, v21);
							v66 = orr_r(v22, v56);
							v67 = bic_r(v30, v66);
							v68 = fla(cx.fp as u64 + 6452, 80);
							v69 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
							v70 = bsl_r(v67, v69, v19);
							(v18, v19, v20, v21, v22) = (v67, v70, v64, v65, v66);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v25 = bic_r(v0, v22);
				v26 = bsl_r(v25, splat(4294967295u32 as u32), v21);
				v16 = v26;
				break 'b4;
			}
		} else {
			v14 = i14bad8953c5b75f2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c761a5c97cbeb78(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i5021e769131be813(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v37);
		v39 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
		v40 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v41 = add64(v39, splat64(12u64 as u64));
		v42 = lda_u32(v41, v3);
		v44 = cge_r(v42, v40);
		v45 = and_r(v3, v44);
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			v49 = mul_r(splat(16u32 as u32), v42);
			sta_u32(v41, v46, v49);
			v51 = add64(v39, splat64(16u64 as u64));
			v52 = lda_u32(v51, v46);
			sta_u32(v51, v46, eor_r(v52, splat(1u32 as u32)));
			v56 = bsl_r(v46, clt_r(v49, v40), splat(if false { u32::MAX } else { 0 }));
			v59 = v56;
			break 'b6;
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	return v59;
}

/// `clif_f17_length`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c86cf230bb42de6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ief709f31211f362a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i31c9d8bfc288dfb9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 2u32, 3u32, a3);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i782d900c7d56293c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `probe_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8c4925e91b2916(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i64) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 6400, 352);
	v7 = fla(cx.fp as u64 + 17664, 352);
	i96ffa2f04516754e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = fla(cx.fp as u64 + 57856, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 57856), iota(0), 352), &v0, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v12 = fla(cx.fp as u64 + 6700, 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 6680, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6664, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 29184, 352);
	cpy(at((cx.fp as u64 + 29184), iota(0), 352), at((cx.fp as u64 + 6400), iota(0), 352), &v0, 352);
	return ;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d3f32bac17ba758(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v59: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v104: R<2>;
	let mut v67: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = fla(cx.fp as u64 + 1280, 4);
			v21 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v21, |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v28, v29, v30, v31, v32) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v33 = any(&v28);
					if v33 {
						v41 = fla(cx.fp as u64 + 1536, 4);
						v42 = i87a7dadd9fd9ab85(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v28, a0, v19, v41);
						v43 = bsl_r(v28, v42, v29);
						v44 = cne_r(v42, splat(0u32 as u32));
						v47 = and_r(v44, cne_r(v43, splat(4294967295u32 as u32)));
						v48 = and_r(v28, v47);
						v49 = any(&v48);
						if v49 {
							(v54, v55, v56, v57, v58) = (v48, splat(0u32 as u32), v30, v31, v32);
							'l10: loop {
								v59 = any(&v54);
								if v59 {
									v62 = clt_r(v55, v43);
									v63 = and_r(v54, v62);
									v64 = any(&v63);
									if v64 {
										'b20: {
											v67 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 1536)) as *const u32).add(16 * r))));
											v71 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v67.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v55).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
											v72 = and_r(v56, splat(7));
											v77 = bsl_w(v63, orr_r(v57, shlv64(v71, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v72), R([vdupq_n_u32(0); 1]))), splat(63)))), v57);
											v79 = ceq_r(v72, splat(7u32 as u32));
											v80 = and_r(v63, v79);
											v81 = any(&v80);
											if v81 {
												v84 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, 0u64, 0u32, v58, v77);
												v85 = bsl_w(v80, v84, v58);
												v86 = bsl_w(v80, splat64(0u64 as u64), v77);
												(v89, v90) = (v86, v85);
												break 'b20;
											} else {
												(v89, v90) = (v77, v58);
												break 'b20;
											}
										}
										if v64 {
											v93 = bsl_r(v63, add_r(v55, splat(1u32 as u32)), v55);
											v95 = bsl_r(v63, add_r(v56, splat(1u32 as u32)), v56);
											(v54, v55, v56, v57, v58) = (v63, v93, v95, v89, v90);
											continue 'l10;
										} else {
											(v28, v29, v30, v31, v32) = (v48, v43, v56, v89, v90);
											continue 'l3;
										}
									} else {
										(v28, v29, v30, v31, v32) = (v48, v43, v56, v57, v58);
										continue 'l3;
									}
								} else {
									(v28, v29, v30, v31, v32) = (v48, v43, v56, v57, v58);
									continue 'l3;
								}
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v37 = cne_r(and_r(v30, splat(7)), splat(0u32 as u32));
					v38 = and_r(v2, v37);
					v39 = any(&v38);
					if v39 {
						v98 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v38, 0u64, 0u32, v32, v31);
						v99 = bsl_w(v38, v98, v32);
						v102 = v99;
						break 'b15;
					} else {
						v102 = v32;
						break 'b15;
					}
				}
				v104 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v102, cat_w(v30, R([vdupq_n_u32(0); 1])));
				v26 = v104;
				break 'b4;
			}
		} else {
			v24 = ide8ecc87bdf20ac3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `wave_filter_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d50259d0d5fe495(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i058b5723d54da12e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d64f142454f2174(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	v4 = k;
	v42 = (l64(a3)[first(&v4)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v4, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 47104);
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v4, v56);
		v58 = bic_r(v4, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(16u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				v122 = fla(cx.fp as u64 + 19968, 144);
				v123 = fla(cx.fp as u64 + 24576, 144);
				v124 = (l64(v71)[first(&v119)] as u64);
				v125 = (l64(v77)[first(&v119)] as u64);
				i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v119, v48, v124, v125);
				v127 = fla(cx.fp as u64 + 44544, 144);
				cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v119, 144);
				cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v119, 144);
				v131 = lda_u32(add64(v71, splat64(4u64 as u64)), v119);
				v132 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v119, v48, v131);
				v133 = i094146a53e234a12(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v119, v122);
				v134 = fla(cx.fp as u64 + 20076, 144);
				v135 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				v136 = (((cx.fp as u64 + 20076).wrapping_add(first(&v119) as u64 * 144)) as *const u32).read_unaligned();
				v137 = ia1701c397be095f6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v119, v122, v136, v90);
				v141 = add64(v132, cat_w(add_r(v133, mul_r(splat(4u32 as u32), v137)), R([vdupq_n_u32(0); 1])));
				v142 = fla(cx.fp as u64 + 20012, 144);
				v143 = ld_u32(((cx.fp as u64 + 20012)) as *const u8, iota(0), 144);
				sta_u32(v141, v119, add_r(v143, v90));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		id5b3771ac2f72854(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `cand_id`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d8597e9cb32de03(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
			v23 = v22;
			v24 = and_r(v0, v23);
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = add64(a1, splat64(12u64 as u64));
				v33 = lda_u32(v32, v25);
				v34 = add64(a1, splat64(8u64 as u64));
				v35 = lda_u32(v34, v25);
				v38 = clt_r(a2, sub_r(v33, v35));
				v39 = and_r(v25, v38);
				v40 = lda_u32(v34, v39);
				v42 = bsl_r(v39, add_r(v40, a2), a2);
				v43 = orr_r(v24, v39);
				v44 = bic_r(v25, v43);
				v45 = any(&v44);
				if v45 {
					v48 = lda_u32(v32, v44);
					v49 = lda_u32(v34, v44);
					v52 = bsl_r(v44, sub_r(a2, sub_r(v48, v49)), a2);
					v54 = lda_u32(add64(a1, splat64(4u64 as u64)), v44);
					(v57, v58, v59, v60, v61, v62) = (v44, v54, v52, splat(v5 as u32), v42, v43);
					'l8: loop {
						'b13: {
							v63 = any(&v57);
							if v63 {
								v68 = lda_u32(a1, v57);
								v69 = cne_r(v58, v68);
								v72 = and_r(v69, cne_r(v58, splat(4294967295u32 as u32)));
								v73 = and_r(v57, v72);
								v74 = any(&v73);
								if v74 {
									'b16: {
										v77 = fla(cx.fp as u64 + 6912, 80);
										v78 = fla(cx.fp as u64 + 9472, 80);
										v79 = (l64(a0)[first(&v73)] as u64);
										v81 = eq64(a0, splat64(v79 as u64));
										v82 = bic_r(v73, v81);
										v83 = any(&v82);
										if v83 {
											i410364107f662e32(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v73, a0, v58);
											v87 = fla(cx.fp as u64 + 22016, 80);
											cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v73, 80);
											break 'b16;
										} else {
											i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v73, v79, v58);
											v91 = fla(cx.fp as u64 + 22016, 80);
											cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v73, 80);
											break 'b16;
										}
									}
									'b19: {
										cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v73, 80);
										v95 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v73, v77);
										v97 = clt_r(v59, v95);
										v98 = and_r(v73, v97);
										v99 = any(&v98);
										if v99 {
											v101 = i2d963562cb6f94d1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v98, a0, v77, v59);
											v102 = lda_u32(v34, v98);
											v104 = clt_r(v101, v102);
											v105 = and_r(v98, v104);
											v106 = bic_r(v98, v104);
											v108 = bsl_r(v106, splat(4294967295u32 as u32), bsl_r(v105, v101, v60));
											v109 = bsl_r(v98, v108, v61);
											v110 = orr_r(v62, v98);
											(v113, v114, v115) = (v110, v108, v109);
											break 'b19;
										} else {
											(v113, v114, v115) = (v62, v60, v61);
											break 'b19;
										}
									}
									v116 = bic_r(v73, v113);
									v118 = bsl_r(v116, sub_r(v59, v95), v59);
									v119 = fla(cx.fp as u64 + 6964, 80);
									v120 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
									v121 = bsl_r(v116, v120, v58);
									(v57, v58, v59, v60, v61, v62) = (v116, v121, v118, v114, v115, v113);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						v65 = bic_r(v44, v62);
						v66 = bsl_r(v65, splat(4294967295u32 as u32), v61);
						v30 = v66;
						break 'b5;
					}
				} else {
					v30 = v42;
					break 'b5;
				}
			} else {
				v30 = a2;
				break 'b5;
			}
		} else {
			v28 = i06aa7d927c0f3886(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `consolidate_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d97d451b1de4c19(cx: Cx) {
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
	i92a65af767fa1122(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

