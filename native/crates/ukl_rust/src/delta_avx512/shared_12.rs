//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2750b432ec5d6b1e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ibd81f78fdc333954(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27830ba61b5df956(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `ord_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27aa136f04304541(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i0979d1bf0f0ba7da(cx, fp.wrapping_add(6144), v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `ch_kkind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27c427a2f986e403(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v12 = cne_r(a4, splat(4294967295u32 as u32));
		v15 = and_r(v12, clt_r(a5, splat(64u32 as u32)));
		v16 = and_r(v0, v15);
		v17 = bic_r(v0, v15);
		v18 = add_r(a4, splat(1688u32 as u32));
		v20 = add_r(v18, mul_r(splat(8u32 as u32), a5));
		v23 = ldg_u64_o(base_on(&v16, 0u64.wrapping_add((a3 as u64))), ix_on(v16, v20), 1);
		v24 = any(&v17);
		if v24 {
			v26 = i7ca869cc641d5385(cx, fp.wrapping_add(10752), v17, a0, a1, a2, a6);
			v27 = bsl_w(v17, v26, v23);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v23;
			break 'b3;
		}
	}
	return v30;
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27c4b02d19bc9b80(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i209aa9bd5856c9f5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_pv_binds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27dd963871d5348e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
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
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v97: u32;
	'b5: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v15 = (l64(a0)[first(&v2) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = (l64(a1)[first(&v2) & 15] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v2) & 15] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = cne_r(a3, splat(4294967294u32 as u32));
				v32 = v31;
				v33 = and_r(v2, v32);
				v34 = any(&v33);
				if v34 {
					v40 = iabdb0f76460105df(cx, fp.wrapping_add(10752), v33, a0, a1, a2, a3);
					v42 = bsl_r(v33, ceq_r(v40, splat(4294967295u32 as u32)), v31);
					v45 = v42;
					break 'b6;
				} else {
					v45 = v31;
					break 'b6;
				}
			}
			'b9: {
				v46 = v45;
				v47 = and_r(v2, v46);
				v48 = any(&v47);
				if v48 {
					v50 = lda_u64(a2, v47);
					v52 = lda_u64(add64(a2, splat64(8u64 as u64)), v47);
					v53 = i1995b58987a5a22e(cx, fp.wrapping_add(10752), v47, a0, a1, v50, v52, a3, a4);
					(v56, v57) = (v47, v53);
					break 'b9;
				} else {
					(v56, v57) = (v8, splat(if v12 { u32::MAX } else { 0 }));
					break 'b9;
				}
			}
			v58 = bic_r(v2, v56);
			v59 = any(&v58);
			if v59 {
				v61 = if88d7a458a3a11fe(cx, fp.wrapping_add(10752), v58, a0, a1, a2, a3);
				(v64, v65, v66, v67) = (v58, 0u32, v57, v56);
				'l12: loop {
					'b17: {
						v68 = any(&v64);
						if v68 {
							v76 = clt_r(splat(v65 as u32), v61);
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = fla((fp as u64).wrapping_add(9984), 8);
								v82 = if1fcfe414d18a761(cx, fp.wrapping_add(10752), v77, a0, a1, a2, a3, splat(v65 as u32), v81);
								v83 = ceq_r(v82, splat(1u32 as u32));
								v84 = v83;
								v85 = and_r(v77, v84);
								v86 = ld64n((fp as u64).wrapping_add(9984) as u64);
								v89 = and_r(v83, eq64(v86, a4));
								v90 = and_r(v77, v89);
								v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), v66);
								v92 = orr_r(v67, v90);
								v93 = bic_r(v77, v92);
								v94 = any(&v93);
								if v94 {
									v97 = v65.wrapping_add(1u32);
									(v64, v65, v66, v67) = (v93, v97, v91, v92);
									continue 'l12;
								} else {
									(v70, v71) = (v92, v91);
									break 'b17;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b17;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b17;
						}
					}
					v72 = bic_r(v58, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v57;
				break 'b5;
			}
		} else {
			v36 = i12c2704a07028acf(cx, fp.wrapping_add(0), v2, v15, v19, v24, a3, a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `wn_vadd`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27f5ef2d5ce323ed(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v25: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	v2 = k;
	v12 = fla((fp as u64).wrapping_add(1792), 4);
	v25 = (fp as u64).wrapping_add(1792);
	v13 = i34e631e7ff416129(cx, fp.wrapping_add(7168), v2, a0, splat64(a1 as u64), a2, a4, true, a5, v25);
	v14 = i45ff0f918e317e7b(cx, fp.wrapping_add(7168), v2, a0, 1u32, a3, v25, v13);
	v15 = add_r(v14, splat(8u32 as u32));
	v17 = lda_u32_o(add64(a0, splat64(384u64 as u64)), v2);
	sta_u32_o(add64(a0, cat_w(add_r(v15, mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2, a6);
	return ;
}

/// `ch_insert_patterns`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i285db04d97d1a7b4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: bool, a3: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v54: R<1>;
	let mut v40: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v47: u32;
	let mut v51: u32;
	let mut v58: R<1>;
	let mut v62: bool;
	let mut v59: bool;
	let mut v64: bool;
	let mut v421: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v79: bool;
	let mut v82: bool;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v105: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v119: u32;
	let mut v117: R<1>;
	let mut v413: u32;
	let mut v130: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v180: R<1>;
	let mut v163: R<2>;
	let mut v167: u32;
	let mut v169: R<2>;
	let mut v170: u32;
	let mut v176: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v276: R<2>;
	let mut v429: u64;
	let mut v277: R<2>;
	let mut v430: u64;
	let mut v278: R<2>;
	let mut v431: u64;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v292: bool;
	let mut v295: bool;
	let mut v194: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v405: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: u32;
	let mut v212: u32;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v222: R<1>;
	let mut v297: bool;
	let mut v300: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v247: u32;
	let mut v248: bool;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v223: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v302: bool;
	let mut v305: bool;
	let mut v271: R<1>;
	let mut v308: bool;
	let mut v311: bool;
	let mut v313: bool;
	let mut v316: R<1>;
	let mut v322: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v325: R<1>;
	let mut v328: u32;
	let mut v329: bool;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v350: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v347: u32;
	let mut v399: R<1>;
	let mut v403: u32;
	let mut v359: u32;
	let mut v369: u32;
	let mut v393: bool;
	let mut v371: u32;
	let mut v396: R<1>;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v30 = (((a0.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v37, v38) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v40 = 2560u32.wrapping_add(24u32.wrapping_mul(v37));
					v42 = a0.wrapping_add(((v40 as u64)));
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v47 = (((a0.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v51 = (((a0.wrapping_add(((v40.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 != 0u32)) {
						v58 = v38;
						break 'b7;
					} else {
						v62 = any(&v4);
						if v62 {
							'b16: {
								v64 = (v47 > 0u32);
								if v64 {
									v67 = (((v42 as u64)) as *const u32).read_unaligned();
									v72 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v67)) as u64))) as u64)) as *const u32).read_unaligned();
									v73 = i73673a85ea807c36(cx, fp.wrapping_add(10752), v4, a0, v72);
									v77 = (((a0.wrapping_add(((v73.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v79 = (((v77 & 16777216u32)) != 0u32);
									v82 = v79;
									break 'b16;
								} else {
									v82 = v64;
									break 'b16;
								}
							}
							'b21: {
								if v64 {
									v84 = (((v42 as u64)) as *const u32).read_unaligned();
									v89 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v84)) as u64))) as u64)) as *const u32).read_unaligned();
									v93 = (((a0.wrapping_add(((v89.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v96 = v93;
									break 'b21;
								} else {
									v96 = 0u32;
									break 'b21;
								}
							}
							if v62 {
								if ((0u32 < v47)) {
									(v98, v99) = (0u32, v38);
									'l26: loop {
										'b32: {
											'b31: {
												v105 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v43.wrapping_add(v98))) as u64))) as u64)) as *const u32).read_unaligned();
												v109 = (((a0.wrapping_add(((v105.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
												v110 = v105.wrapping_add(48u32);
												if v82 {
													v119 = ied531a178ae3f429(cx, fp.wrapping_add(9216), v4, a0, v105);
													if ((v119 == 3u32)) {
														v117 = v99;
														break 'b32;
													} else {
														break 'b31;
													}
												} else {
													break 'b31;
												}
											}
											if v62 {
												i5e29b1438a526371(cx, fp.wrapping_add(9216), v4, a0, a1, v34, v96, v105, a2, a3);
												i5561fcce61a037c6(cx, fp.wrapping_add(9216), v4, a0, v105);
												if v62 {
													if ((0u32 < v109)) {
														(v130, v131, v132) = (v110, v99, 0u32);
														'l45: loop {
															'b50: {
																v135 = (((a0.wrapping_add(((v130 as u64))) as u64)) as *const u32).read_unaligned();
																v139 = (((a0.wrapping_add(((v130.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v142 = a0.wrapping_add(((v130.wrapping_add(8u32) as u64)));
																v143 = (((v142 as u64)) as *const u32).read_unaligned();
																v147 = (((a0.wrapping_add(((v130.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v151 = (((a0.wrapping_add(((v130.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v135 == 2u32)) {
																	v159 = (v147 & 33423360u32);
																	if ((v159 != 0u32)) {
																		v163 = fla((fp as u64).wrapping_add(6656), 4);
																		v167 = (((a0.wrapping_add(((v130.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																		{ let v = splat(v167 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																		v169 = fla((fp as u64).wrapping_add(6912), 4);
																		v170 = (((v142 as u64)) as *const u32).read_unaligned();
																		{ let v = splat(v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v170)))) as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																		v176 = fla((fp as u64).wrapping_add(7168), 4);
																		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																		(v182, v183, v184) = (v4, v131, v10);
																		'l51: loop {
																			v185 = any(&v182);
																			if v185 {
																				v187 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																				v189 = clt_r(v187, splat(8u32 as u32));
																				v190 = and_r(v182, v189);
																				v191 = any(&v190);
																				if v191 {
																					'b72: {
																						v194 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																						v199 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(splat(v147 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(splat(17u32 as u32), v194).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32));
																						v200 = and_r(v190, v199);
																						v201 = any(&v200);
																						if v201 {
																							'b76: {
																								v204 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																								v205 = add_r(v204, splat(28u32 as u32));
																								v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v200, v205), 1);
																								v209 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																								v210 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																								v211 = (((fp as u64).wrapping_add(6912).wrapping_add(first(&v200) as u64 * 4)) as *const u32).read_unaligned();
																								v212 = (((fp as u64).wrapping_add(6656).wrapping_add(first(&v200) as u64 * 4)) as *const u32).read_unaligned();
																								v213 = i4393426f9048ed9b(cx, fp.wrapping_add(9216), v200, a0, v211, v212, 1u32);
																								v215 = and_r(v208, splat(((!v213)) as u32));
																								v216 = cne_r(v215, splat(0u32 as u32));
																								v217 = v216;
																								v218 = and_r(v200, v217);
																								v219 = any(&v218);
																								if v219 {
																									v234 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																									v235 = add_r(v234, splat(4u32 as u32));
																									v238 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v218, v235), 1);
																									v239 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																									v240 = add_r(v239, splat(8u32 as u32));
																									v243 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v218, v240), 1);
																									v245 = orr_r(v243, R([{ let r = 0usize; vshlq_u32(v215.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
																									v246 = (words1(v238)[first(&v218) & 15] as u32);
																									v247 = (words1(v245)[first(&v218) & 15] as u32);
																									v248 = ib49c94bc31192058(cx, fp.wrapping_add(9216), v218, a0, v30, v32, v246, v247);
																									v249 = bsl_r(v218, splat(if v248 { u32::MAX } else { 0 }), v216);
																									v252 = v249;
																									break 'b76;
																								} else {
																									v252 = v216;
																									break 'b76;
																								}
																							}
																							v253 = v252;
																							v254 = and_r(v200, v253);
																							v256 = bsl_r(v254, add_r(v183, splat(1u32 as u32)), v183);
																							v222 = v256;
																							break 'b72;
																						} else {
																							v222 = v183;
																							break 'b72;
																						}
																					}
																					'b81: {
																						v223 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																						v228 = ceq_r(R([{ let r = 0usize; vshlq_u32(splat(v159 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(add_r(splat(17u32 as u32), v223), splat(1u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(0u32 as u32));
																						v229 = and_r(v190, v228);
																						v230 = orr_r(v184, v229);
																						v231 = bic_r(v190, v230);
																						v232 = any(&v231);
																						if v232 {
																							v258 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																							v259 = add_r(v258, splat(8u32 as u32));
																							v262 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v231, v259), 1);
																							{ let v = add_r(v258, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v262)))); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v231, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																							break 'b81;
																						} else {
																							break 'b81;
																						}
																					}
																					if v232 {
																						v271 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																						{ let v = add_r(v271, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v231, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																						(v182, v183, v184) = (v231, v222, v230);
																						continue 'l51;
																					} else {
																						v180 = v222;
																						break 'b50;
																					}
																				} else {
																					v180 = v183;
																					break 'b50;
																				}
																			} else {
																				v180 = v183;
																				break 'b50;
																			}
																		}
																	} else {
																		v180 = v131;
																		break 'b50;
																	}
																} else {
																	v180 = v131;
																	break 'b50;
																}
															}
															'b58: {
																if v62 {
																	'b61: {
																		v276 = fla((fp as u64).wrapping_add(6656), 4);
																		v429 = (fp as u64).wrapping_add(6656);
																		v277 = fla((fp as u64).wrapping_add(6912), 4);
																		v430 = (fp as u64).wrapping_add(6912);
																		v278 = fla((fp as u64).wrapping_add(7168), 4);
																		v431 = (fp as u64).wrapping_add(7168);
																		v279 = iceaf0f1dad5e3dec(cx, fp.wrapping_add(9216), v4, splat64(a0 as u64), splat(v130 as u32), v429, v430, v431);
																		v280 = v279;
																		v281 = and_r(v4, v280);
																		v282 = bic_r(v4, v280);
																		v283 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																		v285 = bsl_r(v282, splat(0u32 as u32), add_r(v283, splat(1u32 as u32)));
																		v286 = (v135 != 5u32);
																		if v286 {
																			v292 = (v135 != 7u32);
																			v295 = v292;
																			break 'b61;
																		} else {
																			v295 = v286;
																			break 'b61;
																		}
																	}
																	'b73: {
																		if v295 {
																			v297 = (v135 != 9u32);
																			v300 = v297;
																			break 'b73;
																		} else {
																			v300 = v295;
																			break 'b73;
																		}
																	}
																	'b82: {
																		if v300 {
																			v302 = (v135 != 10u32);
																			v305 = v302;
																			break 'b82;
																		} else {
																			v305 = v300;
																			break 'b82;
																		}
																	}
																	'b87: {
																		if v305 {
																			v308 = (((v147 & 255u32)) == 255u32);
																			v311 = v308;
																			break 'b87;
																		} else {
																			v311 = v305;
																			break 'b87;
																		}
																	}
																	'b92: {
																		if v311 {
																			v313 = (v151 != 0u32);
																			if v313 {
																				v316 = splat(if v313 { u32::MAX } else { 0 });
																				break 'b92;
																			} else {
																				v322 = cne_r(v285, splat(0u32 as u32));
																				v316 = v322;
																				break 'b92;
																			}
																		} else {
																			v316 = splat(if v311 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b95: {
																		v317 = v316;
																		v318 = and_r(v4, v317);
																		v319 = any(&v318);
																		if v319 {
																			v325 = orr_r(splat(v143 as u32), R([{ let r = 0usize; vshlq_u32(v285.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
																			v328 = (words1(orr_r(v325, splat(v151.wrapping_shl(16u32 as u32) as u32)))[first(&v318) & 15] as u32);
																			v329 = ib49c94bc31192058(cx, fp.wrapping_add(9216), v318, a0, v30, v32, v139, v328);
																			v330 = bsl_r(v318, splat(if v329 { u32::MAX } else { 0 }), v316);
																			v333 = v330;
																			break 'b95;
																		} else {
																			v333 = v316;
																			break 'b95;
																		}
																	}
																	'b100: {
																		v334 = v333;
																		v335 = and_r(v4, v334);
																		v337 = bsl_r(v335, add_r(v180, splat(1u32 as u32)), v180);
																		if v62 {
																			if ((0u32 < v143)) {
																				(v339, v340) = (0u32, 0u32);
																				'l101: loop {
																					'b114: {
																						'b109: {
																							v347 = (((a0.wrapping_add(((v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v339)))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v347 == 1u32)) {
																								break 'b109;
																							} else {
																								if ((v347 == 4u32)) {
																									break 'b109;
																								} else {
																									if ((v347 == 5u32)) {
																										break 'b109;
																									} else {
																										v369 = v340;
																										break 'b114;
																									}
																								}
																							}
																						}
																						v359 = (v340 | 1u32.wrapping_shl(v339 as u32));
																						v369 = v359;
																						break 'b114;
																					}
																					if v62 {
																						v371 = v339.wrapping_add(1u32);
																						if v62 {
																							if ((v371 < v143)) {
																								(v339, v340) = (v371, v369);
																								continue 'l101;
																							} else {
																								v350 = v369;
																								break 'b100;
																							}
																						} else {
																							v350 = v369;
																							break 'b100;
																						}
																					} else {
																						v350 = v369;
																						break 'b100;
																					}
																				}
																			} else {
																				v350 = 0u32;
																				break 'b100;
																			}
																		} else {
																			v350 = 0u32;
																			break 'b100;
																		}
																	}
																	'b108: {
																		if ((v135 == 1u32)) {
																			if ((((v147.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																				if ((((v147 & 255u32)) == 255u32)) {
																					if ((v350 != 0u32)) {
																						v393 = ib49c94bc31192058(cx, fp.wrapping_add(9216), v4, a0, v30, v32, v139, ((v143 | v350.wrapping_shl(16u32 as u32))));
																						if v393 {
																							v396 = add_r(v337, splat(1u32 as u32));
																							v399 = v396;
																							break 'b108;
																						} else {
																							v399 = v337;
																							break 'b108;
																						}
																					} else {
																						v399 = v337;
																						break 'b108;
																					}
																				} else {
																					v399 = v337;
																					break 'b108;
																				}
																			} else {
																				v399 = v337;
																				break 'b108;
																			}
																		} else {
																			v399 = v337;
																			break 'b108;
																		}
																	}
																	v403 = v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v143))));
																	(v289, v290) = (v403, v399);
																	break 'b58;
																} else {
																	(v289, v290) = (v130, v180);
																	break 'b58;
																}
															}
															if v62 {
																v405 = v132.wrapping_add(1u32);
																if v62 {
																	if ((v405 < v109)) {
																		(v130, v131, v132) = (v289, v290, v405);
																		continue 'l45;
																	} else {
																		v117 = v290;
																		break 'b32;
																	}
																} else {
																	v117 = v290;
																	break 'b32;
																}
															} else {
																v117 = v290;
																break 'b32;
															}
														}
													} else {
														v117 = v99;
														break 'b32;
													}
												} else {
													v117 = v99;
													break 'b32;
												}
											} else {
												v117 = v99;
												break 'b32;
											}
										}
										if v62 {
											v413 = v98.wrapping_add(1u32);
											if v62 {
												if ((v413 < v47)) {
													(v98, v99) = (v413, v117);
													continue 'l26;
												} else {
													v58 = v117;
													break 'b7;
												}
											} else {
												v58 = v117;
												break 'b7;
											}
										} else {
											v58 = v117;
											break 'b7;
										}
									}
								} else {
									v58 = v38;
									break 'b7;
								}
							} else {
								v58 = v38;
								break 'b7;
							}
						} else {
							v58 = v38;
							break 'b7;
						}
					}
				}
				v59 = any(&v4);
				if v59 {
					v421 = v37.wrapping_add(1u32);
					if v59 {
						if ((v421 < a1)) {
							(v37, v38) = (v421, v58);
							continue 'l3;
						} else {
							v54 = v58;
							break 'b4;
						}
					} else {
						v54 = v58;
						break 'b4;
					}
				} else {
					v54 = v58;
					break 'b4;
				}
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `enc_stats`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i287141440c72a62a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v0: R<1>;
	let mut v29: i64;
	let mut v33: i64;
	let mut v37: u64;
	let mut v41: i64;
	let mut v45: u64;
	let mut v49: i64;
	let mut v53: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: i64;
	let mut v69: i64;
	let mut v73: i64;
	let mut v74: u64;
	let mut v75: u64;
	v0 = k;
	v29 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	v33 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	v37 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	v41 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	v45 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	v53 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v61 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	v65 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	v69 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	v73 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	v74 = (fp as u64).wrapping_add(3584);
	v75 = a2.wrapping_add(v74);
	(((v75.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v29);
	(((v75.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v33);
	(((v75.wrapping_add(16u64) as u64)) as *mut i64).write_unaligned(v65);
	(((v75.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(v69);
	(((v75.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned(v73);
	(((v75.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v37);
	(((v75.wrapping_add(48u64) as u64)) as *mut i64).write_unaligned(v41);
	(((v75.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v45);
	(((v75.wrapping_add(64u64) as u64)) as *mut i64).write_unaligned(v49);
	(((v75.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v53);
	(((v75.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v57);
	(((v75.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v61);
	return ;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28a12980d1d050b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64_o(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32_o(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 1]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16_o(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8_o(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 1])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<1, 2>(cat_w(v57, R([vdupq_n_u32(0); 1]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 1]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = i8d9da521af2d34d2(cx, fp.wrapping_add(0), v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `wave_head_groups_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28b6f811660d1c7b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v15: R<1>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: R<2>;
	let mut v73: u64;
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
	let mut v109: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: bool;
	let mut v179: bool;
	let mut v177: bool;
	let mut v184: bool;
	let mut v182: bool;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u32;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v229: u32;
	let mut v231: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v295: R<2>;
	let mut v297: u32;
	let mut v298: u32;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<2>;
	let mut v305: u32;
	let mut v306: u32;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v316: R<2>;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: R<1>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	v15 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (fp as u64).wrapping_add(7936);
	v69 = (fp as u64).wrapping_add(46080);
	i9698089b3dd3cd53(cx, fp.wrapping_add(29184), v15, v68.wrapping_sub(v69));
	v72 = fla((fp as u64).wrapping_add(7936), 176);
	v73 = (l64(v72)[first(&v15) & 15] as u64);
	core::ptr::copy((v73 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	v75 = iaa5f307f01ec3341(cx, fp.wrapping_add(29184), v15, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v79 = id1ba8af78dbc54b1(cx, fp.wrapping_add(29184), v15, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v66) as u64)));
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
			v109 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(16u32) as u32), a28);
			v114 = (((v93.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v116 = cge_r(v109, splat(v114 as u32));
			v117 = and_r(v15, v116);
			v118 = bic_r(v15, v117);
			v119 = any(&v118);
			if v119 {
				v122 = (((v83.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v123 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v122);
				v125 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v126 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v125);
				v128 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v129 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v128);
				v131 = (((v83.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v132 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v131);
				v134 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v134);
				v137 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v138 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v137);
				v140 = (((v83.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v141 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v140);
				v142 = (((v86 as u64)) as *const u32).read_unaligned();
				v144 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v83.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v149 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v148);
				v151 = (((v83.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v152 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v151);
				v154 = (((v83.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v155 = i69bb0c54529c180e(cx, fp.wrapping_add(29184), v118, v68, v154);
				v156 = (fp as u64).wrapping_add(22528);
				v157 = (fp as u64).wrapping_add(32768);
				id0567631421cdd28(cx, fp.wrapping_add(29184), v118, v83, v149, v152, 5u32, v144, 2u32, v155, v156.wrapping_sub(v157));
				v160 = fla((fp as u64).wrapping_add(22528), 56);
				v161 = (l64(v160)[first(&v118) & 15] as u64);
				core::ptr::copy((v161 as u64) as *const u8, (v156 as u64) as *mut u8, 56);
				v163 = fla((fp as u64).wrapping_add(26112), 24);
				v164 = i122b1e93dcb0c15b(cx, fp.wrapping_add(29184), v118, splat64(v68 as u64), splat64(v123 as u64), splat64(v126 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v156 as u64), splat64(v135 as u64), splat64(v138 as u64), v109, v142, v144, v163);
				v166 = ceq_r(v164, splat(4294967295u32 as u32));
				v167 = and_r(v118, v166);
				v168 = orr_r(v117, v167);
				v169 = bic_r(v118, v168);
				v170 = any(&v169);
				if v170 {
					'b14: {
						v173 = (v146 == 2u32);
						if v173 {
							v179 = v173;
							break 'b14;
						} else {
							v177 = (v146 == 5u32);
							v179 = v177;
							break 'b14;
						}
					}
					'b17: {
						if v179 {
							v184 = v179;
							break 'b17;
						} else {
							v182 = (v146 == 6u32);
							v184 = v182;
							break 'b17;
						}
					}
					'b20: {
						if v184 {
							v186 = i76ef80cba76f4c9a(cx, fp.wrapping_add(29184), v169, v138, v164);
							v187 = fla((fp as u64).wrapping_add(26120), 24);
							v188 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
							v189 = fla((fp as u64).wrapping_add(26116), 24);
							v190 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
							v191 = iebe573670a0e1b74(cx, fp.wrapping_add(29184), v169, v141, v138, v186, v188, v190);
							v194 = v191;
							break 'b20;
						} else {
							v194 = splat(4294967295u32 as u32);
							break 'b20;
						}
					}
					'b25: {
						v195 = fla((fp as u64).wrapping_add(26132), 24);
						v196 = ld_u32(((fp as u64).wrapping_add(26132)) as *const u8, iota(0), 24);
						v197 = cat_w(v196, R([vdupq_n_u32(0); 1]));
						v199 = cne_r(v194, splat(4294967295u32 as u32));
						v200 = and_r(v169, v199);
						v201 = any(&v200);
						if v201 {
							v203 = add_r(v194, splat(8u32 as u32));
							v204 = v141.wrapping_add(384u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = 8u32.wrapping_mul(v205);
							v208 = add_r(add_r(v203, splat(v206 as u32)), splat(24u32 as u32));
							v211 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v200, v208), 1);
							v214 = cne_r(and_r(v211, splat(1u32 as u32)), splat(0u32 as u32));
							v215 = bic_r(v200, v214);
							v218 = bsl_w(v200, orr_r(splat64((1i64 as i64) as u64), bsl_w(v215, splat64((0i64 as i64) as u64), splat64((2i64 as i64) as u64))), splat64((0i64 as i64) as u64));
							v219 = (((v204 as u64)) as *const u32).read_unaligned();
							v220 = 8u32.wrapping_mul(v219);
							v222 = add_r(add_r(v203, splat(v220 as u32)), splat(8u32 as u32));
							v225 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v200, v222), 1);
							v227 = bsl_w(v200, cat_w(v225, R([vdupq_n_u32(0); 1])), v197);
							v228 = (((v204 as u64)) as *const u32).read_unaligned();
							v229 = 8u32.wrapping_mul(v228);
							v231 = add_r(add_r(v203, splat(v229 as u32)), splat(32u32 as u32));
							v234 = ldg_u64_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v200, v231), 1);
							v235 = bsl_w(v200, v234, splat64((0i64 as i64) as u64));
							if ((v146 == 5u32)) {
								v295 = bsl_w(v200, mul64(v227, splat64((2i64 as i64) as u64)), v197);
								(v239, v240, v241, v242, v243) = (v218, splat64((0i64 as i64) as u64), v295, splat64((0i64 as i64) as u64), v235);
								break 'b25;
							} else {
								v297 = (((v204 as u64)) as *const u32).read_unaligned();
								v298 = 8u32.wrapping_mul(v297);
								v300 = add_r(add_r(v203, splat(v298 as u32)), splat(0u32 as u32));
								v303 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v200, v300), 1);
								v304 = cat_w(v303, R([vdupq_n_u32(0); 1]));
								v305 = (((v204 as u64)) as *const u32).read_unaligned();
								v306 = 8u32.wrapping_mul(v305);
								v308 = add_r(add_r(v203, splat(v306 as u32)), splat(4u32 as u32));
								v311 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v200, v308), 1);
								v316 = bsl_w(v200, orr_r(v304, shl64(cat_w(v311, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), splat64((0i64 as i64) as u64));
								v317 = (((v204 as u64)) as *const u32).read_unaligned();
								v318 = 8u32.wrapping_mul(v317);
								v320 = add_r(add_r(v203, splat(v318 as u32)), splat(40u32 as u32));
								v323 = ldg_u64_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v200, v320), 1);
								v324 = bsl_w(v200, v323, splat64((0i64 as i64) as u64));
								(v239, v240, v241, v242, v243) = (v218, v316, v227, v324, v235);
								break 'b25;
							}
						} else {
							(v239, v240, v241, v242, v243) = (splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), v197, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b25;
						}
					}
					v244 = i76ef80cba76f4c9a(cx, fp.wrapping_add(29184), v169, v138, v164);
					v245 = fla((fp as u64).wrapping_add(26116), 24);
					v246 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v249 = add_r(v244, mul_r(splat(8u32 as u32), add_r(v246, splat(0u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v249, 1, v169, v239);
					v253 = i76ef80cba76f4c9a(cx, fp.wrapping_add(29184), v169, v138, v164);
					v254 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v257 = add_r(v253, mul_r(splat(8u32 as u32), add_r(v254, splat(1u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v257, 1, v169, v240);
					v261 = i76ef80cba76f4c9a(cx, fp.wrapping_add(29184), v169, v138, v164);
					v262 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v265 = add_r(v261, mul_r(splat(8u32 as u32), add_r(v262, splat(2u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v265, 1, v169, v241);
					v269 = i76ef80cba76f4c9a(cx, fp.wrapping_add(29184), v169, v138, v164);
					v270 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v273 = add_r(v269, mul_r(splat(8u32 as u32), add_r(v270, splat(3u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v273, 1, v169, v242);
					v277 = i76ef80cba76f4c9a(cx, fp.wrapping_add(29184), v169, v138, v164);
					v278 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v281 = add_r(v277, mul_r(splat(8u32 as u32), add_r(v278, splat(4u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v281, 1, v169, v243);
					v285 = i76ef80cba76f4c9a(cx, fp.wrapping_add(29184), v169, v138, v164);
					v286 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
					v289 = add_r(v285, mul_r(splat(8u32 as u32), add_r(v286, splat(5u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v289, 1, v169, splat64((0i64 as i64) as u64));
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

/// `ic_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28bc07bbee29c4ca(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i311a1dd8c86217bb(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `intern_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28bc8f23810fb129(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i64;
	let mut v35: i32;
	let mut v39: u32;
	let mut v44: u64;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u64;
	let mut v54: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v68: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i64);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v39 = (v32.wrapping_add((((v35 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					v44 = (((v18.wrapping_add(((v39.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					ifa13f3672b49b62e(cx, fp.wrapping_add(3072), v2, a0, v28, v44);
					v46 = any(&v2);
					if v46 {
						v68 = v27.wrapping_add(1u32);
						if v46 {
							if ((v68 < v24)) {
								v27 = v68;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v48 = a4.wrapping_add(a3);
		v51 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v51 as u64)) as *mut u64).write_unaligned(((v48 as u64)));
		v54 = a5.wrapping_add(a6);
		v57 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v57 as u64)) as *mut u64).write_unaligned(((v54 as u64)));
		v62 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v62 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `merge_encwords`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i291efb7ef0341ac6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ifb655d20cee97e68(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i293ed1c7fb6d23de(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	'b5: {
		v1 = k;
		v11 = 0u32;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v22 = i8e6c54258fbdf2b2(cx, fp.wrapping_add(2560), v1, a0, v21, a4);
		v23 = i47dfd46a6356521d(cx, fp.wrapping_add(2560), v1, a0, v21);
		v25 = ceq_r(v23, splat(0u32 as u32));
		v26 = and_r(v1, v25);
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = ia6831a88f2d0de84(cx, fp.wrapping_add(2560), v27, a0, v22);
				v31 = v30;
				v32 = and_r(v27, v31);
				v33 = bic_r(v27, v31);
				v34 = any(&v32);
				if v34 {
					v39 = add_r(v22, splat(4u32 as u32));
					v42 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v32, v39), 1);
					v44 = add_r(sub_r(v42, splat(1u32 as u32)), splat(0u32 as u32));
					v47 = v44;
					break 'b6;
				} else {
					v47 = splat(v11 as u32);
					break 'b6;
				}
			}
			'b9: {
				v48 = any(&v33);
				if v48 {
					v50 = add_r(v22, splat(4u32 as u32));
					v53 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v33, v50), 1);
					v54 = bsl_r(v33, v53, v47);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v47;
					break 'b9;
				}
			}
			v58 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(2560), v27, a1, v57);
			v59 = bsl_r(v27, v58, splat(4294967295u32 as u32));
			v37 = v59;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i293f40fb9a5e169c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i4ab5a0bbcef8f100(cx, fp.wrapping_add(3072), v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = ia250fc46d90e3a1e(cx, fp.wrapping_add(2048), v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i0aea88eb0c6bfd8e(cx, fp.wrapping_add(2048), v34, a0, a1, v17);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2947302d9e5ca39c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	'b5: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v13 = (l64(a0)[first(&v4) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i76603762b184759b(cx, fp.wrapping_add(2560), v4, a0, a2);
				v21 = lda_u32(add64(v19, splat64(4u64 as u64)), v4);
				v23 = ceq_r(v21, splat(0u32 as u32));
				v24 = and_r(v4, v23);
				v25 = any(&v24);
				if v25 {
					v31 = i8e61d5770149960d(cx, fp.wrapping_add(2560), v24, v19, a1);
					(v34, v35) = (v24, v31);
					break 'b6;
				} else {
					(v34, v35) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v36 = bic_r(v4, v34);
			v37 = any(&v36);
			if v37 {
				v39 = i76603762b184759b(cx, fp.wrapping_add(2560), v36, a0, splat(0u32 as u32));
				v40 = i8e61d5770149960d(cx, fp.wrapping_add(2560), v36, v39, a1);
				v42 = i967bbf95e6d103a5(cx, fp.wrapping_add(2560), v36, add64(v19, splat64(8u64 as u64)), a1);
				v44 = lda_u32(add64(v19, splat64(0u64 as u64)), v36);
				v45 = ceq_r(v44, splat(0u32 as u32));
				v48 = orr_r(v45, cge_r(v44, splat(63u32 as u32)));
				v49 = and_r(v36, v48);
				v51 = bsl_w(v49, add64(v42, v40), v35);
				v52 = orr_r(v34, v49);
				v53 = bic_r(v36, v52);
				v54 = any(&v53);
				if v54 {
					v58 = i967bbf95e6d103a5(cx, fp.wrapping_add(2560), v53, add64(v19, splat64(72u64 as u64)), a1);
					v59 = cat_w(v44, R([vdupq_n_u32(0); 1]));
					v64 = add64(v58, and_r(v40, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v59), splat(63))), splat64(1u64 as u64))));
					v69 = shlv64(add64(v42, sarv64(v40, and_r(lo::<1, 2>(cat_w(v44, R([vdupq_n_u32(0); 1]))), splat(63)))), and_r(lo::<1, 2>(v59), splat(63)));
					v73 = bsl_w(v53, orr_r(v69, v64), v51);
					v29 = v73;
					break 'b5;
				} else {
					v29 = v51;
					break 'b5;
				}
			} else {
				v29 = v35;
				break 'b5;
			}
		} else {
			v27 = i0771f9f22b0ed472(cx, fp.wrapping_add(0), v4, v13, a1, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29559b32999e11db(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v70: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v76: R<1>;
	let mut v83: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v16 = (l64(a0)[first(&v1) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30) = (v1, 0u32, splat(v11 as u32), v5);
			'l3: loop {
				'b7: {
					v34 = add64(a0, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v28)) as u64)) as u64));
					v35 = lda_u32(v34, v27);
					v37 = ne64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v38 = v37;
					v39 = and_r(v27, v38);
					v40 = any(&v39);
					if v40 {
						v45 = lda_u32(v34, v39);
						v48 = bsl_r(v39, eq64(cat_w(v45, R([vdupq_n_u32(0); 1])), a1), v37);
						v51 = v48;
						break 'b7;
					} else {
						v51 = v37;
						break 'b7;
					}
				}
				'b12: {
					v52 = v51;
					v53 = and_r(v27, v52);
					v54 = any(&v53);
					if v54 {
						'b13: {
							if ((v28 == 0u32)) {
								v70 = splat(5u32 as u32);
								break 'b13;
							} else {
								'b18: {
									v68 = (v28 == 2u32);
									if v68 {
										v78 = splat(if v68 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v76 = bsl_r(v53, splat(if ((v28 == 3u32)) { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }));
										v78 = v76;
										break 'b18;
									}
								}
								v79 = v78;
								v80 = bic_r(v53, v79);
								v81 = bsl_r(v80, splat(3u32 as u32), splat(4u32 as u32));
								v70 = v81;
								break 'b13;
							}
						}
						v72 = bsl_r(v53, ceq_r(v70, a2), v51);
						v59 = v72;
						break 'b12;
					} else {
						v59 = v51;
						break 'b12;
					}
				}
				'b21: {
					v60 = v59;
					v61 = and_r(v27, v60);
					v62 = bsl_r(v61, splat(v28 as u32), v29);
					v63 = orr_r(v30, v61);
					v64 = bic_r(v27, v63);
					v65 = any(&v64);
					if v65 {
						v83 = v28.wrapping_add(1u32);
						if v65 {
							if ((v83 < 7u32)) {
								(v27, v28, v29, v30) = (v64, v83, v62, v63);
								continue 'l3;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v42 = bic_r(v1, v63);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v62);
				v25 = v43;
				break 'b4;
			}
		} else {
			v23 = i83af6818abe595aa(cx, fp.wrapping_add(0), v1, v16, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i295a5688b184c3af(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64) {
	let mut v2: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v49: R<2>;
	let mut v51: u32;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v111: bool;
	let mut v76: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v113: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v78: R<1>;
	let mut v105: u32;
	let mut v121: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v91: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v135: u32;
	let mut v141: bool;
	let mut v102: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v143: R<1>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v180: R<2>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v197: u32;
	v2 = k;
	v19 = add64(a0, splat64(184u64 as u64));
	v20 = lda_u64(v19, v2);
	v22 = lda_u32_o(add64(v20, splat64(0u64 as u64)), v2);
	v23 = lda_u64(v19, v2);
	v25 = lda_u32_o(add64(v23, splat64(24u64 as u64)), v2);
	(v27, v28, v29, v30) = (v2, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v27);
			if v31 {
				v44 = clt_r(splat(v28 as u32), v25);
				v45 = and_r(v27, v44);
				v46 = any(&v45);
				if v46 {
					'b11: {
						v49 = lda_u64(v19, v45);
						v51 = 64u32.wrapping_add(v28.wrapping_mul(16u32));
						v54 = lda_u32(add64(v49, splat64(((v51 as u64)) as u64)), v45);
						v56 = cne_r(v54, splat(8u32 as u32));
						v57 = and_r(v45, v56);
						v58 = bic_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							v62 = lda_u64(v19, v58);
							v66 = lda_u32(add64(v62, splat64(((v51.wrapping_add(4u32) as u64)) as u64)), v58);
							v67 = ceq_r(v66, v22);
							(v73, v74, v75) = (v58, 0u32, v67);
							'l10: loop {
								'b23: {
									v76 = any(&v73);
									if v76 {
										v86 = and_r(clt_r(splat(v74 as u32), v66), v75);
										v87 = and_r(v73, v86);
										v88 = any(&v87);
										if v88 {
											v91 = lda_u64(v19, v87);
											v96 = lda_u8(add64(v91, splat64(((v51.wrapping_add(8u32).wrapping_add(v74) as u64)) as u64)), v87);
											v99 = bsl_r(v87, ceq_r(v96, splat(v74 as u32)), v75);
											if v88 {
												v102 = v74.wrapping_add(1u32);
												(v73, v74, v75) = (v87, v102, v99);
												continue 'l10;
											} else {
												v78 = v99;
												break 'b23;
											}
										} else {
											v78 = v75;
											break 'b23;
										}
									} else {
										v78 = v75;
										break 'b23;
									}
								}
								v80 = bsl_r(v58, orr_r(v29, v78), v29);
								v82 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
								(v70, v71) = (v80, v82);
								break 'b11;
							}
						} else {
							(v70, v71) = (v29, v30);
							break 'b11;
						}
					}
					if v46 {
						v105 = v28.wrapping_add(1u32);
						(v27, v28, v29, v30) = (v45, v105, v70, v71);
						continue 'l1;
					} else {
						(v33, v34) = (v71, v70);
						break 'b6;
					}
				} else {
					(v33, v34) = (v30, v29);
					break 'b6;
				}
			} else {
				(v33, v34) = (v30, v29);
				break 'b6;
			}
		}
		v35 = cle_r(v22, splat(8u32 as u32));
		v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 1])));
		v39 = and_r(v2, v38);
		v41 = bsl_r(v39, add_r(v33, splat(1u32 as u32)), v33);
		(v108, v109, v110) = (v2, 0u32, v41);
		'l9: loop {
			'b20: {
				v111 = any(&v108);
				if v111 {
					v116 = clt_r(splat(v109 as u32), v25);
					v117 = and_r(v108, v116);
					v118 = any(&v117);
					if v118 {
						v121 = lda_u64(v19, v117);
						v126 = lda_u32(add64(v121, splat64(((64u32.wrapping_add(v109.wrapping_mul(16u32)) as u64)) as u64)), v117);
						v129 = cne_r(and_r(v126, splat(1u32 as u32)), splat(0u32 as u32));
						v130 = and_r(v117, v129);
						v132 = bsl_r(v130, add_r(v110, splat(1u32 as u32)), v110);
						if v118 {
							v135 = v109.wrapping_add(1u32);
							(v108, v109, v110) = (v117, v135, v132);
							continue 'l9;
						} else {
							v113 = v132;
							break 'b20;
						}
					} else {
						v113 = v110;
						break 'b20;
					}
				} else {
					v113 = v110;
					break 'b20;
				}
			}
			(v138, v139, v140) = (v2, 0u32, splat(0u32 as u32));
			'l26: loop {
				'b33: {
					v141 = any(&v138);
					if v141 {
						v166 = clt_r(splat(v139 as u32), v25);
						v167 = and_r(v138, v166);
						v168 = any(&v167);
						if v168 {
							'b36: {
								v171 = lda_u64(v19, v167);
								v173 = lda_u32(add64(v171, splat64(12u64 as u64)), v167);
								v174 = cne_r(v173, splat(0u32 as u32));
								v175 = v174;
								v176 = and_r(v167, v175);
								v177 = any(&v176);
								if v177 {
									v180 = lda_u64(v19, v176);
									v185 = lda_u32(add64(v180, splat64(((64u32.wrapping_add(v139.wrapping_mul(16u32)) as u64)) as u64)), v176);
									v187 = bsl_r(v176, ceq_r(v185, splat(32u32 as u32)), v174);
									v190 = v187;
									break 'b36;
								} else {
									v190 = v174;
									break 'b36;
								}
							}
							v191 = v190;
							v192 = bic_r(v167, v191);
							v195 = bsl_r(v167, add_r(v140, bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32))), v140);
							if v168 {
								v197 = v139.wrapping_add(1u32);
								(v138, v139, v140) = (v167, v197, v195);
								continue 'l26;
							} else {
								v143 = v195;
								break 'b33;
							}
						} else {
							v143 = v140;
							break 'b33;
						}
					} else {
						v143 = v140;
						break 'b33;
					}
				}
				v144 = lda_u64(v19, v2);
				v146 = lda_u32_o(add64(v144, splat64(12u64 as u64)), v2);
				v148 = ceq_r(v146, splat(3u32 as u32));
				v149 = bic_r(v2, v148);
				v151 = add_r(v143, bsl_r(v149, splat(0u32 as u32), v22));
				v152 = fla((fp as u64).wrapping_add(9728), 20);
				v153 = add64(splat64(a1 as u64), v152);
				stj_u32(v2, v113, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v41, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v151, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v143, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v33, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				return ;
			}
		}
	}
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i298c835cd8358912(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i822d811b3fd72b67(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ix_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29b443aebc79cc98(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = ibe64ec72c2122569(cx, fp.wrapping_add(11264), v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `po_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a09fe448d170dab(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: u32;
	v1 = k;
	v8 = i59e28c49e6b69709(cx, fp.wrapping_add(12800), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v20, splat64((0i64 as i64) as u64), o)); }
					v26 = ib3e2468ee27189ef(cx, fp.wrapping_add(12800), v20, splat64(a0 as u64), splat64(a1 as u64), a2, v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a124338f4777db8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: i64;
	let mut v42: i32;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u64;
	let mut v115: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(((v22.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
		v30 = (((v20.wrapping_add(((v22.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
		v31 = v26.wrapping_add(v30);
		v35 = (((v20.wrapping_add(((v22.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = v22.wrapping_add(80u32);
		v39 = (((v36 & ((!7u32)))) as i64);
		v42 = (((v20.wrapping_add(((v36 as u64))) as u64)) as *const i32).read_unaligned();
		v46 = (v39.wrapping_add((((v42 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
		v49 = (v35 as u64);
		v50 = v49.wrapping_add(1u64);
		v53 = cat_w(and_r((lo::<1, 2>(a2)), splat(v35 as u32)), R([vdupq_n_u32(0); 1]));
		if ((0u64 < v50)) {
			(v56, v57, v58, v59, v60) = (v3, v53, splat(v19 as u32), v8, 0u64);
			'l3: loop {
				'b9: {
					v63 = add_r(splat(v46 as u32), mul_r(splat(8u32 as u32), (lo::<1, 2>(v57))));
					v66 = ld_u32(base_on(&v56, 0u64.wrapping_add((v20 as u64))), ix_on(v56, v63), 1);
					v68 = ceq_r(v66, splat(0u32 as u32));
					v69 = and_r(v56, v68);
					v70 = bsl_r(v69, splat(4294967295u32 as u32), v58);
					v71 = orr_r(v59, v69);
					v72 = bic_r(v56, v71);
					v73 = any(&v72);
					if v73 {
						'b10: {
							v82 = sub_r(v66, splat(1u32 as u32));
							v83 = add_r(v63, splat(4u32 as u32));
							v86 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v72, v83), 1);
							v87 = ceq_r(v86, v48);
							v89 = and_r(v87, cge_r(v82, splat(v26 as u32)));
							v91 = and_r(v89, clt_r(v82, splat(v31 as u32)));
							v92 = v91;
							v93 = and_r(v72, v92);
							v94 = any(&v93);
							if v94 {
								v103 = i510383c6fa59f491(cx, fp.wrapping_add(4608), v93, a0, sub_r(v82, splat(v26 as u32)), a1);
								v104 = bsl_r(v93, v103, v91);
								v107 = v104;
								break 'b10;
							} else {
								v107 = v91;
								break 'b10;
							}
						}
						v108 = v107;
						v109 = and_r(v72, v108);
						v110 = bsl_r(v109, v82, v70);
						v111 = orr_r(v71, v109);
						(v97, v98) = (v111, v110);
						break 'b9;
					} else {
						(v97, v98) = (v71, v70);
						break 'b9;
					}
				}
				v99 = bic_r(v56, v97);
				v100 = any(&v99);
				if v100 {
					v113 = v60.wrapping_add(1u64);
					v115 = and_r(add64(v57, splat64(1u64 as u64)), splat64(v49 as u64));
					if v100 {
						if ((v113 < v50)) {
							(v56, v57, v58, v59, v60) = (v99, v115, v98, v97, v113);
							continue 'l3;
						} else {
							(v75, v76) = (v97, v98);
							break 'b4;
						}
					} else {
						(v75, v76) = (v97, v98);
						break 'b4;
					}
				} else {
					(v75, v76) = (v97, v98);
					break 'b4;
				}
			}
		} else {
			(v75, v76) = (v8, splat(v19 as u32));
			break 'b4;
		}
	}
	v77 = bic_r(v3, v75);
	return bsl_r(v77, splat(4294967295u32 as u32), v76);
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2abecf7984c70744(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i5fc2077a63920129(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `po_key_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b08e76f9a7e48fe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words1(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words1(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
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

/// `ow_same_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b4554cdb6720215(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v27: R<1>;
	let mut v55: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	v17 = lda_u32_o(add64(a3, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	(v19, v20, v21, v22) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v31 = clt_r(splat(v20 as u32), v17);
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v38 = add64(add64(a3, cat_w(a4, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
					v42 = lda_u16(add64(v38, splat64(((2u32.wrapping_mul(v20) as u64)) as u64)), v32);
					v43 = v42;
					v44 = ica44846f06a6f6fe(cx, fp.wrapping_add(10240), v32, a0, a1, v43);
					v45 = ica44846f06a6f6fe(cx, fp.wrapping_add(10240), v32, a0, a2, v43);
					v47 = ne64(v44, v45);
					v48 = and_r(v32, v47);
					v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v21);
					v50 = orr_r(v22, v48);
					v51 = bic_r(v32, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v25, v26) = (v50, v49);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v3, v25);
		return bsl_r(v27, splat(if true { u32::MAX } else { 0 }), v26);
	}
}

/// `ukl_tg_exclusive_sum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b706c2eb3b712eb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v110: u32;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v98: u32;
	let mut v101: u32;
	let mut v102: u32;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: u32;
	let mut v121: u32;
	v1 = k;
	v11 = and_r(a1, splat(15));
	v12 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-4)) }]);
	v13 = a2.checked_div(16u32).unwrap_or(0);
	if ((v13 <= 1u32)) {
		v16 = fla((fp as u64).wrapping_add(2048), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v18 = i8dcd964bd375eeb3(cx, fp.wrapping_add(6144), v1, a0, v11);
		v19 = { let (mut _a, mut _ka) = ([0u32; 16], [0u32; 16]); vst1q_u32(_a.as_mut_ptr(), v18.0[0]); vst1q_u32(_ka.as_mut_ptr(), v1.0[0]); splat(if _ka[15] != 0 { _a[15] } else { 0 }) };
		{ let v = v19; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v21 = fla((fp as u64).wrapping_add(1792), 8);
		stj_u32(v1, sub_r(v18, a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
		v24 = fla((fp as u64).wrapping_add(1796), 8);
		v25 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]);
		stj_u32(v1, v25, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
		v27 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v31 = fla((fp as u64).wrapping_add(2048), 4);
			v32 = i8dcd964bd375eeb3(cx, fp.wrapping_add(4608), v1, a0, v11);
			{ let v = v32; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v35 = ceq_r(v11, splat(15u32 as u32));
			v36 = and_r(v1, v35);
			v37 = any(&v36);
			if v37 {
				v41 = add64(splat64(a3 as u64), mul64(cat_w(v12, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v42, v12, v36); for r in 0..1 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v13 <= 16u32)) {
				v50 = clt_r(v11, splat(v13 as u32));
				v51 = and_r(v1, v50);
				v52 = bic_r(v1, v50);
				v56 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v11.0[r], v51.0[r]) }]);
				v57 = bsl_r(v52, splat(0u32 as u32), v56);
				v58 = i8dcd964bd375eeb3(cx, fp.wrapping_add(4608), v1, v57, v11);
				v59 = fla((fp as u64).wrapping_add(1792), 8);
				v60 = sub_r(v58, v57);
				v62 = { let v = words1(v60); let l = words1(and_r(v12, splat(15u32 as u32))); let b = bits(&v1); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
				v63 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				stj_u32(v1, sub_r(add_r(v62, v63), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v67 = fla((fp as u64).wrapping_add(1796), 8);
				v68 = { let (mut _a, mut _ka) = ([0u32; 16], [0u32; 16]); vst1q_u32(_a.as_mut_ptr(), v58.0[0]); vst1q_u32(_ka.as_mut_ptr(), v1.0[0]); splat(if _ka[15] != 0 { _a[15] } else { 0 }) };
				stj_u32(v1, v68, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				'b13: {
					v72 = ceq_r(a1, splat(0u32 as u32));
					v73 = and_r(v1, v72);
					v74 = any(&v73);
					if v74 {
						'b16: {
							if v74 {
								if ((0u32 < v13)) {
									(v101, v102) = (0u32, 0u32);
									'l17: loop {
										v105 = a3.wrapping_add((((v101 as u64)).wrapping_mul(4u64)));
										v106 = (((v105 as u64)) as *const u32).read_unaligned();
										(((v105 as u64)) as *mut u32).write_unaligned(v102);
										v108 = v102.wrapping_add(v106);
										if v74 {
											v121 = v101.wrapping_add(1u32);
											if v74 {
												if ((v121 < v13)) {
													(v101, v102) = (v121, v108);
													continue 'l17;
												} else {
													v110 = v108;
													break 'b16;
												}
											} else {
												v110 = v108;
												break 'b16;
											}
										} else {
											v110 = v108;
											break 'b16;
										}
									}
								} else {
									v110 = 0u32;
									break 'b16;
								}
							} else {
								v110 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v110);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v85 = fla((fp as u64).wrapping_add(1792), 8);
				v89 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v12.0[r], v1.0[r]) }]);
				v90 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				stj_u32(v1, sub_r(add_r(v89, v90), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v94 = fla((fp as u64).wrapping_add(1796), 8);
				v98 = (((a3.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				stj_u32(v1, splat(v98 as u32), |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			}
		}
		v77 = fla((fp as u64).wrapping_add(1792), 8);
		v78 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `clif_f16_width`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b821173200051c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u32;
	v0 = k;
	v11 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v11.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32));
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b8e4a3ae63f2d24(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: i64, a5: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v31: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 384);
			v23 = fla((fp as u64).wrapping_add(20480), 384);
			v24 = (fp as u64).wrapping_add(20480);
			v25 = (fp as u64).wrapping_add(65536);
			i494d6f761e93c99b(cx, fp.wrapping_add(33792), v0, a0, v18, 0u32, a1, 1u32, a2, v24.wrapping_sub(v25));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v0, 384);
			v29 = id8de6f534f9a2dfd(cx, fp.wrapping_add(33792), v0, v22);
			(v33, v34, v35, v36) = (v0, v29, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = cne_r(v34, splat(4294967295u32 as u32));
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							'b12: {
								v50 = i5784cd38968006d9(cx, fp.wrapping_add(33792), v46, a0, splat(v18 as u32), v34, splat(2u32 as u32));
								v51 = eq64(v50, a3);
								v52 = v51;
								v53 = and_r(v46, v52);
								v54 = any(&v53);
								if v54 {
									v57 = i5784cd38968006d9(cx, fp.wrapping_add(33792), v53, a0, splat(v18 as u32), v34, splat(3u32 as u32));
									v59 = bsl_r(v53, eq64(v57, splat64(a4 as u64)), v51);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v51;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = any(&v64);
								if v65 {
									v67 = i5784cd38968006d9(cx, fp.wrapping_add(33792), v64, a0, splat(v18 as u32), v34, splat(4u32 as u32));
									v69 = bsl_r(v64, eq64(v67, splat64(a5 as u64)), v62);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v62;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v46, v73);
								v75 = any(&v74);
								if v75 {
									v77 = i5784cd38968006d9(cx, fp.wrapping_add(33792), v74, a0, splat(v18 as u32), v34, splat(5u32 as u32));
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v35);
									v80 = orr_r(v36, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v36, v35);
									break 'b18;
								}
							}
							v85 = bic_r(v46, v83);
							v86 = any(&v85);
							if v86 {
								v88 = id8de6f534f9a2dfd(cx, fp.wrapping_add(33792), v85, v22);
								(v33, v34, v35, v36) = (v85, v88, v84, v83);
								continue 'l4;
							} else {
								(v39, v40) = (v83, v84);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v0, v39);
				v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
				v31 = v42;
				break 'b3;
			}
		}
	}
	return v31;
}

