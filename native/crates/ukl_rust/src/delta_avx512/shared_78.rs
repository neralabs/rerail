//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb6476768c119b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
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
		v8 = (l64(a0)[first(&v1) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			v19 = ia71e92bed91b8be6(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
			(v25, v26, v27) = (v1, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v28 = any(&v25);
					if v28 {
						v34 = clt_r(v26, v19);
						v35 = and_r(v25, v34);
						v36 = any(&v35);
						if v36 {
							v39 = fla((cx.fp as u64).wrapping_add(9984), 8);
							{ let i = words1(iota(0)); stj_u64(v35, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v41 = (words1(v26)[first(&v35) & 15] as u32);
							v42 = i62a2b9bd0fadc2d4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v35, a0, a1, a2, v41, v39);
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
			v21 = id7bd660a587b1b10(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, a2);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd52b7c67c9d701(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v3: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v55: R<2>;
	'b3: {
		v3 = k;
		v12 = fla((cx.fp as u64).wrapping_add(7168), 248);
		{ let i = words1(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v14 = fla((cx.fp as u64).wrapping_add(7176), 248);
		{ let i = words1(iota(0)); stj_u64(v3, add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64)), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(7184), 248);
		v22 = lda_u64(add64(a1, splat64(336u64 as u64)), v3);
		{ let i = words1(iota(0)); stj_u32(v3, (lo::<1, 2>(v22)), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v25 = fla((cx.fp as u64).wrapping_add(7188), 248);
		v27 = lda_u32(add64(a0, splat64(212u64 as u64)), v3);
		v28 = fla((cx.fp as u64).wrapping_add(15104), 64);
		v29 = (l64(a1)[first(&v3) & 15] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			iac65ed64d893059b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, v27);
			v36 = fla((cx.fp as u64).wrapping_add(28672), 64);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		} else {
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v29, v27);
			v40 = fla((cx.fp as u64).wrapping_add(28672), 64);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		}
	}
	v44 = ld_u32(((cx.fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words1(iota(0)); stj_u32(v3, v44, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(7192), 248);
	v48 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v50 = lda_u32(add64(v48, splat64(12u64 as u64)), v3);
	{ let i = words1(iota(0)); stj_u8(v3, and_r(cne_r(v50, splat(0u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	v55 = fla((cx.fp as u64).wrapping_add(17408), 248);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(7168), &v3, 248);
	return ;
}

/// `consolidate_encplan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifffa2730f467ddf5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	v3 = k;
	v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
	v13 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v3, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
	v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
	v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
	v24 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v3, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
	v27 = (((v17 as u64)) as *const u32).read_unaligned();
	v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v27);
	v29 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v31);
	v33 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
	v35 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v37 = lda_u32(add64(v35, splat64(4u64 as u64)), v3);
	v38 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v32 as u64), v10, v37);
	v40 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
	v44 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v46 = lda_u32(add64(v44, splat64(8u64 as u64)), v3);
	v48 = cne_r(v46, splat(0u32 as u32));
	v49 = bic_r(v3, v48);
	v50 = fla((cx.fp as u64).wrapping_add(25700), 104);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
	v53 = cne_r(v51, splat(0u32 as u32));
	v54 = bic_r(v49, v53);
	return bsl_r(v49, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
}

