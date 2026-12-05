//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_semi_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c2a4f1daaba4709(cx: Cx) {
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
	i67d10a90569db391(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_has`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c99a4f3358f2491(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(13568), 352);
	v7 = fla((cx.fp as u64).wrapping_add(24832), 352);
	i96d7e7f9fef6a4ed(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, a0, a1, a2, a3);
	v9 = fla((cx.fp as u64).wrapping_add(66048), 352);
	cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(66048), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(24832), &v0, 352);
	v12 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cc04e46538e6763(cx: Cx) {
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
	ifa8ab4cb9d629493(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d21605318a47632(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v27: bool;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v6 = 0u32;
		v12 = ceq_r(a1, splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23, v24, v25, v26) = (v14, 0u32, splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v13);
			'l3: loop {
				'b9: {
					v27 = any(&v21);
					if v27 {
						v35 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v36 = bsl_r(v21, splat(v35 as u32), v23);
						v38 = clt_r(splat(v22 as u32), v36);
						v39 = and_r(v21, v38);
						v40 = any(&v39);
						if v40 {
							v49 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = bsl_r(v39, splat(v49 as u32), v24);
							v52 = ceq_r(v50, a1);
							v53 = and_r(v39, v52);
							v54 = bsl_r(v53, splat(v22 as u32), v25);
							v55 = orr_r(v26, v53);
							v56 = bic_r(v39, v55);
							v57 = any(&v56);
							if v57 {
								v60 = v22.wrapping_add(1u32);
								(v21, v22, v23, v24, v25, v26) = (v56, v60, v36, v50, v54, v55);
								continue 'l3;
							} else {
								(v29, v30) = (v55, v54);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v14, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v19 = v32;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `by_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d88fb77e1ac95b6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v33: R<2>;
	let mut v35: u64;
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
	let mut v51: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(0), 104);
	cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
	(v13, v14, v15, v16) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = fla((cx.fp as u64).wrapping_add(96), 104);
				v26 = ld_u32(((cx.fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
				v28 = clt_r(splat(v14 as u32), v26);
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = add64(v10, splat64(80u64 as u64));
					v35 = ((v14 as u64)).wrapping_mul(4u64);
					v36 = add64(v33, splat64(v35 as u64));
					v37 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v38 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a1, v37);
					v39 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v40 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v51 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v47, v51, v45, v46);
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

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dbb1a43e6f4389c(cx: Cx) {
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
	ie56b3361d3d056b2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e0aff30f3932b9b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i73df032219911ef1(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ea4f543e4b01889(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = i6997dc685e51abb1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i06188cf96e7da295(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8edb44eb1b1a06e7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: u64;
	let mut v170: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v208: u64;
	let mut v210: u64;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u64;
	let mut v224: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(143360);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = (cx.fp as u64).wrapping_add(19968);
					v109 = (cx.fp as u64).wrapping_add(26624);
					if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v70, v73, true);
					v111 = (cx.fp as u64).wrapping_add(145920);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v118 = (cx.fp as u64).wrapping_add(33280);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v120);
					v122 = (cx.fp as u64).wrapping_add(35328);
					idef47040e179673a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v121, v117);
					v124 = (cx.fp as u64).wrapping_add(129536);
					core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 64);
					core::ptr::copy((v122 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v128 = (((v122.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v129);
					v131 = (cx.fp as u64).wrapping_add(37632);
					v133 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v133);
					v135 = (cx.fp as u64).wrapping_add(126464);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (cx.fp as u64).wrapping_add(40960);
					i474718e2fca84754(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v134, v108, v139);
					v142 = (cx.fp as u64).wrapping_add(152064);
					core::ptr::copy((v142 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v140 as u64) as *const u8, (v131 as u64) as *mut u8, 104);
					v146 = (((v140.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v148 = (((v140.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v128.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((v150 != 0u32)) {
						v156 = v148;
						break 'b12;
					} else {
						v156 = v146;
						break 'b12;
					}
				}
				'b15: {
					v157 = id71bf637ff8772eb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v115);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v159 = (((v135 as u64)) as *const u64).read_unaligned();
					v161 = (((v159.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v164 = clt_r(v96, splat(v157.wrapping_mul(v161) as u32));
					v165 = and_r(v105, v164);
					v166 = any(&v165);
					if v166 {
						v168 = (cx.fp as u64).wrapping_add(44544);
						i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v108, v130);
						v170 = (cx.fp as u64).wrapping_add(163328);
						core::ptr::copy((v170 as u64) as *const u8, (v168 as u64) as *mut u8, 472);
						i60506533253596d9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v108, v130, v168, v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v176 = (((v135 as u64)) as *const u64).read_unaligned();
					v178 = (((v176.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v180 = clt_r(v96, splat(v178 as u32));
					v181 = and_r(v105, v180);
					v182 = any(&v181);
					if v182 {
						i1f8148e5271d6f8f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v181, v108, v118, v130, v96);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v187 = (cx.fp as u64).wrapping_add(59648);
					i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
					v189 = (cx.fp as u64).wrapping_add(141824);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 216);
					v191 = (((v187 as u64)) as *const u32).read_unaligned();
					v192 = (cx.fp as u64).wrapping_add(66560);
					i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
					core::ptr::copy((v189 as u64) as *const u8, (v192 as u64) as *mut u8, 216);
					v196 = (((v192.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v197 = v191.wrapping_add(v196);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v199 = (((v135 as u64)) as *const u64).read_unaligned();
					v201 = (((v199.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v204 = clt_r(v96, splat(v197.wrapping_mul(v201) as u32));
					v205 = and_r(v105, v204);
					v206 = any(&v205);
					if v206 {
						v208 = (cx.fp as u64).wrapping_add(73472);
						i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v205, v108, v130);
						v210 = (cx.fp as u64).wrapping_add(163328);
						core::ptr::copy((v210 as u64) as *const u8, (v208 as u64) as *mut u8, 472);
						i47a8411c68b50cf0(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v205, v130, v131, v208, v156, v96);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v215 = (cx.fp as u64).wrapping_add(88576);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
				core::ptr::copy((v189 as u64) as *const u8, (v215 as u64) as *mut u8, 216);
				v218 = (((v215 as u64)) as *const u32).read_unaligned();
				v219 = (cx.fp as u64).wrapping_add(95488);
				i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108, v130);
				v221 = (cx.fp as u64).wrapping_add(163328);
				core::ptr::copy((v221 as u64) as *const u8, (v219 as u64) as *mut u8, 472);
				v224 = (((v219.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v228 = clt_r(v96, splat(v218.wrapping_mul(v224.wrapping_add(1u32)) as u32));
				v229 = and_r(v105, v228);
				v230 = any(&v229);
				if v230 {
					v232 = (cx.fp as u64).wrapping_add(110592);
					i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v229, v108, v130);
					core::ptr::copy((v221 as u64) as *const u8, (v232 as u64) as *mut u8, 472);
					iabbe2ae193ba6583(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v229, v130, v131, v232, v156, v96);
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

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f193332f0a24b37(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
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
		v12 = iee3670c58a7d5a01(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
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

/// `consolidate_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f290c2833b6dcdc(cx: Cx) {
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
	ib09098085eb2a4c6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f30984ca76c08c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `semi_change_semi_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fdb2c6a47ddb0e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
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
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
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
			v122 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			v128 = (((v66.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v128);
			ie27ed4bf6338374f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, true, v123, v126, v129, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `ix_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9044fe9900437c83(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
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
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v96: R<1>;
	let mut v81: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v21 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v86 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v81)), R([vdupq_n_u32(0); 1]))), v76);
											v87 = ibb30726431361707(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v96 = add_r(v32, a4);
						(v31, v32, v33, v34) = (v41, v96, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i908c91d398b5ed60(cx: Cx) {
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
	i94085ebcb9256a91(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i909021044c334f6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v142: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v154: u32;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v160: u32;
	let mut v162: u32;
	let mut v231: R<1>;
	let mut v232: u32;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v249: R<1>;
	let mut v351: u64;
	let mut v352: u64;
	let mut v167: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v179: u32;
	let mut v180: bool;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v246: u32;
	let mut v283: u32;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v198: u32;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v297: bool;
	let mut v204: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v343: u32;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v208: R<1>;
	let mut v271: u32;
	let mut v303: u32;
	let mut v221: u32;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v317: bool;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v335: u32;
	v10 = k;
	v40 = 0u32;
	v42 = R([vdupq_n_u32(0); 1]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(16u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				v119 = cne_r(v106, splat(0u32 as u32));
				v120 = and_r(v115, v119);
				v121 = orr_r(v114, v120);
				v122 = bic_r(v115, v121);
				v123 = any(&v122);
				if v123 {
					'b16: {
						v127 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v122, v66, v127);
						v130 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v122, v66, v130);
						v133 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v135 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v131.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if ((v135 == 4u32)) {
							'b17: {
								v142 = (((v131.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v142 == 0u32)) {
									break 'b17;
								} else {
									v154 = (((v131.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v154 != 0u32)) {
										break 'b17;
									} else {
										if v123 {
											v160 = (((v131.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v162 = (((v131.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v123 {
												if ((0u32 < v137)) {
													(v165, v166) = (0u32, splat(v40 as u32));
													'l36: loop {
														'b66: {
															'b47: {
																v167 = 8u32.wrapping_mul(v165);
																v172 = v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(5u32))) as u64)));
																v173 = (((v172 as u64)) as *const u32).read_unaligned();
																v179 = (((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v180 = (v179 != 0u32);
																if ((v160 == 1u32)) {
																	if ((v173 == 1u32)) {
																		v198 = (((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v198 == v162)) {
																			'b72: {
																				if v180 {
																					v206 = bsl_r(v122, splat(2u32 as u32), v166);
																					v210 = v206;
																					break 'b72;
																				} else {
																					v208 = bsl_r(v122, splat(5u32 as u32), v166);
																					v210 = v208;
																					break 'b72;
																				}
																			}
																			(((v172 as u64)) as *mut u32).write_unaligned((words1(v210)[last(&v122)] as u32));
																			v204 = v210;
																			break 'b66;
																		} else {
																			break 'b47;
																		}
																	} else {
																		break 'b47;
																	}
																} else {
																	break 'b47;
																}
															}
															if ((v160 == 2u32)) {
																if ((v173 == 3u32)) {
																	if v180 {
																		(((v172 as u64)) as *mut u32).write_unaligned(6u32);
																		v204 = v166;
																		break 'b66;
																	} else {
																		v204 = v166;
																		break 'b66;
																	}
																} else {
																	v204 = v166;
																	break 'b66;
																}
															} else {
																v204 = v166;
																break 'b66;
															}
														}
														if v123 {
															v221 = v165.wrapping_add(1u32);
															if v123 {
																if ((v221 < v137)) {
																	(v165, v166) = (v221, v204);
																	continue 'l36;
																} else {
																	(v146, v147) = (v122, v121);
																	break 'b16;
																}
															} else {
																(v146, v147) = (v122, v121);
																break 'b16;
															}
														} else {
															(v146, v147) = (v122, v121);
															break 'b16;
														}
													}
												} else {
													(v146, v147) = (v122, v121);
													break 'b16;
												}
											} else {
												(v146, v147) = (v122, v121);
												break 'b16;
											}
										} else {
											(v146, v147) = (v122, v121);
											break 'b16;
										}
									}
								}
							}
							v150 = orr_r(v121, v122);
							(v146, v147) = (v42, v150);
							break 'b16;
						} else {
							(v146, v147) = (v122, v121);
							break 'b16;
						}
					}
					v148 = any(&v146);
					if v148 {
						'b29: {
							if v148 {
								(v231, v232, v233, v234) = (v146, 0u32, splat(v40 as u32), splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v235 = any(&v231);
										if v235 {
											if ((0u32 < v137)) {
												(v243, v244, v245) = (v231, 0u32, splat(0u32 as u32));
												'l42: loop {
													'b57: {
														v246 = if1b39e4887465aae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v243, v128, v131, v244, v133, v135);
														if ((v246 == v232)) {
															v264 = bsl_r(v243, add_r(v245, splat(1u32 as u32)), v245);
															v267 = v264;
															break 'b57;
														} else {
															v267 = v245;
															break 'b57;
														}
													}
													v268 = bic_r(v243, v147);
													v269 = any(&v268);
													if v269 {
														v271 = v244.wrapping_add(1u32);
														if v269 {
															if ((v271 < v137)) {
																(v243, v244, v245) = (v268, v271, v267);
																continue 'l42;
															} else {
																v249 = v267;
																break 'b39;
															}
														} else {
															v249 = v267;
															break 'b39;
														}
													} else {
														v249 = v267;
														break 'b39;
													}
												}
											} else {
												v249 = splat(0u32 as u32);
												break 'b39;
											}
										} else {
											v249 = splat(0u32 as u32);
											break 'b39;
										}
									}
									'b52: {
										v250 = bic_r(v231, v147);
										v252 = ceq_r(v249, splat(0u32 as u32));
										v253 = and_r(v250, v252);
										v254 = bic_r(v250, v253);
										v255 = bic_r(v254, v147);
										v256 = any(&v255);
										if v256 {
											v283 = (((v80.wrapping_add((((2u32.wrapping_add(v232) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v284 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v255, v66, v283);
											v285 = (words1(v249)[first(&v255) & 15] as u32);
											v286 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v255, v284, v285);
											v288 = ceq_r(v286, splat(4294967295u32 as u32));
											v289 = and_r(v255, v288);
											v290 = bic_r(v255, v288);
											v292 = bsl_r(v290, v286, bsl_r(v289, splat(268435455u32 as u32), v233));
											if v256 {
												if ((0u32 < v137)) {
													(v299, v300, v301, v302) = (v255, 0u32, v292, v234);
													'l69: loop {
														'b87: {
															v303 = if1b39e4887465aae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v299, v128, v131, v300, v133, v135);
															if ((v303 != v232)) {
																(v311, v312) = (v301, v302);
																break 'b87;
															} else {
																v317 = any(&v299);
																if v317 {
																	(((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v300).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v301)[last(&v299)] as u32));
																	v327 = cne_r(v301, splat(268435455u32 as u32));
																	v328 = and_r(v299, v327);
																	v330 = bsl_r(v328, add_r(v301, splat(1u32 as u32)), v301);
																	v332 = bsl_w(v328, add64(v302, splat64(1u64 as u64)), v302);
																	(v311, v312) = (v330, v332);
																	break 'b87;
																} else {
																	(v311, v312) = (v301, v302);
																	break 'b87;
																}
															}
														}
														v313 = bic_r(v299, v147);
														v314 = any(&v313);
														if v314 {
															v335 = v300.wrapping_add(1u32);
															if v314 {
																if ((v335 < v137)) {
																	(v299, v300, v301, v302) = (v313, v335, v311, v312);
																	continue 'l69;
																} else {
																	(v295, v296) = (v292, v312);
																	break 'b52;
																}
															} else {
																(v295, v296) = (v292, v312);
																break 'b52;
															}
														} else {
															(v295, v296) = (v292, v312);
															break 'b52;
														}
													}
												} else {
													(v295, v296) = (v292, v234);
													break 'b52;
												}
											} else {
												(v295, v296) = (v292, v234);
												break 'b52;
											}
										} else {
											(v295, v296) = (v233, v234);
											break 'b52;
										}
									}
									v297 = any(&v250);
									if v297 {
										v343 = v232.wrapping_add(1u32);
										if v297 {
											if ((v343 < 8u32)) {
												(v231, v232, v233, v234) = (v250, v343, v295, v296);
												continue 'l28;
											} else {
												v237 = v296;
												break 'b29;
											}
										} else {
											v237 = v296;
											break 'b29;
										}
									} else {
										v237 = v296;
										break 'b29;
									}
								}
							} else {
								v237 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v238 = bic_r(v146, v147);
						v239 = any(&v238);
						if v239 {
							v351 = v131.wrapping_add(344u64);
							v352 = (((v351 as u64)) as *const u64).read_unaligned();
							(((v351 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v352 as u64), v237))[last(&v238)] as u64));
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
	}
}

/// `ukl_atomic_add_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90a43fb4cceba996(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v6 = { let a = l64(add64(splat64(a0 as u64), a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 16]; let b = bits(&v0); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
	return v6;
}

/// `wave_semi_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90bac4a22937132c(cx: Cx) {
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
	i974331f79ce30c4c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90c3ebee7d9452f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `wv_lost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i911e358fe74a9725(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i33abf43379733c2c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9159400a1735f303(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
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
	let mut v99: R<2>;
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
					v99 = i2b3ff07e46406a37(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, v55.wrapping_add(40u32), v97, a3);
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
			v32 = i2b3ff07e46406a37(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91b197e8e67b7448(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v119: R<2>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<1, 2>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<1, 2>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = i92da5e9733a1c1e8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v110, splat(40u32 as u32)), v117, splat(a3 as u32));
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = i67239a8960436a40(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `wave_head_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91c401c5a37b0c5a(cx: Cx) {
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
	i178b02fb14136f75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ukl_tg_reduce64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91ce93b2708ce72f(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: u32;
	let mut v75: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v86: R<2>;
	let mut v94: u32;
	let mut v96: u64;
	let mut v98: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v120: u64;
	let mut v105: u32;
	let mut v110: u32;
	let mut v112: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v125: u64;
	let mut v132: u64;
	let mut v127: i64;
	let mut v129: bool;
	let mut v140: u32;
	v3 = k;
	v12 = 0u64;
	v15 = and_r(a2, splat(15));
	v16 = R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-4))));
	v17 = a3.checked_div(16u32).unwrap_or(0);
	(v19, v20, v21, v22) = (a1, 1u32, splat64(v12 as u64), splat64(v12 as u64));
	'l1: loop {
		'b4: {
			v23 = lo::<1, 2>(v19);
			v24 = (v20 & 15u32);
			v25 = { let v = words1(v23); let l = words1(splat(v24 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
			v28 = { let v = words1((lo::<1, 2>(shr64(v19, (32u64 as u32) % 64)))); let l = words1(splat(v24 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
			v30 = shl64(cat_w(v28, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v32 = orr_r(v30, cat_w(v25, R([vdupq_n_u32(0); 1])));
			v33 = (a0 == 0u32);
			if v33 {
				v37 = add64(v19, v32);
				(v44, v45, v46) = (v37, v21, v22);
				break 'b4;
			} else {
				v39 = v19;
				v41 = lt64s(v39, v32);
				if ((a0 == 1u32)) {
					v49 = v41;
					v50 = and_r(v3, v49);
					v51 = bic_r(v3, v49);
					v53 = bsl_w(v51, v32, bsl_w(v50, v19, v21));
					(v44, v45, v46) = (v53, v53, v22);
					break 'b4;
				} else {
					v55 = v41;
					v56 = and_r(v3, v55);
					v57 = bic_r(v3, v55);
					v59 = bsl_w(v57, v19, bsl_w(v56, v32, v22));
					(v44, v45, v46) = (v59, v21, v59);
					break 'b4;
				}
			}
		}
		'b11: {
			v47 = any(&v3);
			if v47 {
				v61 = v20.wrapping_shl(1u32 as u32);
				if v47 {
					if ((v61 < 16u32)) {
						(v19, v20, v21, v22) = (v44, v61, v45, v46);
						continue 'l1;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		'b16: {
			if ((v17 <= 1u32)) {
				v75 = v44;
				break 'b16;
			} else {
				'b19: {
					v71 = ceq_r(v15, splat(0u32 as u32));
					v72 = and_r(v3, v71);
					v73 = any(&v72);
					if v73 {
						v77 = mul_r(splat(2u32 as u32), v16);
						v80 = add64(splat64(a4 as u64), mul64(cat_w(v77, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let i = words1(v77); stj_u32(v72, (lo::<1, 2>(v44)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v83 = add_r(v77, splat(1u32 as u32));
						v86 = add64(splat64(a4 as u64), mul64(cat_w(v83, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let i = words1(v83); stj_u32(v72, (lo::<1, 2>(shr64(v44, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v94 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v96 = ((v94 as u64)).wrapping_shl(32u64 as u32);
					v98 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v100 = (v96 | ((v98 as u64)));
					if ((1u32 < v17)) {
						(v103, v104) = (v100, 1u32);
						'l22: loop {
							'b26: {
								v105 = 2u32.wrapping_mul(v104);
								v110 = (((a4.wrapping_add((((v105.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v112 = ((v110 as u64)).wrapping_shl(32u64 as u32);
								v116 = (((a4.wrapping_add((((v105 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v118 = (v112 | ((v116 as u64)));
								if v33 {
									v125 = v103.wrapping_add(v118);
									v132 = v125;
									break 'b26;
								} else {
									v127 = (v103 as i64);
									v129 = (v127 < ((v118 as i64)));
									if ((a0 == 1u32)) {
										if v129 {
											v132 = v103;
											break 'b26;
										} else {
											v132 = v118;
											break 'b26;
										}
									} else {
										if v129 {
											v132 = v118;
											break 'b26;
										} else {
											v132 = v103;
											break 'b26;
										}
									}
								}
							}
							if v47 {
								v140 = v104.wrapping_add(1u32);
								if v47 {
									if ((v140 < v17)) {
										(v103, v104) = (v132, v140);
										continue 'l22;
									} else {
										v120 = v132;
										break 'b23;
									}
								} else {
									v120 = v132;
									break 'b23;
								}
							} else {
								v120 = v132;
								break 'b23;
							}
						}
					} else {
						v120 = v100;
						break 'b23;
					}
				}
				v75 = splat64(v120 as u64);
				break 'b16;
			}
		}
		return v75;
	}
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d9f29e655dc068(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `wave_seed_seed_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91f4295a6f2bea07(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	v3 = k;
	v10 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v11 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v10);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v13);
	v16 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v16);
	v19 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v19);
	v22 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v23 = id13e494baf48569e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, v11, v14, v17, v20, v22);
	return v23;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9253a6faae75c185(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v14 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<1, 2>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ice516f46c7be7b7b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<1, 2>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92a82de035c5b23e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v154: u64;
	let mut v156: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v168: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = v78.wrapping_add(360u64);
			v80 = (((v79 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				v106 = cne_r(v93, splat(0u32 as u32));
				v107 = and_r(v102, v106);
				v108 = orr_r(v101, v107);
				v109 = bic_r(v102, v108);
				v110 = any(&v109);
				if v110 {
					'b14: {
						v113 = (cx.fp as u64).wrapping_add(19968);
						v114 = (cx.fp as u64).wrapping_add(26624);
						if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v109, v53, v67, v70, false);
						v116 = (cx.fp as u64).wrapping_add(57856);
						core::ptr::copy((v116 as u64) as *const u8, (v114 as u64) as *mut u8, 208);
						core::ptr::copy((v114 as u64) as *const u8, (v113 as u64) as *mut u8, 208);
						v120 = (((v114.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
						v121 = (cx.fp as u64).wrapping_add(33280);
						v122 = v67.wrapping_add(4u64);
						v123 = (((v122 as u64)) as *const u32).read_unaligned();
						v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v109, v53, v123);
						v125 = (cx.fp as u64).wrapping_add(35328);
						idef47040e179673a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v109, v124, v120);
						v127 = (cx.fp as u64).wrapping_add(41472);
						core::ptr::copy((v127 as u64) as *const u8, (v125 as u64) as *mut u8, 64);
						core::ptr::copy((v125 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
						v131 = (((v125.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v132 = (((v122 as u64)) as *const u32).read_unaligned();
						v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v109, v53, v132);
						v134 = (cx.fp as u64).wrapping_add(38400);
						core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
						v136 = (((v134 as u64)) as *const u64).read_unaligned();
						v138 = (((v136.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v138 != 0u32)))) {
							if42c6913976c106a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v109, v113, v133);
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						ifc32400dbedac18d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v109, v113, v121, v133, 0u64);
						core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
						v148 = (((v134 as u64)) as *const u64).read_unaligned();
						v150 = (((v148.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v150 != 0u32)))) {
							v154 = v78.wrapping_add(372u64);
							v156 = (((v133.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v154 as u64)) as *mut u32).write_unaligned(((v156 as u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
					v162 = (((v134 as u64)) as *const u64).read_unaligned();
					v164 = (((v162.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v164 != 0u32)) {
						v168 = (((v131.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v79 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v168)));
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
	}
}

