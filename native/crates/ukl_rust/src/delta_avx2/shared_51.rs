//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_page_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccaa42c337303e52(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: u64;
	let mut v73: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<1, 2>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
		v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v44 = bsl_w(v43, v40, splat64(a2 as u64));
		v46 = eq64(v44, splat64(0u64 as u64));
		v47 = and_r(v32, v46);
		v48 = orr_r(v31, v47);
		v49 = bic_r(v32, v48);
		v50 = any(&v49);
		if v50 {
			v53 = a0.wrapping_add(40u64);
			v55 = mul64(mul64(splat64(2u64 as u64), v40), v44);
			v57 = sub64(v55, mul64(v44, v44));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v58 as u64), v57))[last(&v49)] as u64));
			v61 = lo::<1, 2>(v44);
			v62 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			{ let i = words1(v28); stj_u32(v49, sub_r(v62, v61), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			v67 = ceq_r(v65, splat(0u32 as u32));
			v68 = and_r(v49, v67);
			v69 = any(&v68);
			if v69 {
				v72 = a0.wrapping_add(32u64);
				v73 = (((v72 as u64)) as *const u64).read_unaligned();
				(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_sub(1u64));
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
}

/// `probe_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccb4c8f8f4110ac9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v6 = fla((cx.fp as u64).wrapping_add(6400), 352);
		v7 = fla((cx.fp as u64).wrapping_add(17664), 352);
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
			v15 = fla((cx.fp as u64).wrapping_add(57856), 352);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(57856), &v0, 352);
			break 'b3;
		} else {
			i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, v8, a1);
			v19 = fla((cx.fp as u64).wrapping_add(57856), 352);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(57856), &v0, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v0, 352);
	v23 = fla((cx.fp as u64).wrapping_add(6700), 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6680), 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(6664), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(29184), 352);
	cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(6400), &v0, 352);
	return ;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccc020ae1037bdae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v69: R<1>;
	let mut v81: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v17 = (l64(a0)[first(&v2) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a1)[first(&v2) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a2)[first(&v2) & 7] as u64);
		v28 = eq64(a2, splat64(v26 as u64));
		v29 = bic_r(v2, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			'b7: {
				v33 = i4e11b528e272a16f(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v35 = lo::<1, 2>(shr64(v33, (32u64 as u32) % 64));
				v36 = lo::<1, 2>(v33);
				v41 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v44 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v41)), v36);
				v45 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v35, v44, 1u32);
				v46 = lo::<1, 2>(v45);
				v47 = cge_r(v46, splat(240u32 as u32));
				v50 = and_r(v47, cne_r(v46, splat(255u32 as u32)));
				v51 = bic_r(v2, v50);
				v53 = bsl_r(v51, splat(0u32 as u32), sub_r(v46, splat(239u32 as u32)));
				v54 = sub_r(a3, v53);
				v56 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v35, sub_r(v44, v53), 1u32);
				v57 = lo::<1, 2>(v56);
				v59 = ceq_r(v57, splat(255u32 as u32));
				v60 = and_r(v2, v59);
				v61 = any(&v60);
				if v61 {
					(v78, v79, v80) = (v60, v60, splat(v7 as u32));
					'l6: loop {
						v81 = any(&v78);
						if v81 {
							v83 = iota(cx.lid0 % 32);
							v84 = (words1(v83)[first(&v78) & 7] as u32);
							v86 = ceq_r(v83, splat(v84 as u32));
							v87 = and_r(v78, v86);
							v88 = (l64(a0)[first(&v87) & 7] as u64);
							v89 = (l64(a1)[first(&v87) & 7] as u64);
							v90 = (l64(a2)[first(&v87) & 7] as u64);
							v91 = (words1(v54)[first(&v87) & 7] as u32);
							v92 = id18152694c724a13(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v87, v88, v89, v90, 4u32, v91);
							v93 = bsl_r(v87, v92, v80);
							v94 = bic_r(v78, v87);
							(v78, v79, v80) = (v94, v87, v93);
							continue 'l6;
						} else {
							v96 = bsl_r(v60, v80, v57);
							v69 = v96;
							break 'b7;
						}
					}
				} else {
					v69 = v57;
					break 'b7;
				}
			}
			v70 = ceq_r(v69, splat(0u32 as u32));
			v73 = orr_r(v70, cgt_r(v69, v54));
			v74 = bic_r(v2, v73);
			v76 = bsl_r(v74, sub_r(v54, v69), splat(4294967295u32 as u32));
			v65 = v76;
			break 'b5;
		} else {
			v63 = i07ce96e2d70c12d6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, v21, v26, a3);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `cache_open_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd383b76a7da07c2(cx: Cx) {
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
	i19ccb37b177b4252(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd57392b283eeafe(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ld_u32(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdad806456167e73(cx: Cx) {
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
	i9b6d7fcb0ff6bd32(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdb0278c2f9aa2d6(cx: Cx) {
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
	i6d7fc51e7c4d83c7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice1452b86965f4ae(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = i54614687f4c1d79a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v7, v15, a2);
	return v16;
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice7e62389eb2b8cb(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `wv_crows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icecd4b974ad6b926(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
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

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf5d588bb09b072e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: i64;
	let mut v87: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v78: R<1>;
	let mut v120: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v122: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v190: bool;
	let mut v147: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v192: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v219: R<1>;
	let mut v226: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v233: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v241: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v182: R<1>;
	let mut v256: R<1>;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ied8a8537989d30a7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v78 = bsl_r(v73, add_r(v50, splat(1u32 as u32)), v50);
										(v49, v50, v51, v52) = (v73, v78, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v81 = lda_u64(a1, v46);
					v82 = lda_u64(a1, v46);
					v85 = (((112u32 & ((!7u32)))) as i64);
					v87 = lda_u32(add64(v82, splat64(112u64 as u64)), v46);
					v93 = add64(v81, cat_w((lo::<1, 2>(add64(splat64(v85 as u64), mul64(sx64(v87), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
					v95 = lda_u32(add64(v93, splat64(0u64 as u64)), v46);
					v97 = lda_u32(add64(v93, splat64(4u64 as u64)), v46);
					v99 = cne_r(v97, splat(0u32 as u32));
					v100 = and_r(v46, v99);
					v101 = any(&v100);
					if v101 {
						v105 = lda_u16(add64(v93, splat64(8u64 as u64)), v100);
						v106 = v105;
						v107 = i669bc75235455443(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v100, a0, a2, v106);
						v108 = lda_u32(v22, v100);
						v109 = lda_u32(v20, v100);
						(v117, v118, v119) = (v100, v108, v109);
						'l19: loop {
							'b27: {
								v120 = any(&v117);
								if v120 {
									v125 = clt_r(v118, v119);
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(v118, v119).0[r], vdupq_n_s32(-1))));
										v132 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v126, a1, v131, v106);
										v134 = lt64s(v132, v107);
										v135 = and_r(v126, v134);
										v136 = bic_r(v126, v134);
										v138 = bsl_r(v135, add_r(v131, splat(1u32 as u32)), v118);
										v139 = bsl_r(v136, v131, v119);
										v140 = bic_r(v126, v44);
										(v117, v118, v119) = (v140, v138, v139);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v122 = bic_r(v100, v44);
							(v143, v144, v145, v146) = (v122, v118, v45, v44);
							'l29: loop {
								'b39: {
									v147 = any(&v143);
									if v147 {
										'b43: {
											v155 = lda_u32(v20, v143);
											v156 = clt_r(v144, v155);
											v157 = v156;
											v158 = and_r(v143, v157);
											v159 = any(&v158);
											if v159 {
												v162 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v158, a1, v144, v106);
												v164 = bsl_r(v158, eq64(v162, v107), v156);
												v167 = v164;
												break 'b43;
											} else {
												v167 = v156;
												break 'b43;
											}
										}
										v168 = v167;
										v169 = and_r(v143, v168);
										v170 = any(&v169);
										if v170 {
											v172 = ied8a8537989d30a7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v169, a0, a1, v144, a2);
											v173 = v172;
											v174 = and_r(v169, v173);
											v175 = bsl_r(v174, v144, v145);
											v176 = orr_r(v146, v174);
											v177 = bic_r(v169, v176);
											v178 = any(&v177);
											if v178 {
												v182 = bsl_r(v177, add_r(v144, splat(1u32 as u32)), v144);
												(v143, v144, v145, v146) = (v177, v182, v175, v176);
												continue 'l29;
											} else {
												(v149, v150) = (v176, v175);
												break 'b39;
											}
										} else {
											(v149, v150) = (v146, v145);
											break 'b39;
										}
									} else {
										(v149, v150) = (v146, v145);
										break 'b39;
									}
								}
								v151 = bic_r(v122, v149);
								v152 = bsl_r(v151, splat(4294967295u32 as u32), v150);
								v153 = orr_r(v149, v151);
								(v112, v113) = (v153, v152);
								break 'b20;
							}
						}
					} else {
						(v112, v113) = (v44, v45);
						break 'b20;
					}
				}
				v114 = bic_r(v46, v112);
				v115 = any(&v114);
				if v115 {
					(v187, v188, v189) = (v114, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v190 = any(&v187);
							if v190 {
								v198 = clt_r(v188, v95);
								v199 = and_r(v187, v198);
								v200 = any(&v199);
								if v200 {
									v203 = lda_u64(a1, v199);
									v204 = add64(v93, splat64(8u64 as u64));
									v208 = lda_u16(add64(v204, cat_w(mul_r(splat(2u32 as u32), v188), R([vdupq_n_u32(0); 1]))), v199);
									v210 = i669bc75235455443(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v199, a0, a2, v208);
									v212 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v199, v203, 0u32, v189, v210);
									v213 = bsl_w(v199, v212, v189);
									v214 = bic_r(v199, v112);
									v215 = any(&v214);
									if v215 {
										v219 = bsl_r(v214, add_r(v188, splat(1u32 as u32)), v188);
										(v187, v188, v189) = (v214, v219, v213);
										continue 'l28;
									} else {
										v192 = v213;
										break 'b36;
									}
								} else {
									v192 = v189;
									break 'b36;
								}
							} else {
								v192 = v189;
								break 'b36;
							}
						}
						v193 = lda_u64(a1, v114);
						v194 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v114, v193, 0u32, 0u32, v192);
						v195 = v194;
						(v222, v223, v224, v225) = (v114, splat(0u32 as u32), v113, v112);
						'l42: loop {
							'b50: {
								v226 = any(&v222);
								if v226 {
									v233 = v195;
									v236 = clt_r(v223, (lo::<1, 2>(v233)));
									v237 = and_r(v222, v236);
									v238 = any(&v237);
									if v238 {
										v241 = lda_u64(a1, v237);
										v245 = i2389bf7867e80448(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v237, v241, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v233, (32u64 as u32) % 64))), v223));
										v246 = ied8a8537989d30a7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v237, a0, a1, v245, a2);
										v247 = v246;
										v248 = and_r(v237, v247);
										v249 = bsl_r(v248, v245, v224);
										v250 = orr_r(v225, v248);
										v251 = bic_r(v237, v250);
										v252 = any(&v251);
										if v252 {
											v256 = bsl_r(v251, add_r(v223, splat(1u32 as u32)), v223);
											(v222, v223, v224, v225) = (v251, v256, v249, v250);
											continue 'l42;
										} else {
											(v228, v229) = (v250, v249);
											break 'b50;
										}
									} else {
										(v228, v229) = (v225, v224);
										break 'b50;
									}
								} else {
									(v228, v229) = (v225, v224);
									break 'b50;
								}
							}
							v230 = bic_r(v114, v228);
							v231 = bsl_r(v230, splat(4294967295u32 as u32), v229);
							v39 = v231;
							break 'b5;
						}
					}
				} else {
					v39 = v113;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfb3587bffa22c2d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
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
			v38 = id970b794fcdc2395(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icff3a4af024f1754(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v11: R<1>;
	let mut v43: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v109: u32;
	let mut v110: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v126: R<1>;
	let mut v154: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: R<2>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v238: bool;
	let mut v202: R<2>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v240: R<1>;
	let mut v231: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v264: R<1>;
	v11 = k;
	v43 = 0u32;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64).wrapping_add(8704);
	v61 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(51200);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, a29);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v86 = a29.wrapping_sub(v70);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = v87;
			v89 = and_r(v11, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v92 = a27.wrapping_add(0u64);
					v97 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v98 = (v86 >= v97);
					if v98 {
						v112 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v109 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v110 = (v109 != 0u32);
							if v110 {
								v125 = splat(if v110 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v121 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v123 = bsl_r(v89, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
								v125 = v123;
								break 'b13;
							}
						}
						v126 = bsl_r(v89, v125, splat(if v98 { u32::MAX } else { 0 }));
						v112 = v126;
						break 'b8;
					}
				}
				v113 = v112;
				v114 = bic_r(v89, v113);
				v116 = (words1(bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)))[first(&v89) & 7] as u32);
				(((v92 as u64)) as *mut u32).write_unaligned(v116);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v103 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (v103 != 0u32);
		if v104 {
			return ;
		} else {
			v130 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v130);
			v132 = (cx.fp as u64).wrapping_add(34304);
			core::ptr::copy((v60 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
			v134 = (((v77 as u64)) as *const u64).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v11, v132, ((v134 as u32)));
			v138 = (((v74.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v138);
			v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v147 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v85, 2u32, splat64(((400u32.wrapping_add(4u32.wrapping_mul((((v141 as u32)).wrapping_add(1u32)))) as u64)) as u64));
			v149 = ceq_r(v147, R([vdupq_n_u32(0); 1]));
			v150 = and_r(v11, v149);
			v151 = bic_r(v11, v150);
			v152 = any(&v151);
			if v152 {
				'b18: {
					v154 = (v86 == 0u32);
					if v154 {
						v159 = v87;
						break 'b18;
					} else {
						v159 = splat(if v154 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b22: {
					v160 = v159;
					v161 = and_r(v151, v160);
					v162 = any(&v161);
					if v162 {
						v164 = fla((cx.fp as u64).wrapping_add(22016), 16);
						v166 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v161, v60, v166);
						v168 = fla((cx.fp as u64).wrapping_add(34560), 16);
						zrob((cx.fp as u64).wrapping_add(34560), &v161, 16);
						{ let i = words1(iota(0)); stj_u64(v161, splat64(v167 as u64), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v171 = fla((cx.fp as u64).wrapping_add(34568), 16);
						v173 = (((v167.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words1(iota(0)); stj_u32(v161, splat(v173 as u32), |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v175 = fla((cx.fp as u64).wrapping_add(35328), 16);
						cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(34560), &v161, 16);
						v177 = fla((cx.fp as u64).wrapping_add(22528), 16);
						cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(35328), &v161, 16);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22528), &v161, 16);
						(v190, v191, v192, v193) = (v161, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32));
						'l21: loop {
							v194 = any(&v190);
							if v194 {
								v197 = clt_r(v191, splat(3u32 as u32));
								v198 = and_r(v190, v197);
								v199 = any(&v198);
								if v199 {
									v202 = fla((cx.fp as u64).wrapping_add(23296), 24);
									v204 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
									v205 = bsl_r(v198, splat(v204 as u32), v192);
									v207 = add_r(sub_r(v205, splat(3u32 as u32)), v191);
									v208 = fla((cx.fp as u64).wrapping_add(24064), 24);
									ib1fcfb6f1104df15(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v198, v139, v207);
									v210 = fla((cx.fp as u64).wrapping_add(36864), 24);
									cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(36864), &v198, 24);
									cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(24064), &v198, 24);
									v213 = ie40d6187318abc93(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v198, v202);
									v214 = i263e2ffdb41d1e5c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v198, v164, v202, v213);
									v216 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v191));
									v218 = add64(splat64(v131 as u64), cat_w(v216, R([vdupq_n_u32(0); 1])));
									v220 = ceq_r(v214, splat(4294967295u32 as u32));
									v221 = and_r(v198, v220);
									v222 = bic_r(v198, v220);
									v224 = bsl_r(v222, v214, bsl_r(v221, splat(0u32 as u32), v193));
									{ let i = words1(v216); stj_u32(v198, v224, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v226 = bic_r(v198, v150);
									v227 = any(&v226);
									if v227 {
										v231 = bsl_r(v226, add_r(v191, splat(1u32 as u32)), v191);
										(v190, v191, v192, v193) = (v226, v231, v205, v224);
										continue 'l21;
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
					} else {
						break 'b22;
					}
				}
				v182 = fla((cx.fp as u64).wrapping_add(22016), 168);
				v183 = fla((cx.fp as u64).wrapping_add(27392), 168);
				ifffc136f5f4ca9dc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v151, v60, v136, v139, v86);
				v185 = fla((cx.fp as u64).wrapping_add(46080), 168);
				cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(46080), &v151, 168);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(27392), &v151, 168);
				v188 = idda1526ffeb8d6a0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v151, v60, v136, v86);
				(v234, v235, v236, v237) = (v151, a30, splat(v43 as u32), splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v238 = any(&v234);
						if v238 {
							v246 = clt_r(v235, splat(v188 as u32));
							v247 = and_r(v234, v246);
							v248 = any(&v247);
							if v248 {
								v251 = ia143a2bd56ab9535(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v247, v182, v235);
								v252 = v251;
								v253 = and_r(v247, v252);
								v254 = bic_r(v247, v252);
								v256 = bsl_r(v254, splat(0u32 as u32), bsl_r(v253, splat(1u32 as u32), v236));
								v258 = bsl_r(v247, add_r(v237, v256), v237);
								v259 = bic_r(v247, v150);
								v260 = any(&v259);
								if v260 {
									v264 = bsl_r(v259, add_r(v235, splat(a31 as u32)), v235);
									(v234, v235, v236, v237) = (v259, v264, v256, v258);
									continue 'l25;
								} else {
									v240 = v258;
									break 'b34;
								}
							} else {
								v240 = v237;
								break 'b34;
							}
						} else {
							v240 = v237;
							break 'b34;
						}
					}
					v241 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v151, v240, a30, a31, a27);
					v242 = and_r(v151, v88);
					v243 = any(&v242);
					if v243 {
						(((v131.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v86)) as u64))) as u64)) as *mut u32).write_unaligned(v241);
						return ;
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		}
	}
}

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id003b536ab6149f8(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v23: R<1>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: bool;
	let mut v79: u64;
	let mut v85: u8;
	let mut v90: u64;
	let mut v95: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v112: u64;
	let mut v115: u64;
	let mut v113: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: bool;
	let mut v146: bool;
	let mut v149: bool;
	let mut v153: u64;
	let mut v157: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v141: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v209: u32;
	let mut v205: u64;
	v23 = k;
	v38 = i482841f689e32da5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, a1);
	v40 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v38);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v50 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v52, v53) = (0u32, v50);
	'l1: loop {
		'b4: {
			v57 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v52)) as u64)));
			v58 = (v52 < v40);
			if v58 {
				v79 = v53;
				break 'b4;
			} else {
				v79 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v57 as u64)) as *mut u64).write_unaligned(v79);
			if v58 {
				'b10: {
					v85 = (((a0.wrapping_add(((376u32.wrapping_add(v52) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v85 as u32)) == 1u32)) {
						v95 = 8u32;
						break 'b10;
					} else {
						v95 = 4u32;
						break 'b10;
					}
				}
				v96 = (v95 as u64);
				v102 = v53.wrapping_add(v96.wrapping_mul(((v38 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v90 = v102;
				break 'b9;
			} else {
				v90 = v53;
				break 'b9;
			}
		}
		'b15: {
			v91 = any(&v23);
			if v91 {
				v104 = v52.wrapping_add(1u32);
				if v91 {
					if ((v104 < 16u32)) {
						(v52, v53) = (v104, v90);
						continue 'l1;
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		}
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v90);
			v62 = (v38 as u64);
			v63 = 4u64.wrapping_mul(v62);
			v67 = v90.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v67);
			v73 = v67.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v74 = 2u64.wrapping_mul(v62);
			if ((16u64 < v74)) {
				v112 = 16u64;
				'l20: loop {
					v113 = v112.wrapping_mul(2u64);
					if v91 {
						if ((v113 < v74)) {
							v112 = v113;
							continue 'l20;
						} else {
							v115 = v113;
							break 'b21;
						}
					} else {
						v115 = v113;
						break 'b21;
					}
				}
			} else {
				v115 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v73);
		v118 = 4u64.wrapping_mul(v115);
		v122 = v73.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v122);
		v128 = v122.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v137, v138) = (0u32, v128);
		'l24: loop {
			'b29: {
				v139 = (v137 < v40);
				if v139 {
					v146 = i1e1d6904d7f2777f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, v137);
					v149 = v146;
					break 'b29;
				} else {
					v149 = v139;
					break 'b29;
				}
			}
			'b32: {
				v153 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v137)) as u64)));
				if v149 {
					v157 = v138;
					break 'b32;
				} else {
					v157 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v153 as u64)) as *mut u64).write_unaligned(v157);
				if v149 {
					v167 = v138.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v170 = v167;
					break 'b35;
				} else {
					v170 = v138;
					break 'b35;
				}
			}
			'b40: {
				if v91 {
					v172 = v137.wrapping_add(1u32);
					if v91 {
						if ((v172 < 16u32)) {
							(v137, v138) = (v172, v170);
							continue 'l24;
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
			v141 = a0.wrapping_add(632u64);
			(((v141 as u64)) as *mut u32).write_unaligned(((v115.wrapping_sub(1u64) as u32)));
			v180 = 0u32;
			'l43: loop {
				'b48: {
					v182 = 776u32.wrapping_add(16u32.wrapping_mul(v180));
					(((a0.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v182.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v91 {
						v209 = v180.wrapping_add(1u32);
						if v91 {
							if ((v209 < 16u32)) {
								v180 = v209;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned(v170.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id012129b556a3d4e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
		sta_u32(v40, v23, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id03bd8d18bccdcf0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v114: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v149: R<1>;
	'b5: {
		v5 = k;
		v17 = ie147d9972c782142(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
		v20 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(44u32 as u32));
		v21 = and_r(v5, v20);
		v22 = bic_r(v5, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla((cx.fp as u64).wrapping_add(768), 24);
				v26 = fla((cx.fp as u64).wrapping_add(1536), 24);
				v27 = (l64(a0)[first(&v22) & 7] as u64);
				v29 = eq64(a0, splat64(v27 as u64));
				v30 = bic_r(v22, v29);
				v31 = any(&v30);
				if v31 {
					i48115d6786eeb3f6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v22, a0, a1);
					v37 = fla((cx.fp as u64).wrapping_add(5632), 24);
					cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v22, 24);
					break 'b6;
				} else {
					ibab3219cb58a2cdc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v22, v27, a1);
					v41 = fla((cx.fp as u64).wrapping_add(5632), 24);
					cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v22, 24);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v22, 24);
			v45 = fla((cx.fp as u64).wrapping_add(776), 24);
			v46 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
			v47 = fla((cx.fp as u64).wrapping_add(780), 24);
			v48 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v49 = clt_r(v46, v48);
			v50 = v49;
			v51 = and_r(v22, v50);
			v52 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v53 = cat_w(v46, R([vdupq_n_u32(0); 1]));
			v55 = lda_u8(add64(v52, v53), v51);
			v58 = and_r(v49, ceq_r(v55, splat((45i64 as i32) as u32)));
			v59 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v60 = clt_r(v46, v59);
			v61 = v60;
			v62 = and_r(v22, v61);
			v63 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v65 = lda_u8(add64(v63, v53), v62);
			v67 = ceq_r(v65, splat((45i64 as i32) as u32));
			v68 = v67;
			v69 = bic_r(v62, v68);
			v70 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v72 = lda_u8(add64(v70, v53), v69);
			v77 = and_r(v60, orr_r(v67, ceq_r(v72, splat((43i64 as i32) as u32))));
			v78 = and_r(v22, v77);
			v80 = bsl_r(v78, add_r(v46, splat(1u32 as u32)), v46);
			v81 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v83 = ceq_r(v80, v81);
			v84 = and_r(v22, v83);
			v85 = orr_r(v21, v84);
			v86 = bic_r(v22, v85);
			v87 = any(&v86);
			if v87 {
				v89 = v58;
				v90 = bic_r(v86, v89);
				v91 = bsl_w(v90, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v94, v95, v96, v97, v98) = (v86, v80, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v85);
				'l9: loop {
					'b14: {
						v99 = any(&v94);
						if v99 {
							v107 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
							v109 = clt_r(v95, v107);
							v110 = and_r(v94, v109);
							v111 = any(&v110);
							if v111 {
								v114 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
								v117 = lda_u8(add64(v114, cat_w(v95, R([vdupq_n_u32(0); 1]))), v110);
								v119 = sub_r(v117, splat(48u32 as u32));
								v120 = cgt_r(v119, splat(9u32 as u32));
								v121 = v120;
								v122 = bic_r(v110, v121);
								v123 = cat_w(v119, R([vdupq_n_u32(0); 1]));
								v124 = sub64(v91, v123);
								v128 = orr_r(v120, lt64(({ let w0 = l64(v124); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v96));
								v129 = and_r(v110, v128);
								v130 = bsl_r(v129, splat(if false { u32::MAX } else { 0 }), v97);
								v131 = orr_r(v98, v129);
								v132 = bic_r(v110, v131);
								v135 = bsl_w(v132, add64(mul64(v96, splat64(10u64 as u64)), v123), v96);
								v136 = any(&v132);
								if v136 {
									v140 = bsl_r(v132, add_r(v95, splat(1u32 as u32)), v95);
									(v94, v95, v96, v97, v98) = (v132, v140, v135, v130, v131);
									continue 'l9;
								} else {
									(v101, v102, v103) = (v131, v135, v130);
									break 'b14;
								}
							} else {
								(v101, v102, v103) = (v98, v96, v97);
								break 'b14;
							}
						} else {
							(v101, v102, v103) = (v98, v96, v97);
							break 'b14;
						}
					}
					v104 = bic_r(v86, v101);
					v105 = any(&v104);
					if v105 {
						v143 = bic_r(v104, v89);
						v145 = sub64(splat64(0u64 as u64), v102);
						sta_u64(a2, v104, bsl_w(v143, v102, v145));
						v149 = bsl_r(v104, splat(if true { u32::MAX } else { 0 }), v103);
						v34 = v149;
						break 'b5;
					} else {
						v34 = v103;
						break 'b5;
					}
				}
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id066282a55e90ba5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	'b3: {
		v2 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v12 = fla((cx.fp as u64).wrapping_add(14080), 208);
		ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(80896), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(80896), &v2, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
		v17 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v23 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(64512), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(64512), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(61440), 64);
		cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(20736), &v2, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(61440)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v2);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v2, v36);
		v38 = any(&v37);
		if v38 {
			cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(61440)) as *const u8, iota(0), 64);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v37);
			v44 = fla((cx.fp as u64).wrapping_add(25088), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v11);
			v46 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(76800), &v37, 216);
			v48 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 216);
			v49 = fla((cx.fp as u64).wrapping_add(32000), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(76800), &v37, 216);
			v53 = ld_u32(((cx.fp as u64).wrapping_add(32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v54 = add_r(v48, v53);
			cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v56 = ld_u64(((cx.fp as u64).wrapping_add(61440)) as *const u8, iota(0), 64);
			v58 = lda_u32(add64(v56, splat64(4u64 as u64)), v37);
			v59 = mul_r(v54, v58);
			v61 = cgt_r(v43, v59);
			v62 = bic_r(v37, v61);
			v63 = bsl_r(v62, v59, v43);
			v64 = fla((cx.fp as u64).wrapping_add(38912), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(76800), &v37, 216);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 216);
			v68 = fla((cx.fp as u64).wrapping_add(45824), 472);
			i4e93bdc5f78b8e84(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v11, v29);
			v70 = fla((cx.fp as u64).wrapping_add(98304), 472);
			cpyb((cx.fp as u64).wrapping_add(45824), (cx.fp as u64).wrapping_add(98304), &v37, 472);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(45824).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v75 = mul_r(v67, add_r(v73, splat(1u32 as u32)));
			v77 = cgt_r(v63, v75);
			v78 = bic_r(v37, v77);
			v79 = bsl_r(v78, v75, v63);
			v80 = fla((cx.fp as u64).wrapping_add(7608), 208);
			v81 = ld_u64(((cx.fp as u64).wrapping_add(7608)) as *const u8, iota(0), 208);
			v82 = i4b5bdd0e41f4cd70(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v37, v81);
			cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v84 = ld_u64(((cx.fp as u64).wrapping_add(61440)) as *const u8, iota(0), 64);
			v86 = lda_u32(add64(v84, splat64(4u64 as u64)), v37);
			v87 = mul_r(v82, v86);
			v89 = cgt_r(v79, v87);
			v90 = bic_r(v37, v89);
			v92 = bsl_r(v37, bsl_r(v90, v87, v79), splat(0u32 as u32));
			v95 = v92;
			break 'b3;
		} else {
			v95 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v95;
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0e5f3fa83dbe047(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i72acc777bfc2597a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, splat(v142 as u32), v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `src_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id12f3e264b01b346(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v65: u32;
	let mut v76: u32;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: bool;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: R<2>;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v89: u64;
	let mut v121: u32;
	v5 = k;
	v16 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v16 as u64) as *mut u8, 176);
	if a3 {
		'b7: {
			v19 = (cx.fp as u64).wrapping_add(6576);
			v21 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v22 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v21);
			(((v19 as u64)) as *mut u64).write_unaligned(v22);
			v24 = (cx.fp as u64).wrapping_add(6584);
			v25 = (((v19 as u64)) as *const u64).read_unaligned();
			(((v24 as u64)) as *mut u64).write_unaligned(v25.wrapping_add(344u64));
			v28 = (cx.fp as u64).wrapping_add(6600);
			v29 = (((a2 as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(v29);
			v31 = (cx.fp as u64).wrapping_add(6604);
			v32 = (((v19 as u64)) as *const u64).read_unaligned();
			v34 = (((v32.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v36 = (((v32.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v34 < v36)) {
				v65 = v34;
				break 'b7;
			} else {
				v65 = v36;
				break 'b7;
			}
		}
		(((v31 as u64)) as *mut u32).write_unaligned(v65);
		v67 = (cx.fp as u64).wrapping_add(6592);
		(((v67 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v69 = (cx.fp as u64).wrapping_add(6596);
		(((v69 as u64)) as *mut u32).write_unaligned(0u32);
		v71 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v16 as u64) as *const u8, (v71 as u64) as *mut u8, 208);
		return ;
	} else {
		'b8: {
			v39 = (cx.fp as u64).wrapping_add(13056);
			core::ptr::copy((a2 as u64) as *const u8, (v39 as u64) as *mut u8, 16);
			v41 = (cx.fp as u64).wrapping_add(6576);
			(((v41 as u64)) as *mut u64).write_unaligned(0u64);
			v43 = (cx.fp as u64).wrapping_add(6592);
			v44 = (((v39 as u64)) as *const u32).read_unaligned();
			(((v43 as u64)) as *mut u32).write_unaligned(v44);
			v46 = (cx.fp as u64).wrapping_add(6596);
			v47 = (cx.fp as u64).wrapping_add(13060);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			(((v46 as u64)) as *mut u32).write_unaligned(v48);
			v50 = (cx.fp as u64).wrapping_add(6600);
			v51 = (cx.fp as u64).wrapping_add(13064);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			(((v50 as u64)) as *mut u32).write_unaligned(v52);
			v54 = (cx.fp as u64).wrapping_add(6584);
			v55 = (((v39 as u64)) as *const u32).read_unaligned();
			v56 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v55);
			v57 = (((v39 as u64)) as *const u32).read_unaligned();
			v58 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v57);
			v60 = (((v58.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v60 == 810440018u32)) {
				v76 = 344u32;
				break 'b8;
			} else {
				v76 = 432u32;
				break 'b8;
			}
		}
		(((v54 as u64)) as *mut u64).write_unaligned(v56.wrapping_add(((v76 as u64))));
		v80 = (cx.fp as u64).wrapping_add(6604);
		(((v80 as u64)) as *mut u32).write_unaligned(0u32);
		v82 = (((v39 as u64)) as *const u32).read_unaligned();
		(v84, v85, v86) = (v5, 0u32, v82);
		'l9: loop {
			'b14: {
				v87 = any(&v84);
				if v87 {
					v92 = (((v47 as u64)) as *const u32).read_unaligned();
					v94 = splat(if ((v85 < v92)) { u32::MAX } else { 0 });
					v95 = and_r(v84, v94);
					v96 = any(&v95);
					if v96 {
						v99 = (cx.fp as u64).wrapping_add(14080);
						v100 = (cx.fp as u64).wrapping_add(16640);
						i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v95, a0, splat(v86 as u32));
						v102 = fla((cx.fp as u64).wrapping_add(34816), 80);
						{ let f = at((cx.fp as u64).wrapping_add(34816), iota(0), 80); core::ptr::copy(f[first(&v95) & 7] as *const u8, (v100 as u64) as *mut u8, 80); }
						core::ptr::copy((v100 as u64) as *const u8, (v99 as u64) as *mut u8, 80);
						v105 = (cx.fp as u64).wrapping_add(14128);
						v106 = (((v105 as u64)) as *const u32).read_unaligned();
						v107 = (cx.fp as u64).wrapping_add(14124);
						v108 = (((v107 as u64)) as *const u32).read_unaligned();
						v109 = v106.wrapping_sub(v108);
						v110 = i9529eb7ceb693d01(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v95, splat64(v99 as u64));
						v111 = add_r(splat(v109 as u32), v110);
						v112 = (((v80 as u64)) as *const u32).read_unaligned();
						(((v80 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v112 as u32), v111))[last(&v95)] as u32));
						v115 = (cx.fp as u64).wrapping_add(14132);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = if any(&v95) { v116 } else { v86 };
						if v96 {
							v121 = if any(&v95) { v85.wrapping_add(1u32) } else { v85 };
							(v84, v85, v86) = (v95, v121, v117);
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
			v89 = (cx.fp as u64).wrapping_add(19456);
			core::ptr::copy((v16 as u64) as *const u8, (v89 as u64) as *mut u8, 208);
			return ;
		}
	}
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id131a2b10d712800(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v108 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i10398748e2e8f0d3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v62, v65);
			v110 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v95, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v95, 144);
			v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v114);
			v116 = v115.wrapping_add(352u64);
			v117 = fla((cx.fp as u64).wrapping_add(20096), 144);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
			(((v116 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v118, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v95)] as u64));
			v122 = fla((cx.fp as u64).wrapping_add(20084), 144);
			v123 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
			v124 = (((cx.fp as u64).wrapping_add(20084).wrapping_add(first(&v95) as u64 * 144)) as *const u32).read_unaligned();
			i43e6a46f6f031972(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v115, v124);
			return ;
		} else {
			return ;
		}
	}
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id138f18bb83a3730(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v42: bool;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v148: u32;
	v6 = k;
	v35 = 0u32;
	v42 = false;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(v65, v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					(v76, v77, v78) = (0u32, splat(if v42 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, v118, v77);
								v121 = bsl_r(v57, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v121, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v77);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v126 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v57, v108);
							if v110 {
								v136 = a2.wrapping_add(((v76.wrapping_mul(v47) as u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v139 = i0c12a258d7db1e31(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v137, splat64(v136 as u64));
								v140 = bsl_r(v109, v139, v78);
								v143 = v140;
								break 'b25;
							} else {
								v143 = v78;
								break 'b25;
							}
						}
						v144 = bsl_r(v132, splat(0u32 as u32), v143);
						v145 = (words1(v144)[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v85, a3, v145);
						if v58 {
							v148 = v76.wrapping_add(1u32);
							if v58 {
								if ((v148 < v45)) {
									(v76, v77, v78) = (v148, v107, v144);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id17411cf9290e730(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v24: bool;
	let mut v29: i64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v68: u8;
	let mut v60: u64;
	let mut v61: u32;
	let mut v66: u8;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u32;
	let mut v77: u32;
	let mut v81: bool;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v103: u8;
	let mut v104: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v116: u8;
	let mut v119: u8;
	let mut v140: u32;
	let mut v141: i64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: u8;
	let mut v129: u8;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: i64;
	let mut v155: i64;
	let mut v159: u64;
	let mut v160: bool;
	let mut v132: u32;
	let mut v165: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v186: bool;
	let mut v193: R<1>;
	let mut v194: u32;
	let mut v195: i64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v196: bool;
	let mut v248: u64;
	let mut v249: u64;
	let mut v251: u64;
	let mut v253: i64;
	let mut v262: bool;
	let mut v263: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v268: R<1>;
	let mut v264: bool;
	let mut v549: u32;
	let mut v550: bool;
	let mut v553: bool;
	let mut v205: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v214: i64;
	let mut v219: i64;
	let mut v221: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v226: u32;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v276: bool;
	let mut v269: u64;
	let mut v270: u64;
	let mut v299: R<1>;
	let mut v300: u64;
	let mut v301: u64;
	let mut v302: bool;
	let mut v303: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v554: bool;
	let mut v233: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v304: bool;
	let mut v367: u64;
	let mut v375: R<1>;
	let mut v376: u64;
	let mut v377: bool;
	let mut v378: bool;
	let mut v379: R<1>;
	let mut v371: bool;
	let mut v372: R<1>;
	let mut v286: u64;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v278: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v380: bool;
	let mut v373: bool;
	let mut v296: u32;
	let mut v317: u64;
	let mut v319: u64;
	let mut v320: bool;
	let mut v322: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v333: u64;
	let mut v334: u64;
	let mut v337: u64;
	let mut v340: u64;
	let mut v343: u64;
	let mut v344: u64;
	let mut v393: u64;
	let mut v394: i64;
	let mut v395: u64;
	let mut v397: i64;
	let mut v398: bool;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v471: bool;
	let mut v472: R<1>;
	let mut v403: bool;
	let mut v406: bool;
	let mut v420: bool;
	let mut v495: R<1>;
	let mut v496: u64;
	let mut v497: u64;
	let mut v498: bool;
	let mut v499: R<1>;
	let mut v473: bool;
	let mut v474: R<1>;
	let mut v351: u64;
	let mut v407: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v428: bool;
	let mut v424: bool;
	let mut v426: bool;
	let mut v478: u32;
	let mut v500: bool;
	let mut v417: u64;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v479: u64;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v439: R<1>;
	let mut v440: u64;
	let mut v487: u32;
	let mut v513: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: bool;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v441: bool;
	let mut v529: u64;
	let mut v532: u64;
	let mut v533: u64;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v449: u64;
	let mut v450: i64;
	let mut v451: u64;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v540: u64;
	let mut v458: u64;
	'b3: {
		v12 = k;
		v22 = 0u8;
		v24 = false;
		v29 = 0i64;
		v42 = (cx.fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v42 as u64) as *mut u8, 0, 24);
		(((v42 as u64)) as *mut u64).write_unaligned(a1);
		v45 = (cx.fp as u64).wrapping_add(1288);
		(((v45 as u64)) as *mut u32).write_unaligned(a2);
		v47 = (cx.fp as u64).wrapping_add(1292);
		(((v47 as u64)) as *mut u32).write_unaligned(a3);
		v49 = (cx.fp as u64).wrapping_add(1296);
		(((v49 as u64)) as *mut u8).write_unaligned((true as u8));
		v51 = v42.wrapping_add(8u64);
		v52 = (((v51 as u64)) as *const u32).read_unaligned();
		v53 = v42.wrapping_add(12u64);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		if ((v52 >= v54)) {
			(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v68 = 0u8;
			break 'b3;
		} else {
			v60 = (((v42 as u64)) as *const u64).read_unaligned();
			v61 = (((v51 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v61.wrapping_add(1u32));
			v66 = (((v60.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
			v68 = v66;
			break 'b3;
		}
	}
	'b8: {
		v71 = splat(if ((((v68 as u32)) != 1u32)) { u32::MAX } else { 0 });
		v72 = and_r(v12, v71);
		v73 = bic_r(v12, v72);
		v74 = any(&v73);
		if v74 {
			'b9: {
				v76 = (((v51 as u64)) as *const u32).read_unaligned();
				v77 = (((v53 as u64)) as *const u32).read_unaligned();
				if ((v76 >= v77)) {
					(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
					v87 = 0u8;
					break 'b9;
				} else {
					if v74 {
						v93 = (((v42 as u64)) as *const u64).read_unaligned();
						v94 = (((v51 as u64)) as *const u32).read_unaligned();
						(((v51 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(1u32));
						v99 = (((v93.wrapping_add(((v94 as u64))) as u64)) as *const u8).read_unaligned();
						v87 = v99;
						break 'b9;
					} else {
						v87 = v22;
						break 'b9;
					}
				}
			}
			'b15: {
				v88 = (v87 as u32);
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, a0);
				v90 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
				(((a0 as u64)) as *mut u64).write_unaligned(v90);
				if v74 {
					(v102, v103) = (0u32, v22);
					'l14: loop {
						'b20: {
							v104 = a0.wrapping_add(80u64);
							v106 = v104.wrapping_add(((v102 as u64)));
							v107 = (((v51 as u64)) as *const u32).read_unaligned();
							v108 = (((v53 as u64)) as *const u32).read_unaligned();
							if ((v107 >= v108)) {
								(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
								v116 = if any(&v73) { 0u8 } else { v103 };
								v119 = v116;
								break 'b20;
							} else {
								if v74 {
									v122 = (((v42 as u64)) as *const u64).read_unaligned();
									v123 = (((v51 as u64)) as *const u32).read_unaligned();
									(((v51 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
									v128 = (((v122.wrapping_add(((v123 as u64))) as u64)) as *const u8).read_unaligned();
									v129 = if any(&v73) { v128 } else { v103 };
									v119 = v129;
									break 'b20;
								} else {
									v119 = v103;
									break 'b20;
								}
							}
						}
						(((v106 as u64)) as *mut u8).write_unaligned(v119);
						if v74 {
							v132 = v102.wrapping_add(1u32);
							if v74 {
								if ((v132 < 256u32)) {
									(v102, v103) = (v132, v119);
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			'b24: {
				if v74 {
					(v140, v141) = (0u32, v29);
					'l23: loop {
						v142 = a0.wrapping_add(336u64);
						v145 = v142.wrapping_add((((v140 as u64)).wrapping_mul(4u64)));
						v146 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
						v148 = (((v146 as u64)) as u64);
						v150 = (v148.wrapping_shr(1u64 as u32) as i64);
						v155 = if any(&v73) { ((v150 ^ (((((v148 & 1u64)) as i64)).wrapping_neg()))) } else { v141 };
						(((v145 as u64)) as *mut i32).write_unaligned(((v155 as i32)));
						if v74 {
							v165 = v140.wrapping_add(1u32);
							if v74 {
								if ((v165 < 256u32)) {
									(v140, v141) = (v165, v155);
									continue 'l23;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
				} else {
					break 'b24;
				}
			}
			v159 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
			v160 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
			if ((!v160)) {
				v81 = false;
				break 'b8;
			} else {
				if v74 {
					'b45: {
						v176 = splat(if ((v88 == 0u32)) { u32::MAX } else { 0 });
						v177 = and_r(v73, v176);
						v178 = bic_r(v73, v176);
						v179 = any(&v177);
						if v179 {
							if ((v159 > 64u64)) {
								v188 = orr_r(v72, v177);
								v185 = v188;
								break 'b45;
							} else {
								if v179 {
									(v193, v194, v195) = (v177, 0u32, v29);
									'l50: loop {
										v196 = any(&v193);
										if v196 {
											v200 = splat(if ((((v194 as u64)) < v159)) { u32::MAX } else { 0 });
											v201 = and_r(v193, v200);
											v202 = any(&v201);
											if v202 {
												v205 = a0.wrapping_add(1360u64);
												v208 = v205.wrapping_add((((v194 as u64)).wrapping_mul(16u64)));
												v209 = v208.wrapping_add(0u64);
												v210 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v201, v42);
												v212 = (((v210 as u64)) as u64);
												v214 = (v212.wrapping_shr(1u64 as u32) as i64);
												v219 = if any(&v201) { ((v214 ^ (((((v212 & 1u64)) as i64)).wrapping_neg()))) } else { v195 };
												(((v209 as u64)) as *mut i64).write_unaligned(v219);
												v221 = v208.wrapping_add(8u64);
												v222 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v201, v42);
												(((v221 as u64)) as *mut i64).write_unaligned(((v222 as i64)));
												v225 = a0.wrapping_add(16u64);
												v226 = v194.wrapping_add(1u32);
												(((v225 as u64)) as *mut u64).write_unaligned(((v226 as u64)));
												v229 = bic_r(v201, v72);
												v230 = any(&v229);
												if v230 {
													v233 = if any(&v229) { v226 } else { v194 };
													(v193, v194, v195) = (v229, v233, v219);
													continue 'l50;
												} else {
													v185 = v72;
													break 'b45;
												}
											} else {
												v185 = v72;
												break 'b45;
											}
										} else {
											v185 = v72;
											break 'b45;
										}
									}
								} else {
									v185 = v72;
									break 'b45;
								}
							}
						} else {
							v185 = v72;
							break 'b45;
						}
					}
					'b53: {
						v186 = any(&v178);
						if v186 {
							'b58: {
								v237 = splat(if ((v88 == 1u32)) { u32::MAX } else { 0 });
								v238 = and_r(v178, v237);
								v239 = bic_r(v178, v237);
								v240 = any(&v238);
								if v240 {
									'b64: {
										v248 = a0.wrapping_add(24u64);
										v249 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v238, v42);
										v251 = (((v249 as u64)) as u64);
										v253 = (v251.wrapping_shr(1u64 as u32) as i64);
										(((v248 as u64)) as *mut i64).write_unaligned(((v253 ^ (((((v251 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											(v274, v275) = (v238, 0u32);
											'l63: loop {
												'b77: {
													v276 = any(&v274);
													if v276 {
														v281 = splat(if ((v275 < 4096u32)) { u32::MAX } else { 0 });
														v282 = and_r(v274, v281);
														v283 = any(&v282);
														if v283 {
															v286 = a0.wrapping_add(2384u64);
															(((v286.wrapping_add((((v275 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															v291 = bic_r(v282, v185);
															v292 = any(&v291);
															if v292 {
																v296 = if any(&v291) { v275.wrapping_add(1u32) } else { v275 };
																(v274, v275) = (v291, v296);
																continue 'l63;
															} else {
																break 'b77;
															}
														} else {
															break 'b77;
														}
													} else {
														break 'b77;
													}
												}
												v278 = bic_r(v238, v185);
												v268 = v278;
												break 'b64;
											}
										} else {
											v268 = v238;
											break 'b64;
										}
									}
									v269 = a0.wrapping_add(32u64);
									v270 = a0.wrapping_add(40u64);
									if any(&v268) { (((v270 as u64)) as *mut u64).write_unaligned(0u64); }
									if any(&v268) { (((v269 as u64)) as *mut u64).write_unaligned(0u64); }
									(v299, v300, v301, v302, v303) = (v268, 0u64, 0u64, false, v185);
									'l72: loop {
										'b86: {
											v304 = any(&v299);
											if v304 {
												v312 = splat(if ((v300 < v159)) { u32::MAX } else { 0 });
												v313 = and_r(v299, v312);
												v314 = any(&v313);
												if v314 {
													'b100: {
														v317 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v313, v42);
														v319 = if any(&v313) { v301.wrapping_add(v317) } else { v301 };
														v320 = (v300 > 0u64);
														v322 = (v320 & ((v317 == 0u64)));
														v325 = splat(if ((v322 | ((v319 >= 4096u64)))) { u32::MAX } else { 0 });
														v326 = and_r(v313, v325);
														v327 = if any(&v326) { false } else { v302 };
														v328 = orr_r(v303, v326);
														v329 = bic_r(v313, v328);
														v330 = any(&v329);
														if v330 {
															v333 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v329, v42);
															v334 = a0.wrapping_add(2384u64);
															v337 = v334.wrapping_add((((v319 as u64)).wrapping_mul(4u64)));
															(((v337 as u64)) as *mut u32).write_unaligned(((v333 as u32)));
															v340 = (((v269 as u64)) as *const u64).read_unaligned();
															(((v269 as u64)) as *mut u64).write_unaligned(v340.wrapping_add(1u64));
															v343 = v333.wrapping_mul(v333);
															v344 = (((v270 as u64)) as *const u64).read_unaligned();
															(((v270 as u64)) as *mut u64).write_unaligned(v344.wrapping_add(v343));
															break 'b100;
														} else {
															break 'b100;
														}
													}
													if v330 {
														v351 = if any(&v329) { v300.wrapping_add(1u64) } else { v300 };
														(v299, v300, v301, v302, v303) = (v329, v351, v319, v327, v328);
														continue 'l72;
													} else {
														(v306, v307) = (v328, v327);
														break 'b86;
													}
												} else {
													(v306, v307) = (v303, v302);
													break 'b86;
												}
											} else {
												(v306, v307) = (v303, v302);
												break 'b86;
											}
										}
										v308 = bic_r(v268, v306);
										v309 = any(&v308);
										if v309 {
											(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
											(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
											(v262, v263) = (v307, v306);
											break 'b58;
										} else {
											(v262, v263) = (v307, v306);
											break 'b58;
										}
									}
								} else {
									(v262, v263) = (false, v185);
									break 'b58;
								}
							}
							v264 = any(&v239);
							if v264 {
								'b81: {
									v361 = splat(if ((v88 == 2u32)) { u32::MAX } else { 0 });
									v362 = and_r(v239, v361);
									v363 = bic_r(v239, v361);
									v364 = any(&v362);
									if v364 {
										v367 = (cx.fp as u64).wrapping_add(2560);
										core::ptr::copy((v42 as u64) as *const u8, (v367 as u64) as *mut u8, 24);
										(v375, v376, v377, v378, v379) = (v362, 0u64, v24, v262, v263);
										'l80: loop {
											'b97: {
												v380 = any(&v375);
												if v380 {
													v388 = splat(if ((v376 < v159)) { u32::MAX } else { 0 });
													v389 = and_r(v375, v388);
													v390 = any(&v389);
													if v390 {
														'b110: {
															v393 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v389, v42);
															v394 = (v393 as i64);
															v395 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v389, v42);
															v397 = (((v394 as u64)) as i64);
															v398 = (v397 >= (0i64 as i64));
															if v398 {
																v403 = if any(&v389) { ((((v397 as u64)) < 4294967296u64)) } else { v398 };
																v406 = v403;
																break 'b110;
															} else {
																v406 = v398;
																break 'b110;
															}
														}
														v407 = if any(&v389) { v406 } else { v377 };
														v409 = splat(if ((!v407)) { u32::MAX } else { 0 });
														v410 = and_r(v389, v409);
														v411 = if any(&v410) { false } else { v378 };
														v412 = orr_r(v379, v410);
														v413 = bic_r(v389, v412);
														v414 = any(&v413);
														if v414 {
															v417 = if any(&v413) { v376.wrapping_add(1u64) } else { v376 };
															(v375, v376, v377, v378, v379) = (v413, v417, v407, v411, v412);
															continue 'l80;
														} else {
															(v382, v383) = (v412, v411);
															break 'b97;
														}
													} else {
														(v382, v383) = (v379, v378);
														break 'b97;
													}
												} else {
													(v382, v383) = (v379, v378);
													break 'b97;
												}
											}
											v384 = bic_r(v362, v382);
											v385 = any(&v384);
											if v385 {
												'b118: {
													v420 = (v159 > 1024u64);
													if v420 {
														v428 = v420;
														break 'b118;
													} else {
														v424 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
														v426 = if any(&v384) { ((!v424)) } else { v420 };
														v428 = v426;
														break 'b118;
													}
												}
												v429 = splat(if v428 { u32::MAX } else { 0 });
												v430 = and_r(v384, v429);
												v431 = if any(&v430) { false } else { v383 };
												v432 = orr_r(v382, v430);
												v433 = bic_r(v384, v432);
												v434 = any(&v433);
												if v434 {
													i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v433, a0);
													(v439, v440) = (v433, 0u64);
													'l129: loop {
														v441 = any(&v439);
														if v441 {
															v444 = splat(if ((v440 < v159)) { u32::MAX } else { 0 });
															v445 = and_r(v439, v444);
															v446 = any(&v445);
															if v446 {
																v449 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v445, v367);
																v450 = (v449 as i64);
																v451 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v445, v367);
																ife6ac61744a9c5a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v445, a0, v450, v451);
																v453 = bic_r(v445, v432);
																v454 = any(&v453);
																if v454 {
																	v458 = if any(&v453) { v440.wrapping_add(1u64) } else { v440 };
																	(v439, v440) = (v453, v458);
																	continue 'l129;
																} else {
																	(v371, v372) = (v431, v432);
																	break 'b81;
																}
															} else {
																(v371, v372) = (v431, v432);
																break 'b81;
															}
														} else {
															(v371, v372) = (v431, v432);
															break 'b81;
														}
													}
												} else {
													(v371, v372) = (v431, v432);
													break 'b81;
												}
											} else {
												(v371, v372) = (v383, v382);
												break 'b81;
											}
										}
									} else {
										(v371, v372) = (v262, v263);
										break 'b81;
									}
								}
								v373 = any(&v363);
								if v373 {
									'b107: {
										v462 = splat(if ((v88 == 3u32)) { u32::MAX } else { 0 });
										v463 = and_r(v363, v462);
										v464 = bic_r(v363, v462);
										v465 = any(&v463);
										if v465 {
											'b115: {
												if ((!a4)) {
													if v465 {
														v478 = 0u32;
														'l119: loop {
															v479 = a0.wrapping_add(51536u64);
															(((v479.wrapping_add((((v478 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															if v465 {
																v487 = v478.wrapping_add(1u32);
																if v465 {
																	if ((v487 < 8192u32)) {
																		v478 = v487;
																		continue 'l119;
																	} else {
																		(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
																		break 'b115;
																	}
																} else {
																	(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
																	break 'b115;
																}
															} else {
																(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
																break 'b115;
															}
														}
													} else {
														(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
														break 'b115;
													}
												} else {
													(v495, v496, v497, v498, v499) = (v463, 0u64, 0u64, v371, v372);
													break 'b115;
												}
											}
											'l115: loop {
												'b128: {
													v500 = any(&v495);
													if v500 {
														v508 = splat(if ((v496 < v159)) { u32::MAX } else { 0 });
														v509 = and_r(v495, v508);
														v510 = any(&v509);
														if v510 {
															'b140: {
																v513 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v509, v42);
																v515 = if any(&v509) { v497.wrapping_add(v513) } else { v497 };
																v516 = (v496 > 0u64);
																v518 = (v516 & ((v513 == 0u64)));
																v521 = splat(if ((v518 | ((v515 >= 8192u64)))) { u32::MAX } else { 0 });
																v522 = and_r(v509, v521);
																v523 = if any(&v522) { false } else { v498 };
																v524 = orr_r(v499, v522);
																v525 = bic_r(v509, v524);
																v526 = any(&v525);
																if v526 {
																	v529 = a0.wrapping_add(51536u64);
																	v532 = v529.wrapping_add((((v515 as u64)).wrapping_mul(4u64)));
																	v533 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v525, v42);
																	(((v532 as u64)) as *mut u32).write_unaligned(((v533 as u32)));
																	break 'b140;
																} else {
																	break 'b140;
																}
															}
															if v526 {
																v540 = if any(&v525) { v496.wrapping_add(1u64) } else { v496 };
																(v495, v496, v497, v498, v499) = (v525, v540, v515, v523, v524);
																continue 'l115;
															} else {
																(v502, v503) = (v524, v523);
																break 'b128;
															}
														} else {
															(v502, v503) = (v499, v498);
															break 'b128;
														}
													} else {
														(v502, v503) = (v499, v498);
														break 'b128;
													}
												}
												v504 = bic_r(v463, v502);
												v505 = any(&v504);
												if v505 {
													(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
													(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
													(v471, v472) = (v503, v502);
													break 'b107;
												} else {
													(v471, v472) = (v503, v502);
													break 'b107;
												}
											}
										} else {
											(v471, v472) = (v371, v372);
											break 'b107;
										}
									}
									v473 = if any(&v464) { false } else { v471 };
									v474 = orr_r(v472, v464);
									(v243, v244) = (v474, v473);
									break 'b53;
								} else {
									(v243, v244) = (v372, v371);
									break 'b53;
								}
							} else {
								(v243, v244) = (v263, v262);
								break 'b53;
							}
						} else {
							(v243, v244) = (v185, false);
							break 'b53;
						}
					}
					'b67: {
						v245 = bic_r(v73, v243);
						v246 = ((((base_on(&v245, (v49 as u64)) as u64)) as *const u8).read_unaligned() != 0);
						if v246 {
							v549 = (((base_on(&v245, (v45 as u64)) as u64)) as *const u32).read_unaligned();
							v550 = (v549 == a3);
							v553 = v550;
							break 'b67;
						} else {
							v553 = v246;
							break 'b67;
						}
					}
					v554 = if any(&v245) { v553 } else { v244 };
					v81 = v554;
					break 'b8;
				} else {
					v81 = false;
					break 'b8;
				}
			}
		} else {
			v81 = false;
			break 'b8;
		}
	}
	return v81;
}

