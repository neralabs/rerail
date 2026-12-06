//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6abcb4e8029b0821(cx: Cx) {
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
	i330cd695d68228bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_drawn`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ad465118a400340(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) {
	let mut v4: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	i563c9b82344092db(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 1])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<1, 2>(bsl_w(v4, { let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
		v34 = add_r(a1, splat(24u32 as u32));
		v35 = add_r(v34, splat(v20 as u32));
		v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 1])));
		v38 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
		v39 = add_r(v34, v33);
		v41 = add64(splat64(a0 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
		v42 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v39), 1);
		{ let i = words1(v35); stj_u8(v4, v42, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		{ let i = words1(v39); stj_u8(v4, v38, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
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

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b7275070fe00267(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ife332af4612aac73(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = ife332af4612aac73(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = if29691db99f53473(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b8eb1bbec1e9472(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b9c2cda18f58272(cx: Cx) {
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
	ie6a1a354f66a0d41(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6be12497e021f021(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v142 = ic86963c1a38c1215(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6be49fed2c986336(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (cx.fp as u64).wrapping_add(7424);
	v13 = (cx.fp as u64).wrapping_add(14336);
	i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, false);
	v15 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v24);
	v26 = (cx.fp as u64).wrapping_add(23296);
	i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v25, v21);
	v28 = (cx.fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v31);
	v33 = if5cd148277cb0246(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v36 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v35);
	v38 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v40 = id96895c0de72612a(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c10375c1052d331(cx: Cx) {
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
	ia2a352aa61a95401(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c1ccd8afc557e80(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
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
			v29 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, splat(a2 as u32))); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `wv_pcol`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c1e89099c46e580(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(268u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 1]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(284u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(a1 as u32)));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c3a6102de66210b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v100: R<1>;
	let mut v123: bool;
	let mut v128: R<1>;
	'b5: {
		v6 = k;
		v24 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = id97c161b2936e8f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 1]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<1, 2>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 1]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<1, 2>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, a0, v72, v73, 32u32);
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
						v102 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v109 = bsl_r(v64, ceq_r((lo::<1, 2>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v111, a0, v102, a4, 64u32);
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
			{ let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v39); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c5f1523137229b2(cx: Cx) {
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
	i03407ca0efb627e8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ch_kkind`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c9fc235f684a72a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v14 = cne_r(a2, splat(4294967295u32 as u32));
		v17 = and_r(v14, splat(if ((a3 < 64u32)) { u32::MAX } else { 0 }));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v17);
		v20 = add_r(a2, splat(1688u32 as u32));
		v21 = 8u32.wrapping_mul(a3);
		v22 = add_r(v20, splat(v21 as u32));
		v25 = ld_u64(base_on(&v18, 0u64.wrapping_add((a1 as u64))), ix_on(v18, v22), 1);
		v26 = any(&v19);
		if v26 {
			v28 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v19, a0, v13, a4, 4u32);
			v29 = bsl_w(v19, v28, v25);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v25;
			break 'b3;
		}
	}
	return v32;
}

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd952ffc5ec91e5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i9e22a02ac60a1a60(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
				v33 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
				v40 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v42 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v40.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = any(&v44);
				if v45 {
					v51 = iad0e34ac31a6cb4c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v44, a0, a1, a2, a3, a4);
					v53 = bsl_r(v44, ceq_r(v51, splat(4294967295u32 as u32)), v42);
					v56 = v53;
					break 'b6;
				} else {
					v56 = v42;
					break 'b6;
				}
			}
			v57 = v56;
			v58 = bic_r(v1, v57);
			v60 = orr_r(v31, bsl_r(v58, splat(0u32 as u32), splat(2147483648u32 as u32)));
			v49 = v60;
			break 'b5;
		} else {
			v47 = i66c2f5ef4b5abde8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ce0568925f38081(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v25: bool;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u64;
	let mut v43: bool;
	let mut v46: bool;
	let mut v34: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v10 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v10);
		if ((v12 < v13)) {
			(v16, v17) = (v12, v13);
			'l3: loop {
				'b9: {
					v19 = v16.wrapping_add(v17).checked_div(2u32).unwrap_or(0);
					v20 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, v10, 0u32, v19, 0u32, 0u64);
					if ((((v20 as i64)) < a1)) {
						v29 = v19.wrapping_add(1u32);
						(v32, v33) = (v29, v17);
						break 'b9;
					} else {
						(v32, v33) = (v16, v19);
						break 'b9;
					}
				}
				v34 = any(&v1);
				if v34 {
					if ((v32 < v33)) {
						(v16, v17) = (v32, v33);
						continue 'l3;
					} else {
						v24 = v32;
						break 'b4;
					}
				} else {
					v24 = v32;
					break 'b4;
				}
			}
		} else {
			v24 = v12;
			break 'b4;
		}
	}
	'b10: {
		v25 = (v24 < v13);
		if v25 {
			v41 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, v10, 0u32, v24, 0u32, 0u64);
			v43 = (((v41 as i64)) == a1);
			v46 = v43;
			break 'b10;
		} else {
			v46 = v25;
			break 'b10;
		}
	}
	'b17: {
		if v46 {
			v50 = v24;
			break 'b17;
		} else {
			v50 = 4294967295u32;
			break 'b17;
		}
	}
	return v50;
}

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d161f7a445294e7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: R<1>;
	let mut v173: u32;
	let mut v176: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 7] as u64);
				v71 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(v45 as u32));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(34816), 216);
								v149 = (l64(v146)[first(&v115) & 7] as u64);
								i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v142, v145, false);
								v151 = (cx.fp as u64).wrapping_add(66560);
								cpy(at((cx.fp as u64).wrapping_add(34816), iota(0), 216), [(v151 as u64); 8], &v115, 216);
								v154 = ld_u32(((cx.fp as u64).wrapping_add(34816).wrapping_add(212u64)) as *const u8, iota(0), 216);
								v155 = bsl_r(v115, v154, v85);
								v156 = fla((cx.fp as u64).wrapping_add(41728), 64);
								v157 = v142.wrapping_add(4u64);
								v158 = (((v157 as u64)) as *const u32).read_unaligned();
								v159 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v158);
								v160 = (words1(v155)[first(&v115) & 7] as u32);
								v161 = fla((cx.fp as u64).wrapping_add(43776), 64);
								i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v159, v160);
								v163 = (cx.fp as u64).wrapping_add(49664);
								cpy(at((cx.fp as u64).wrapping_add(43776), iota(0), 64), [(v163 as u64); 8], &v115, 64);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v166 = (((v157 as u64)) as *const u32).read_unaligned();
								v167 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v166);
								(v170, v171) = (v160, v155);
								break 'b25;
							} else {
								(v170, v171) = (v45, v85);
								break 'b25;
							}
						}
						v173 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v170 as u32)))[first(&v62) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v173);
						if v63 {
							v176 = v84.wrapping_add(1u32);
							if v63 {
								if ((v176 < v48)) {
									(v84, v85) = (v176, v171);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d2129a8c0494ad0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v142 = i5507f057043c2dd2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d2bef11d51bbf9a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `wave_source_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d720f4f12517765(cx: Cx) {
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
	i3b0dbf50ed5fc3e3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d9bd31146c082b1(cx: Cx, k: R<1>, a0: u64, a1: i64) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i497bde21bc0d08c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, splat64(a1 as u64)), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `wv_px_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6db07bd0b30f4ab0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v53: bool;
	let mut v56: bool;
	let mut v59: bool;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v91: u32;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v74: bool;
	let mut v77: bool;
	let mut v80: bool;
	let mut v86: bool;
	let mut v84: bool;
	let mut v87: bool;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		if ((0u32 <= a3)) {
			(v18, v19, v20) = (0u32, v11, v15);
			'l3: loop {
				'b9: {
					v21 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v3, a0, v18);
					v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v33 = (1u32 < v32);
					if v33 {
						v53 = (v18 < a3);
						if v53 {
							v56 = v53;
							break 'b9;
						} else {
							v59 = (1u32 < a4);
							v56 = v59;
							break 'b9;
						}
					} else {
						v56 = v33;
						break 'b9;
					}
				}
				'b13: {
					if v56 {
						(v42, v43, v44) = (1u32, v19, v20);
						'l12: loop {
							'b18: {
								v45 = ib9772d7eaa330fe0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v3, a0, a1, a2, v18, v42);
								if ((v45 == a5)) {
									v63 = orr_r(v43, v3);
									(v66, v67) = (v63, false);
									break 'b18;
								} else {
									(v66, v67) = (v43, v44);
									break 'b18;
								}
							}
							v68 = bic_r(v3, v66);
							v69 = any(&v68);
							if v69 {
								v71 = v42.wrapping_add(1u32);
								if v69 {
									'b31: {
										v74 = (v71 < v32);
										if v74 {
											'b32: {
												v77 = (v18 < a3);
												if v77 {
													v86 = v77;
													break 'b32;
												} else {
													v84 = if any(&v68) { ((v71 < a4)) } else { v77 };
													v86 = v84;
													break 'b32;
												}
											}
											v87 = if any(&v68) { v86 } else { v74 };
											v80 = v87;
											break 'b31;
										} else {
											v80 = v74;
											break 'b31;
										}
									}
									if v80 {
										(v42, v43, v44) = (v71, v66, v67);
										continue 'l12;
									} else {
										(v48, v49) = (v66, v67);
										break 'b13;
									}
								} else {
									(v48, v49) = (v66, v67);
									break 'b13;
								}
							} else {
								(v48, v49) = (v66, v67);
								break 'b13;
							}
						}
					} else {
						(v48, v49) = (v19, v20);
						break 'b13;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = any(&v50);
				if v51 {
					v91 = v18.wrapping_add(1u32);
					if v51 {
						if ((v91 <= a3)) {
							(v18, v19, v20) = (v91, v48, v49);
							continue 'l3;
						} else {
							(v35, v36) = (v48, v49);
							break 'b4;
						}
					} else {
						(v35, v36) = (v48, v49);
						break 'b4;
					}
				} else {
					(v35, v36) = (v48, v49);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v11, v15);
			break 'b4;
		}
	}
	v37 = bic_r(v3, v35);
	return (if any(&v37) { true } else { v36 });
}

/// `po_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6db104751f5932bb(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
		v32 = (cx.fp as u64).wrapping_add(8624);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64).wrapping_add(8628);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64).wrapping_add(8632);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64).wrapping_add(8636);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64).wrapping_add(8640);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64).wrapping_add(8644);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64).wrapping_add(8648);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64).wrapping_add(8652);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64).wrapping_add(8656);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64).wrapping_add(15360);
	core::ptr::copy((v30 as u64) as *const u8, (v104 as u64) as *mut u8, 216);
	return ;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e0200704fc59183(cx: Cx) {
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
	i4e284a36ebe39323(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_first2`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e28e2a1604ba5e1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v33: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		if ((a1 == 4294967295u32)) {
			v33 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 368);
			v12 = fla((cx.fp as u64).wrapping_add(37632), 368);
			v13 = fla((cx.fp as u64).wrapping_add(49408), 368);
			i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1, a0, splat(a1 as u32));
			v15 = fla((cx.fp as u64).wrapping_add(91136), 368);
			cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49408), &v1, 368);
			v18 = fla((cx.fp as u64).wrapping_add(37936), 368);
			{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(37936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v20 = fla((cx.fp as u64).wrapping_add(37912), 368);
			{ let i = words1(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(37912)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v22 = fla((cx.fp as u64).wrapping_add(37896), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(37896)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v24 = fla((cx.fp as u64).wrapping_add(37904), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(37904)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v26 = fla((cx.fp as u64).wrapping_add(61440), 368);
			cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(37632), &v1, 368);
			v28 = fla((cx.fp as u64).wrapping_add(18176), 368);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v1, 368);
			v31 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, v11);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e306d860ca3fac0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v45: R<2>;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	v1 = k;
	v16 = fla((cx.fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v23 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v25 = i38b8ab5bd56eb9ae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v23)));
	v31 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v37 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v39 = i38b8ab5bd56eb9ae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v37)));
	v45 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v51 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v57 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v59 = i38b8ab5bd56eb9ae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v57)));
	v60 = fla((cx.fp as u64).wrapping_add(25344), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v25, v31), |j| (((cx.fp as u64).wrapping_add(25344)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(25352), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v39, v45), |j| (((cx.fp as u64).wrapping_add(25352)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(25360), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v59, |j| (((cx.fp as u64).wrapping_add(25360)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(25368), 176);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(25368)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = fla((cx.fp as u64).wrapping_add(25376), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(25376)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v74 = ld_u64(((cx.fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	i02499b24c0ed6850(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((cx.fp as u64).wrapping_add(31232), 176);
	cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((cx.fp as u64).wrapping_add(6688), 176);
	{ let i = words1(iota(0)); stj_u64(v1, a4, |j| (((cx.fp as u64).wrapping_add(6688)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v84 = fla((cx.fp as u64).wrapping_add(17920), 176);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `src_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e8a707a930a5f49(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v59: R<1>;
	let mut v64: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v97: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v68: R<1>;
	v0 = k;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v21 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33) = (v0, v14, v23);
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = clt_r(v32, v29);
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v45 = ceq_r(v32, v16);
						v46 = and_r(v40, v45);
						v47 = bic_r(v40, v46);
						v48 = any(&v47);
						if v48 {
							v53 = clt_r(sub_r(v29, v32), a4);
							v54 = bic_r(v47, v53);
							v56 = bsl_r(v54, add_r(v32, a4), v29);
							(v61, v62, v63) = (v47, v32, v56);
							'l9: loop {
								'b17: {
									v64 = any(&v61);
									if v64 {
										v71 = clt_r(v62, v63);
										v72 = and_r(v61, v71);
										v73 = any(&v72);
										if v73 {
											v77 = R(core::array::from_fn(|r| vshlq_u32(add_r(v62, v63).0[r], vdupq_n_s32(-1))));
											v82 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v77)), R([vdupq_n_u32(0); 1]))), v72);
											v83 = i83958b09b440f23c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, a0, v82, v21);
											v84 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v21)));
											v90 = and_r(v72, v89);
											v91 = bic_r(v72, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v62);
											v94 = bsl_r(v91, v77, v63);
											(v61, v62, v63) = (v72, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v68 = bsl_r(v47, add_r(v33, sub_r(v62, v32)), v33);
								v59 = v68;
								break 'b10;
							}
						} else {
							v59 = v33;
							break 'b10;
						}
					}
					if v41 {
						v97 = add_r(v32, a4);
						(v31, v32, v33) = (v40, v97, v59);
						continue 'l1;
					} else {
						v36 = v59;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ef73ca5aaa79228(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v142 = i6be49fed2c986336(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f8f30c2d7934d59(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: i64;
	let mut v15: bool;
	let mut v17: bool;
	let mut v20: i64;
	let mut v24: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	'b5: {
		v1 = k;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = i9a19acb0a5edad66(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, a2);
		v15 = (v9 == 0u32);
		if v15 {
			'b6: {
				v17 = (v11 >= 3u32);
				if v17 {
					v24 = v15;
					break 'b6;
				} else {
					v24 = v17;
					break 'b6;
				}
			}
			'b9: {
				if v24 {
					v27 = i7a86c4c4b7d95ef5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v1, a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = i93772844712ac6e2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `ic_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fa51ca3cfaf99e0(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: i64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v91: u32;
	let mut v92: u32;
	let mut v98: u32;
	let mut v151: bool;
	let mut v94: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v161: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v215: u64;
	let mut v216: u64;
	let mut v217: u32;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v122: u64;
	let mut v163: i64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: i64;
	let mut v169: u64;
	let mut v170: i64;
	let mut v174: u64;
	let mut v178: i64;
	let mut v180: i64;
	let mut v181: i64;
	let mut v183: i64;
	let mut v188: u64;
	let mut v241: u64;
	let mut v349: u64;
	let mut v111: bool;
	let mut v124: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v144: i64;
	let mut v146: u64;
	let mut v149: u64;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v196: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v208: u64;
	let mut v210: u64;
	let mut v213: u64;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: u32;
	let mut v249: u64;
	let mut v253: u64;
	let mut v255: u64;
	let mut v256: u64;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v354: u32;
	let mut v357: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v364: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v372: u64;
	let mut v375: u64;
	let mut v378: u64;
	let mut v275: u64;
	let mut v383: u64;
	let mut v277: u32;
	let mut v279: u32;
	let mut v280: u32;
	let mut v283: u64;
	let mut v287: u64;
	let mut v289: u64;
	let mut v290: u64;
	let mut v295: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v307: u64;
	let mut v310: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v391: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v398: u64;
	let mut v405: i64;
	let mut v407: u64;
	let mut v410: u64;
	let mut v315: u64;
	let mut v317: u32;
	let mut v319: u32;
	let mut v320: u32;
	let mut v323: u64;
	let mut v327: u64;
	let mut v329: u64;
	let mut v330: u64;
	let mut v335: u64;
	let mut v337: i64;
	let mut v339: i64;
	let mut v341: u64;
	let mut v344: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = v36;
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					'b18: {
						v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						if ((v85.wrapping_sub(0u32) > 1u32)) {
							(v91, v92) = (0u32, v85);
							'l17: loop {
								'b34: {
									v94 = v91.wrapping_add(v92).checked_div(2u32).unwrap_or(0);
									v95 = i64f2ca01566bcf6c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0, v94);
									if ((v95 <= a1)) {
										(v109, v110) = (v92, v94);
										break 'b34;
									} else {
										(v109, v110) = (v94, v91);
										break 'b34;
									}
								}
								v111 = any(&v17);
								if v111 {
									if ((v109.wrapping_sub(v110) > 1u32)) {
										(v91, v92) = (v110, v109);
										continue 'l17;
									} else {
										v98 = v110;
										break 'b18;
									}
								} else {
									v98 = v110;
									break 'b18;
								}
							}
						} else {
							v98 = 0u32;
							break 'b18;
						}
					}
					'b35: {
						v99 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
						v100 = (v98 as u64);
						v101 = (v32 as u64);
						v102 = v100.wrapping_mul(v101);
						if ((v32 == 0u32)) {
							v122 = 0u64;
							break 'b35;
						} else {
							if ((v32 >= 64u32)) {
								v146 = (!0u64);
								v122 = v146;
								break 'b35;
							} else {
								v149 = 1u64.wrapping_shl(v101 as u32).wrapping_sub(1u64);
								v122 = v149;
								break 'b35;
							}
						}
					}
					v124 = (v102.wrapping_shr(6u64 as u32) as u32);
					v126 = (((v102 & 63u64)) as u32);
					v127 = 8u32.wrapping_mul(v124);
					v130 = (((v99.wrapping_add(((v127 as u64))) as u64)) as *const u64).read_unaligned();
					v134 = (((v99.wrapping_add(((v127.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v136 = v130.wrapping_shr(((v126 as u64)) as u32);
					v137 = v134.wrapping_shl(1u64 as u32);
					v144 = v36.wrapping_add(((((((v136 | v137.wrapping_shl(((63u32.wrapping_sub(v126) as u64)) as u32))) & v122)) as i64)));
					v42 = v144;
					break 'b3;
				} else {
					if ((v30 == 3u32)) {
						'b27: {
							v151 = (v32 == 0u32);
							if v151 {
								v161 = 0u64;
								break 'b27;
							} else {
								'b38: {
									v156 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v157 = (a1 as u64);
									v158 = (v32 as u64);
									v159 = v157.wrapping_mul(v158);
									if v151 {
										v188 = 0u64;
										break 'b38;
									} else {
										if ((v32 >= 64u32)) {
											v210 = (!0u64);
											v188 = v210;
											break 'b38;
										} else {
											v213 = 1u64.wrapping_shl(v158 as u32).wrapping_sub(1u64);
											v188 = v213;
											break 'b38;
										}
									}
								}
								v190 = (v159.wrapping_shr(6u64 as u32) as u32);
								v192 = (((v159 & 63u64)) as u32);
								v193 = 8u32.wrapping_mul(v190);
								v196 = (((v156.wrapping_add(((v193 as u64))) as u64)) as *const u64).read_unaligned();
								v200 = (((v156.wrapping_add(((v193.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v202 = v196.wrapping_shr(((v192 as u64)) as u32);
								v203 = v200.wrapping_shl(1u64 as u32);
								v208 = (((v202 | v203.wrapping_shl(((63u32.wrapping_sub(v192) as u64)) as u32))) & v188);
								v161 = v208;
								break 'b27;
							}
						}
						v163 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v164 = (v163 as u64);
						v165 = (a1 as u64);
						v166 = (v164 as i64);
						v169 = v165.wrapping_mul(((((v166 as u32)) as u64)));
						v170 = (a1 as i64);
						v174 = ((v170.wrapping_mul(v166.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v178 = v36.wrapping_add(((v174.wrapping_add(v169.wrapping_shr(16u64 as u32)) as i64)));
						v180 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v181 = v178.wrapping_add(v180);
						v183 = v181.wrapping_add(((v161 as i64)));
						v42 = v183;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b41: {
								v215 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v216 = (v215 as u64);
								v217 = a1.wrapping_shr(7u32 as u32);
								v219 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v220 = (v219 as u64);
								v221 = (v32 as u64);
								v226 = v220.wrapping_mul(v221).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v227 = (v216 as u64);
								v228 = (v217 as u64);
								v229 = v228.wrapping_mul(v221);
								if ((v32 == 0u32)) {
									v241 = 0u64;
									break 'b41;
								} else {
									if ((v32 >= 64u32)) {
										v267 = (!0u64);
										v241 = v267;
										break 'b41;
									} else {
										v270 = 1u64.wrapping_shl(v221 as u32).wrapping_sub(1u64);
										v241 = v270;
										break 'b41;
									}
								}
							}
							'b55: {
								v243 = (v229.wrapping_shr(6u64 as u32) as u32);
								v245 = (((v229 & 63u64)) as u32);
								v246 = 8u32.wrapping_mul(v243);
								v249 = (((v227.wrapping_add(((v246 as u64))) as u64)) as *const u64).read_unaligned();
								v253 = (((v227.wrapping_add(((v246.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v255 = v249.wrapping_shr(((v245 as u64)) as u32);
								v256 = v253.wrapping_shl(1u64 as u32);
								v261 = (((v255 | v256.wrapping_shl(((63u32.wrapping_sub(v245) as u64)) as u32))) & v241);
								v262 = (v34 as u64);
								v264 = v226.wrapping_add(v228.wrapping_mul(v262));
								if ((v34 == 0u32)) {
									v275 = 0u64;
									break 'b55;
								} else {
									if ((v34 >= 64u32)) {
										v307 = (!0u64);
										v275 = v307;
										break 'b55;
									} else {
										v310 = 1u64.wrapping_shl(v262 as u32).wrapping_sub(1u64);
										v275 = v310;
										break 'b55;
									}
								}
							}
							'b63: {
								v277 = (v264.wrapping_shr(6u64 as u32) as u32);
								v279 = (((v264 & 63u64)) as u32);
								v280 = 8u32.wrapping_mul(v277);
								v283 = (((v227.wrapping_add(((v280 as u64))) as u64)) as *const u64).read_unaligned();
								v287 = (((v227.wrapping_add(((v280.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v289 = v283.wrapping_shr(((v279 as u64)) as u32);
								v290 = v287.wrapping_shl(1u64 as u32);
								v295 = (((v289 | v290.wrapping_shl(((63u32.wrapping_sub(v279) as u64)) as u32))) & v275);
								v297 = (((v295 & 127u64)) as u32);
								v298 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v299 = v295.wrapping_shr(7u64 as u32);
								v301 = (((a1 & 127u32)) as u64);
								v302 = (v297 as u64);
								v304 = v299.wrapping_add(v301.wrapping_mul(v302));
								if ((v297 == 0u32)) {
									v315 = 0u64;
									break 'b63;
								} else {
									if ((v297 >= 64u32)) {
										v341 = (!0u64);
										v315 = v341;
										break 'b63;
									} else {
										v344 = 1u64.wrapping_shl(v302 as u32).wrapping_sub(1u64);
										v315 = v344;
										break 'b63;
									}
								}
							}
							v317 = (v304.wrapping_shr(6u64 as u32) as u32);
							v319 = (((v304 & 63u64)) as u32);
							v320 = 8u32.wrapping_mul(v317);
							v323 = (((v298.wrapping_add(((v320 as u64))) as u64)) as *const u64).read_unaligned();
							v327 = (((v298.wrapping_add(((v320.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v329 = v323.wrapping_shr(((v319 as u64)) as u32);
							v330 = v327.wrapping_shl(1u64 as u32);
							v335 = (((v329 | v330.wrapping_shl(((63u32.wrapping_sub(v319) as u64)) as u32))) & v315);
							v337 = v36.wrapping_add(((v261 as i64)));
							v339 = v337.wrapping_add(((v335 as i64)));
							v42 = v339;
							break 'b3;
						} else {
							'b44: {
								v232 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v233 = (a1 as u64);
								v234 = (v34 as u64);
								v235 = v233.wrapping_mul(v234);
								if ((v34 == 0u32)) {
									v349 = 0u64;
									break 'b44;
								} else {
									if ((v34 >= 64u32)) {
										v375 = (!0u64);
										v349 = v375;
										break 'b44;
									} else {
										v378 = 1u64.wrapping_shl(v234 as u32).wrapping_sub(1u64);
										v349 = v378;
										break 'b44;
									}
								}
							}
							'b58: {
								v351 = (v235.wrapping_shr(6u64 as u32) as u32);
								v353 = (((v235 & 63u64)) as u32);
								v354 = 8u32.wrapping_mul(v351);
								v357 = (((v232.wrapping_add(((v354 as u64))) as u64)) as *const u64).read_unaligned();
								v361 = (((v232.wrapping_add(((v354.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v363 = v357.wrapping_shr(((v353 as u64)) as u32);
								v364 = v361.wrapping_shl(1u64 as u32);
								v369 = (((v363 | v364.wrapping_shl(((63u32.wrapping_sub(v353) as u64)) as u32))) & v349);
								v370 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v371 = (v32 as u64);
								v372 = v369.wrapping_mul(v371);
								if ((v32 == 0u32)) {
									v383 = 0u64;
									break 'b58;
								} else {
									if ((v32 >= 64u32)) {
										v407 = (!0u64);
										v383 = v407;
										break 'b58;
									} else {
										v410 = 1u64.wrapping_shl(v371 as u32).wrapping_sub(1u64);
										v383 = v410;
										break 'b58;
									}
								}
							}
							v385 = (v372.wrapping_shr(6u64 as u32) as u32);
							v387 = (((v372 & 63u64)) as u32);
							v388 = 8u32.wrapping_mul(v385);
							v391 = (((v370.wrapping_add(((v388 as u64))) as u64)) as *const u64).read_unaligned();
							v395 = (((v370.wrapping_add(((v388.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v397 = v391.wrapping_shr(((v387 as u64)) as u32);
							v398 = v395.wrapping_shl(1u64 as u32);
							v405 = v36.wrapping_add(((((((v397 | v398.wrapping_shl(((63u32.wrapping_sub(v387) as u64)) as u32))) & v383)) as i64)));
							v42 = v405;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fd89e18327500e0(cx: Cx) {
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
	i0ad28c65da1bb688(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ch_fn_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70260f5eed751f70(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v0, 0u32, splat(v10 as u32), v4);
			'l3: loop {
				'b7: {
					v31 = 1200u32.wrapping_add(16u32.wrapping_mul(v27));
					v35 = lda_u32(add64(a0, splat64(((v31.wrapping_add(0u32) as u64)) as u64)), v26);
					v36 = cne_r(v35, splat(0u32 as u32));
					v39 = and_r(v36, eq64(cat_w(v35, R([vdupq_n_u32(0); 1])), a1));
					v40 = v39;
					v41 = and_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, splat64(((v31.wrapping_add(4u32) as u64)) as u64)), v41);
						v54 = bsl_r(v41, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), a2), v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				'b12: {
					v58 = v57;
					v59 = and_r(v26, v58);
					v60 = bsl_r(v59, splat(v27 as u32), v28);
					v61 = orr_r(v29, v59);
					v62 = bic_r(v26, v61);
					v63 = any(&v62);
					if v63 {
						v65 = v27.wrapping_add(1u32);
						if v63 {
							if ((v65 < 99u32)) {
								(v26, v27, v28, v29) = (v62, v65, v60, v61);
								continue 'l3;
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
				v44 = bic_r(v0, v61);
				v45 = bsl_r(v44, splat(4294967295u32 as u32), v60);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = ibc16e714f0e02262(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

