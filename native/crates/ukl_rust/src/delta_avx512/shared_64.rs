//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac04f6a5cce5652(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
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
									ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, a0, v19);
									v44 = fla(cx.fp as u64 + 20992, 80);
									cpyb((cx.fp as u64 + 8960), (cx.fp as u64 + 20992), &v30, 80);
									break 'b12;
								} else {
									i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, v36, v19);
									v48 = fla(cx.fp as u64 + 20992, 80);
									cpyb((cx.fp as u64 + 8960), (cx.fp as u64 + 20992), &v30, 80);
									break 'b12;
								}
							}
							cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 8960), &v30, 80);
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
			v14 = id97f86defd9661b1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaeea8bc4890579d(cx: Cx) {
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
	i7a3ae5cff52fd0df(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb60da278e9146d5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = (l64(a1)[first(&v2)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v24 = lda_u32(add64(v22, splat64(4u64 as u64)), v2);
			v26 = ceq_r(v24, splat(4294967295u32 as u32));
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				v34 = lda_u64(a1, v27);
				v36 = lda_u32(add64(a1, splat64(36u64 as u64)), v27);
				v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v27);
				v42 = i78ee4aea7a5ff192(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, v41, v24);
				v43 = bsl_w(v27, v42, splat64((0i64 as i64) as u64));
				v32 = v43;
				break 'b5;
			} else {
				v32 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v30 = if3cc514e63c8dbd2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, v14, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbcc00f714103d8b(cx: Cx) {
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
	if38343becc7720b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_docs_items_n`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbcce1f774537cab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v4: u64;
	let mut v6: u64;
	let mut v8: u64;
	v1 = k;
	v4 = (((a2 as u64)) as *const u64).read_unaligned();
	v6 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, a0, ((v4 as u32)));
	v8 = (((v6.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	return ((v8 as u32));
}

/// `wv_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbf7126d80a3ddbd(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	'b5: {
		v2 = k;
		v19 = cle_r(a1, splat(1u32 as u32));
		v20 = and_r(v2, v19);
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v25 = ceq_r(a1, splat(2u32 as u32));
				v26 = and_r(v21, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v32 = i4d41b77645fc83a3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v26, a0, a2);
						v36 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v32, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
						v37 = v36;
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v47 = id942b681a7623649(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v38, a0, a2);
							v49 = bsl_r(v38, cne_r(v47, splat(4294967295u32 as u32)), v36);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v36;
							break 'b9;
						}
					}
					v53 = bsl_r(v26, v52, splat(if true { u32::MAX } else { 0 }));
					v54 = orr_r(v20, v26);
					(v42, v43) = (v54, v53);
					break 'b8;
				} else {
					(v42, v43) = (v20, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v44 = bic_r(v21, v42);
			v45 = any(&v44);
			if v45 {
				'b16: {
					v57 = ceq_r(a1, splat(3u32 as u32));
					v58 = and_r(v44, v57);
					v59 = any(&v58);
					if v59 {
						'b17: {
							v62 = i07f416408c91605b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v58, a0, a2);
							v63 = v62;
							v64 = and_r(v58, v63);
							v65 = any(&v64);
							if v65 {
								v73 = id942b681a7623649(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v64, a0, a2);
								v75 = bsl_r(v64, cne_r(v73, splat(4294967295u32 as u32)), v62);
								v78 = v75;
								break 'b17;
							} else {
								v78 = v62;
								break 'b17;
							}
						}
						v79 = bsl_r(v58, v78, v43);
						v80 = orr_r(v42, v58);
						(v68, v69) = (v80, v79);
						break 'b16;
					} else {
						(v68, v69) = (v42, v43);
						break 'b16;
					}
				}
				v70 = bic_r(v44, v68);
				v71 = any(&v70);
				if v71 {
					'b22: {
						v83 = ceq_r(a1, splat(4u32 as u32));
						v84 = and_r(v70, v83);
						v85 = any(&v84);
						if v85 {
							v89 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v91 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
							v94 = ld_u32((0u64.wrapping_add((v89 as u64))) as *const u8, ix_on(v84, v91), 1);
							v96 = bsl_r(v84, cne_r(v94, splat(0u32 as u32)), v69);
							v97 = orr_r(v68, v84);
							(v100, v101) = (v97, v96);
							break 'b22;
						} else {
							(v100, v101) = (v68, v69);
							break 'b22;
						}
					}
					v102 = bic_r(v70, v100);
					v103 = any(&v102);
					if v103 {
						'b29: {
							v106 = ceq_r(a1, splat(5u32 as u32));
							v107 = and_r(v102, v106);
							v108 = any(&v107);
							if v108 {
								'b30: {
									v111 = fla(cx.fp as u64 + 768, 8);
									{ let i = words1(iota(0)); stj_u64(v107, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v113 = i9afc29bb467facb9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v107, splat64(a0 as u64), a2, v111);
									v114 = v113;
									v115 = bic_r(v107, v114);
									v116 = any(&v115);
									if v116 {
										v125 = fla(cx.fp as u64 + 1024, 24);
										v126 = ic56bf64ea2604b70(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, splat64(a0 as u64), a2, v125);
										v127 = bsl_r(v115, v126, v113);
										v130 = v127;
										break 'b30;
									} else {
										v130 = v113;
										break 'b30;
									}
								}
								v131 = bsl_r(v107, v130, v101);
								v132 = orr_r(v100, v107);
								(v119, v120) = (v132, v131);
								break 'b29;
							} else {
								(v119, v120) = (v100, v101);
								break 'b29;
							}
						}
						v121 = bic_r(v102, v119);
						v123 = bsl_r(v121, ceq_r(a2, splat(0u32 as u32)), v120);
						v30 = v123;
						break 'b5;
					} else {
						v30 = v101;
						break 'b5;
					}
				} else {
					v30 = v69;
					break 'b5;
				}
			} else {
				v30 = v43;
				break 'b5;
			}
		} else {
			v30 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc55c59e1bc86092(cx: Cx) {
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
	i6cc2f91d1cb5a9e1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc78136aa2df8e4b(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v54: i64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: u64;
	let mut v133: u32;
	let mut v134: bool;
	let mut v148: R<1>;
	let mut v145: u32;
	let mut v146: bool;
	let mut v139: u32;
	let mut v140: bool;
	let mut v149: bool;
	let mut v157: R<1>;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v165: u32;
	let mut v159: i32;
	let mut v161: R<1>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<2>;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: i64;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v354: R<2>;
	let mut v355: u32;
	let mut v356: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v357: R<1>;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v324: bool;
	let mut v378: bool;
	let mut v327: R<1>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v385: R<2>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v448: R<2>;
	let mut v449: u32;
	let mut v450: R<2>;
	let mut v389: R<1>;
	let mut v392: R<2>;
	let mut v395: R<1>;
	let mut v398: R<2>;
	let mut v351: R<1>;
	let mut v451: R<1>;
	let mut v452: u32;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<2>;
	let mut v468: u32;
	let mut v406: u32;
	let mut v408: u64;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: u32;
	let mut v435: u64;
	let mut v478: R<2>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v417: u32;
	let mut v422: u32;
	let mut v424: u64;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: i64;
	let mut v479: R<2>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v485: R<1>;
	let mut v488: R<2>;
	let mut v491: R<1>;
	let mut v494: R<2>;
	let mut v440: u64;
	let mut v544: R<2>;
	let mut v545: u64;
	let mut v546: R<2>;
	let mut v547: R<1>;
	let mut v548: u32;
	let mut v549: u32;
	let mut v554: R<2>;
	let mut v555: u64;
	let mut v556: R<1>;
	let mut v557: u32;
	let mut v502: u32;
	let mut v504: u64;
	let mut v506: u32;
	let mut v508: u64;
	let mut v441: u32;
	let mut v511: u64;
	let mut v512: u32;
	let mut v531: u64;
	let mut v513: u32;
	let mut v518: u32;
	let mut v520: u64;
	let mut v524: u32;
	let mut v526: u64;
	let mut v527: i64;
	let mut v536: u64;
	let mut v537: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v43 = 0u32;
		v54 = 0i64;
		v57 = 0u64;
		v60 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v84 >= v89)) {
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
	v94 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v95 = iota(cx.lid0);
	v96 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v97 = (cx.fp as u64 + 16896);
	v98 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v100 = (cx.fp as u64 + 79872);
	{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v98 as u64) as *mut u8, 176); }
	{ let f = [(v98 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v97 as u64) as *mut u8, 176); }
	v103 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v14, v12, v94);
	if ((v103 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v107 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v14, v12, v103);
			v111 = v10.wrapping_add((((v103.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v114 = v11.wrapping_add(((v103.wrapping_mul(v62) as u64)));
			v120 = ((v103.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v121 = v13.wrapping_add(v120);
			v122 = v14.wrapping_add(v120);
			v123 = v94.wrapping_sub(v107);
			v125 = ceq_r(v95, splat(0u32 as u32));
			v126 = any(&v125);
			if v126 {
				'b17: {
					v128 = v41.wrapping_add(0u64);
					v133 = (((v121.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v134 = (v123 >= v133);
					if v134 {
						v148 = splat(if v134 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v145 = (((v122.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v146 = (v145 != 0u32);
							if v146 {
								v157 = splat(if v146 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v153 = (((v122.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v125, splat(if ((v153 != 0u32)) { u32::MAX } else { 0 }), splat(if v146 { u32::MAX } else { 0 }));
								v157 = v155;
								break 'b24;
							}
						}
						v159 = (words1(and_r(v157, splat(1)))[first(&v125)] as i32);
						v161 = bsl_r(v125, splat(if ((v159 != 0)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v148 = v161;
						break 'b17;
					}
				}
				'b27: {
					v149 = (words1(v148)[first(&v125)] != 0);
					if v149 {
						v165 = 1u32;
						break 'b27;
					} else {
						v165 = 0u32;
						break 'b27;
					}
				}
				(((v128 as u64)) as *mut u32).write_unaligned(v165);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v139 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v140 = (v139 != 0u32);
		if v140 {
			return;
		} else {
			'b28: {
				v169 = fla(cx.fp as u64 + 29184, 208);
				v170 = fla(cx.fp as u64 + 35840, 208);
				if4e3f51396e6b45e(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, v111, v114, true);
				v172 = fla(cx.fp as u64 + 82432, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 82432), &v8, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v8, 208);
				v175 = fla(cx.fp as u64 + 42496, 64);
				v176 = v111.wrapping_add(4u64);
				v177 = (((v176 as u64)) as *const u32).read_unaligned();
				v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, v177);
				v179 = fla(cx.fp as u64 + 29388, 208);
				v180 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v181 = fla(cx.fp as u64 + 44544, 64);
				v183 = splat(if ((v178 == v178)) { u32::MAX } else { 0 });
				v184 = bic_r(v8, v183);
				v185 = any(&v184);
				if v185 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, splat64(v178 as u64), v180);
					v188 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v8, 64);
					break 'b28;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v178, v180);
					v192 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v8, 64);
					break 'b28;
				}
			}
			cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v8, 64);
			v196 = (((v176 as u64)) as *const u32).read_unaligned();
			v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, v196);
			v198 = fla(cx.fp as u64 + 46848, 104);
			v200 = (((v111.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v97, v200);
			v202 = fla(cx.fp as u64 + 62976, 64);
			cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 42496), &v8, 64);
			v204 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
			v206 = lda_u32(add64(v204, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
			v207 = fla(cx.fp as u64 + 50176, 104);
			ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, splat64(v201 as u64), v169, v206);
			v209 = fla(cx.fp as u64 + 88576, 104);
			cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 88576), &v8, 104);
			cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v8, 104);
			v212 = fla(cx.fp as u64 + 53504, 280);
			i490efa4ac5ef557b(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v8, v169, splat64(v197 as u64));
			v214 = fla(cx.fp as u64 + 87040, 280);
			cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 87040), &v8, 280);
			v216 = fla(cx.fp as u64 + 63232, 104);
			cpyb((cx.fp as u64 + 63232), (cx.fp as u64 + 46848), &v8, 104);
			v218 = fla(cx.fp as u64 + 66560, 280);
			cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 53504), &v8, 280);
			(v221, v222, v223) = (v8, splat(v123 as u32), splat(0u32 as u32));
			'l29: loop {
				'b34: {
					v224 = any(&v221);
					if v224 {
						v239 = add64(v218, splat64(12u64 as u64));
						v241 = mul64(cat_w(v223, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v242 = add64(v239, v241);
						v243 = lda_u32(v242, v221);
						v245 = add64(add64(v218, splat64(24u64 as u64)), v241);
						v246 = lda_u32(v245, v221);
						v249 = cge_r(v222, mul_r(v243, v246));
						v250 = and_r(v221, v249);
						v251 = any(&v250);
						if v251 {
							v254 = lda_u32(v242, v250);
							v255 = lda_u32(v245, v250);
							v258 = bsl_r(v250, sub_r(v222, mul_r(v254, v255)), v222);
							v260 = bsl_r(v250, add_r(v223, splat(1u32 as u32)), v223);
							(v221, v222, v223) = (v250, v258, v260);
							continue 'l29;
						} else {
							break 'b34;
						}
					} else {
						break 'b34;
					}
				}
				'b37: {
					v226 = add64(v218, splat64(24u64 as u64));
					v228 = mul64(cat_w(v223, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v229 = add64(v226, v228);
					v230 = lda_u32(v229, R([vdupq_n_u32(u32::MAX); 1]));
					v231 = { let w0 = words1(v222); let w1 = words1(v230); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v232 = lda_u32(v229, R([vdupq_n_u32(u32::MAX); 1]));
					v233 = { let w0 = words1(v222); let w1 = words1(v232); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v235 = ceq_r(v223, splat(0u32 as u32));
					v236 = bic_r(v8, v235);
					v237 = any(&v235);
					if v237 {
						v264 = i2b9bde1ca668e064(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v235, add64(v218, splat64(40u64 as u64)));
						v267 = v264;
						break 'b37;
					} else {
						v267 = splat(v43 as u32);
						break 'b37;
					}
				}
				'b40: {
					v268 = any(&v236);
					if v268 {
						v271 = lda_u32(add64(v218, v228), v236);
						v273 = add_r(add_r(v271, splat(40u32 as u32)), splat(0u32 as u32));
						v276 = ld_u32((0u64.wrapping_add((v197 as u64))) as *const u8, ix_on(v236, v273), 1);
						v277 = bsl_r(v236, v276, v267);
						v280 = v277;
						break 'b40;
					} else {
						v280 = v267;
						break 'b40;
					}
				}
				v282 = mul_r(add_r(v233, splat(1u32 as u32)), splat(1024u32 as u32));
				v284 = clt_r(v282, v280);
				v285 = bic_r(v8, v284);
				v286 = bsl_r(v285, v280, v282);
				v287 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v289 = add_r(mul_r(v233, splat(1024u32 as u32)), v95);
				(v291, v292, v293, v294, v295, v296, v297) = (v8, v289, splat64(v54 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v54 as u64), splat64(v287 as u64), splat64(v54 as u64));
				'l41: loop {
					'b46: {
						v298 = any(&v291);
						if v298 {
							v308 = clt_r(v292, v286);
							v309 = and_r(v291, v308);
							v310 = any(&v309);
							if v310 {
								'b50: {
									v313 = and_r(v309, v235);
									v314 = bic_r(v309, v235);
									v315 = any(&v313);
									if v315 {
										v319 = i48e5d89b3a37064c(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v313, add64(v218, splat64(40u64 as u64)), v292, v231);
										v320 = bsl_w(v313, v319, v293);
										v323 = v320;
										break 'b50;
									} else {
										v323 = v293;
										break 'b50;
									}
								}
								'b57: {
									v324 = any(&v314);
									if v324 {
										v327 = lda_u32(add64(v218, v228), v314);
										v329 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v314, splat64(v197 as u64), add_r(v327, splat(40u32 as u32)), v292, v231);
										v331 = bsl_w(v314, v329, v323);
										v334 = v331;
										break 'b57;
									} else {
										v334 = v323;
										break 'b57;
									}
								}
								v336 = lt64s(v334, v294);
								v337 = and_r(v309, v336);
								v338 = bic_r(v309, v336);
								v340 = bsl_w(v338, v294, bsl_w(v337, v334, v295));
								v341 = bsl_w(v309, v340, v294);
								v343 = lt64s(v296, v334);
								v344 = and_r(v309, v343);
								v345 = bic_r(v309, v343);
								v347 = bsl_w(v345, v296, bsl_w(v344, v334, v297));
								v348 = bsl_w(v309, v347, v296);
								if v310 {
									v351 = bsl_r(v309, add_r(v292, splat(v96 as u32)), v292);
									(v291, v292, v293, v294, v295, v296, v297) = (v309, v351, v334, v341, v340, v348, v347);
									continue 'l41;
								} else {
									(v300, v301) = (v341, v348);
									break 'b46;
								}
							} else {
								(v300, v301) = (v294, v296);
								break 'b46;
							}
						} else {
							(v300, v301) = (v294, v296);
							break 'b46;
						}
					}
					v302 = v300;
					v303 = and_r(v95, splat(15));
					v304 = R(core::array::from_fn(|r| vshlq_u32(v95.0[r], vdupq_n_s32(-4))));
					v305 = v96.checked_div(16u32).unwrap_or(0);
					(v354, v355, v356) = (v302, 1u32, splat64(v57 as u64));
					'l49: loop {
						v357 = lo::<1, 2>(v354);
						v358 = (v355 & 15u32);
						v359 = { let v = words1(v357); let l = words1(splat(v358 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v362 = { let v = words1((lo::<1, 2>(shr64(v354, (32u64 as u32) % 64)))); let l = words1(splat(v358 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v364 = shl64(cat_w(v362, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v366 = orr_r(v364, cat_w(v359, R([vdupq_n_u32(0); 1])));
						v367 = v354;
						v370 = lt64s(v367, v366);
						v371 = bic_r(v8, v370);
						v373 = bsl_w(v371, v366, bsl_w(v370, v354, v356));
						v374 = v355.wrapping_shl(1u32 as u32);
						if ((v374 < 16u32)) {
							(v354, v355, v356) = (v373, v374, v373);
							continue 'l49;
						} else {
							'b58: {
								v378 = (v305 <= 1u32);
								if v378 {
									v385 = v373;
									break 'b58;
								} else {
									'b64: {
										v382 = ceq_r(v303, splat(0u32 as u32));
										v383 = any(&v382);
										if v383 {
											v389 = mul_r(splat(2u32 as u32), v304);
											v392 = add64(splat64(v42 as u64), mul64(cat_w(v389, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v389); stj_u32(v382, (lo::<1, 2>(v373)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v395 = add_r(v389, splat(1u32 as u32));
											v398 = add64(splat64(v42 as u64), mul64(cat_w(v395, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v395); stj_u32(v382, (lo::<1, 2>(shr64(v373, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									}
									'b72: {
										v406 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v408 = ((v406 as u64)).wrapping_shl(32u64 as u32);
										v410 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v412 = (v408 | ((v410 as u64)));
										if ((1u32 < v305)) {
											(v415, v416) = (v412, 1u32);
											'l71: loop {
												'b81: {
													v417 = 2u32.wrapping_mul(v416);
													v422 = (((v42.wrapping_add((((v417.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v424 = ((v422 as u64)).wrapping_shl(32u64 as u32);
													v428 = (((v42.wrapping_add((((v417 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v430 = (v424 | ((v428 as u64)));
													v431 = (v415 as i64);
													if ((v431 < ((v430 as i64)))) {
														v440 = v415;
														break 'b81;
													} else {
														v440 = v430;
														break 'b81;
													}
												}
												v441 = v416.wrapping_add(1u32);
												if ((v441 < v305)) {
													(v415, v416) = (v440, v441);
													continue 'l71;
												} else {
													v435 = v440;
													break 'b72;
												}
											}
										} else {
											v435 = v412;
											break 'b72;
										}
									}
									v385 = splat64(v435 as u64);
									break 'b58;
								}
							}
							v386 = v385;
							v387 = v301;
							(v448, v449, v450) = (v387, 1u32, splat64(v57 as u64));
							'l63: loop {
								v451 = lo::<1, 2>(v448);
								v452 = (v449 & 15u32);
								v453 = { let v = words1(v451); let l = words1(splat(v452 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v456 = { let v = words1((lo::<1, 2>(shr64(v448, (32u64 as u32) % 64)))); let l = words1(splat(v452 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v458 = shl64(cat_w(v456, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v460 = orr_r(v458, cat_w(v453, R([vdupq_n_u32(0); 1])));
								v461 = v448;
								v464 = lt64s(v461, v460);
								v465 = bic_r(v8, v464);
								v467 = bsl_w(v465, v448, bsl_w(v464, v460, v450));
								v468 = v449.wrapping_shl(1u32 as u32);
								if ((v468 < 16u32)) {
									(v448, v449, v450) = (v467, v468, v467);
									continue 'l63;
								} else {
									'b73: {
										if v378 {
											v478 = v467;
											break 'b73;
										} else {
											'b80: {
												v475 = ceq_r(v303, splat(0u32 as u32));
												v476 = any(&v475);
												if v476 {
													v485 = mul_r(splat(2u32 as u32), v304);
													v488 = add64(splat64(v42 as u64), mul64(cat_w(v485, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v485); stj_u32(v475, (lo::<1, 2>(v467)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v491 = add_r(v485, splat(1u32 as u32));
													v494 = add64(splat64(v42 as u64), mul64(cat_w(v491, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v491); stj_u32(v475, (lo::<1, 2>(shr64(v467, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b80;
												} else {
													break 'b80;
												}
											}
											'b87: {
												v502 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v504 = ((v502 as u64)).wrapping_shl(32u64 as u32);
												v506 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v508 = (v504 | ((v506 as u64)));
												if ((1u32 < v305)) {
													(v511, v512) = (v508, 1u32);
													'l86: loop {
														'b90: {
															v513 = 2u32.wrapping_mul(v512);
															v518 = (((v42.wrapping_add((((v513.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v520 = ((v518 as u64)).wrapping_shl(32u64 as u32);
															v524 = (((v42.wrapping_add((((v513 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v526 = (v520 | ((v524 as u64)));
															v527 = (v511 as i64);
															if ((v527 < ((v526 as i64)))) {
																v536 = v526;
																break 'b90;
															} else {
																v536 = v511;
																break 'b90;
															}
														}
														v537 = v512.wrapping_add(1u32);
														if ((v537 < v305)) {
															(v511, v512) = (v536, v537);
															continue 'l86;
														} else {
															v531 = v536;
															break 'b87;
														}
													}
												} else {
													v531 = v508;
													break 'b87;
												}
											}
											v478 = splat64(v531 as u64);
											break 'b73;
										}
									}
									v479 = v478;
									v481 = cne_r(v95, splat(0u32 as u32));
									v482 = bic_r(v8, v481);
									v483 = any(&v482);
									if v483 {
										v544 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v545 = (((cx.fp as u64 + 63232).wrapping_add(first(&v482) as u64 * 104)) as *const u64).read_unaligned();
										v546 = fla(cx.fp as u64 + 63248, 104);
										v547 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v548 = (((cx.fp as u64 + 63248).wrapping_add(first(&v482) as u64 * 104)) as *const u32).read_unaligned();
										v549 = 16u32.wrapping_mul(v123);
										(((v545.wrapping_add(((v548.wrapping_add(v549) as u64))) as u64)) as *mut i64).write_unaligned((l64(v386)[last(&v482)] as i64));
										v554 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v555 = (((cx.fp as u64 + 63232).wrapping_add(first(&v482) as u64 * 104)) as *const u64).read_unaligned();
										v556 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v557 = (((cx.fp as u64 + 63248).wrapping_add(first(&v482) as u64 * 104)) as *const u32).read_unaligned();
										(((v555.wrapping_add(((v557.wrapping_add(v549).wrapping_add(8u32) as u64))) as u64)) as *mut i64).write_unaligned((l64(v479)[last(&v482)] as i64));
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc892b0212af71a7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v177: u32;
	let mut v187: R<1>;
	let mut v191: R<1>;
	v10 = k;
	v40 = 0u32;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 50688);
	{ let f = [(v60 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla(cx.fp as u64 + 26624, 4);
				{ let i = words1(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla(cx.fp as u64 + 19968, 200);
				v119 = fla(cx.fp as u64 + 26368, 4);
				v120 = icf1347f5f50c74d0(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v121 = fla(cx.fp as u64 + 27136, 136);
				zrob((cx.fp as u64 + 27136), &v104, 136);
				zro(at((cx.fp as u64 + 27136), iota(0), 136), &v104, 32);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64 + 27136)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v125 = fla(cx.fp as u64 + 27168, 136);
				zro(at((cx.fp as u64 + 27168), iota(0), 136), &v104, 32);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64 + 27168)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v128 = fla(cx.fp as u64 + 27200, 136);
				zro(at((cx.fp as u64 + 27200), iota(0), 136), &v104, 64);
				{ let i = words1(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64 + 27200)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v131 = fla(cx.fp as u64 + 27264, 136);
				{ let i = words1(iota(0)); stj_u8(v104, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 27264)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v133 = fla(cx.fp as u64 + 27268, 136);
				{ let i = words1(iota(0)); stj_u32(v104, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 27268)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v135 = i9f8a91c8e548a6a5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, v118, v121, v120, v116);
				v137 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, v57, v137);
				v139 = fla(cx.fp as u64 + 33792, 176);
				cpy(at((cx.fp as u64 + 33792), iota(0), 176), [(v57 as u64); 16], &v104, 176);
				v141 = (((v74 as u64)) as *const u64).read_unaligned();
				v143 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v104, v139, splat(((v141 as u32)) as u32));
				v145 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v104, v57, v145);
				v148 = lda_u64(add64(v143, splat64(328u64 as u64)), v104);
				v149 = lo::<1, 2>(v148);
				if v105 {
					(v152, v153) = (splat(v40 as u32), 0u32);
					'l13: loop {
						v157 = bsl_r(v104, add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v149, splat(1u32 as u32)))), v152);
						v161 = add_r(v157, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v85), splat(v153 as u32))));
						v163 = add64(splat64(v138 as u64), cat_w(v161, R([vdupq_n_u32(0); 1])));
						v165 = ((v153 as u64)).wrapping_mul(4u64);
						v167 = ld_u32(((cx.fp as u64 + 27136).wrapping_add((v165 as u64))) as *const u8, iota(0), 136);
						{ let i = words1(v161); stj_u32(v104, v167, |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v105 {
							v177 = v153.wrapping_add(1u32);
							if v105 {
								if ((v177 < 8u32)) {
									(v152, v153) = (v157, v177);
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			v171 = cne_r(v135, splat(4294967295u32 as u32));
			v172 = and_r(v104, v171);
			v173 = any(&v172);
			if v173 {
				v187 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v149, splat(1u32 as u32))));
				v191 = add_r(v187, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v85), splat(0u32 as u32))));
				{ let i = words1(v191); stj_u32(v172, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idca3d54b71651fd9(cx: Cx) {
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
	i2bfe1c4d98100944(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcacea8babfa7c55(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	v0 = k;
	v8 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v9 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v10 = add64(a0, splat64(336u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = bsl_r(v0, { let w0 = words1(v9); let w1 = words1(v11); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v13 = lda_u32(v10, v0);
	v14 = bsl_r(v0, { let w0 = words1(v9); let w1 = words1(v13); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v15 = add64(a0, splat64(240u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = i9933775d5da19263(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla(cx.fp as u64 + 12288, 32);
			v26 = (l64(v15)[first(&v22)] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				ibe62f49278e57da5(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v22, v15, v14, v8, v12);
				v34 = fla(cx.fp as u64 + 18944, 32);
				cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 18944), &v22, 32);
				break 'b5;
			} else {
				i973e351afc8d5f1f(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v22, v26, v14, v8, v12);
				v38 = fla(cx.fp as u64 + 18944, 32);
				cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 18944), &v22, 32);
				break 'b5;
			}
		}
		v41 = fla(cx.fp as u64 + 13824, 104);
		cpy(at((cx.fp as u64 + 13824), iota(0), 104), l64(v15), &v22, 104);
		v43 = fla(cx.fp as u64 + 13864, 104);
		v44 = ld_u32(((cx.fp as u64 + 13864)) as *const u8, iota(0), 104);
		v45 = fla(cx.fp as u64 + 13920, 104);
		v46 = ld_u32(((cx.fp as u64 + 13920)) as *const u8, iota(0), 104);
		i8ce4a9d966fa2310(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v22, a0, v25, add_r(v44, mul_r(add_r(mul_r(add_r(mul_r(v14, v46), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcb12620026ea1d1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcf40b6cf3cf8ee9(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v42: u64;
	let mut v44: u64;
	v3 = k;
	v13 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (cx.fp as u64 + 6912);
	(((v16 as u64)) as *mut u64).write_unaligned(a1);
	v18 = (cx.fp as u64 + 6920);
	(((v18 as u64)) as *mut u64).write_unaligned(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))));
	v24 = (cx.fp as u64 + 6928);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
	v29 = (cx.fp as u64 + 6932);
	v30 = (cx.fp as u64 + 14592);
	id5b9d69bea2466c0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v13);
	v32 = (cx.fp as u64 + 27648);
	{ let f = [(v32 as u64); 16]; core::ptr::copy(f[first(&v3)] as *const u8, (v30 as u64) as *mut u8, 64); }
	v35 = (((v30.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	(((v29 as u64)) as *mut u32).write_unaligned(v35);
	v37 = (cx.fp as u64 + 6936);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(((v37 as u64)) as *mut u8).write_unaligned((((v39 != 0u32)) as u8));
	v42 = v16.wrapping_add(32u64);
	{ let f = [(a0 as u64); 16]; core::ptr::copy(f[first(&v3)] as *const u8, (v42 as u64) as *mut u8, 208); }
	v44 = (cx.fp as u64 + 16896);
	{ let f = [(v16 as u64); 16]; core::ptr::copy(f[first(&v3)] as *const u8, (v44 as u64) as *mut u8, 240); }
	return ;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0228e56226f6a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda98ac68ce6d201(cx: Cx, k: R<1>, a0: R<1>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v19: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, splat(0u32 as u32), v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(v15, a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v25, v15), 8);
					v33 = v32;
					v37 = bsl_r(v25, mul_r(eor_r(v16, (lo::<1, 2>(v33))), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, (lo::<1, 2>(shr64(v33, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v16);
					if v26 {
						v46 = bsl_r(v25, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16) = (v25, v46, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide32142bb6bfe12b(cx: Cx, k: R<1>, a0: u64, a1: u64) {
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

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide8a324545f29784(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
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
			v29 = i08a62e1f2fd945ef(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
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

/// `atom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide8ecc87bdf20ac3(cx: Cx, k: R<1>, a0: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v94: R<2>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	v2 = k;
	v7 = 0u32;
	v14 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v15 = fla(cx.fp as u64 + 1280, 4);
	{ let i = words1(iota(0)); stj_u32(v2, splat(v14 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla(cx.fp as u64 + 1536, 4);
				v32 = i87a7dadd9fd9ab85(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, splat64(a0 as u64), v15, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(v45, v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 1536)) as *const u32).add(16 * r))));
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v45).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v83 = bsl_r(v53, add_r(v45, splat(1u32 as u32)), v45);
									v85 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v83, v85, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v88 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v89 = bsl_w(v28, v88, v22);
				v92 = v89;
				break 'b12;
			} else {
				v92 = v22;
				break 'b12;
			}
		}
		v94 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v94;
	}
}

/// `k0_pass_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideace55be3486f25(cx: Cx) {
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
	i6152ff528a94af67(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideb6db68989383e7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a3), splat(0u32 as u32))));
		v19 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a0, v19, a4);
			v27 = add_r(v26, splat(4u32 as u32));
			v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v27), 1);
			v31 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a1, v30);
			v32 = bsl_r(v23, v31, splat(4294967295u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idece3e8ee54aac7f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v119: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v137: R<1>;
	'b5: {
		v8 = k;
		v23 = (l64(a0)[first(&v8)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = (l64(a1)[first(&v8)] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v8, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v8)] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v8, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v39 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
			v40 = i3f86837048e87129(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v39);
			v41 = mul_r(v39, splat(8u32 as u32));
			v42 = sub_r(a3, v41);
			v44 = ceq_r(v42, splat(0u32 as u32));
			v45 = and_r(v8, v44);
			v46 = lo::<1, 2>(v40);
			v47 = bic_r(v8, v45);
			v48 = any(&v47);
			if v48 {
				'b10: {
					v54 = if8c9776161fab6a4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v47, a0, a1, a2, 1u32);
					v56 = ceq_r(v54, splat(1u32 as u32));
					v57 = and_r(v47, v56);
					v58 = any(&v57);
					if v58 {
						v62 = i145969500c2e57a5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v57, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v64 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v57, a0, v62, and_r(v41, splat(1023u32 as u32)), 8u32);
						v65 = (!0u64);
						v69 = shrv64(splat64(v65 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v42), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v71 = and_r(v69, splat64(((!255u64)) as u64));
						v72 = and_r(v64, v71);
						v73 = mvn_r(v72);
						v81 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v73, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v73)), splat64(9259542123273814144u64 as u64)), v71), splat64(0u64 as u64));
						v82 = and_r(v57, v81);
						v83 = any(&v82);
						if v83 {
							v91 = and_r(v72, splat64(71777214294589695u64 as u64));
							v95 = bsl_w(v82, add64(v91, and_r(shr64(v72, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v72);
							v96 = and_r(v95, splat64(281470681808895u64 as u64));
							v100 = bsl_w(v82, add64(v96, and_r(shr64(v95, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v72);
							v101 = and_r(v100, splat64(4294967295u64 as u64));
							v107 = bsl_r(v82, (lo::<1, 2>(add64(v40, bsl_w(v82, add64(v101, shr64(v100, (32u64 as u32) % 64)), v72)))), v46);
							v108 = orr_r(v45, v82);
							(v86, v87) = (v108, v107);
							break 'b10;
						} else {
							(v86, v87) = (v45, v46);
							break 'b10;
						}
					} else {
						(v86, v87) = (v45, v46);
						break 'b10;
					}
				}
				v88 = bic_r(v47, v86);
				v89 = any(&v88);
				if v89 {
					v111 = add_r(v41, splat(1u32 as u32));
					(v114, v115, v116) = (v88, v111, v40);
					'l13: loop {
						'b18: {
							v117 = any(&v114);
							if v117 {
								v124 = cle_r(v115, a3);
								v125 = and_r(v114, v124);
								v126 = any(&v125);
								if v126 {
									v129 = i1555b3f4dfa66682(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v125, a0, a1, a2, 1u32, v115);
									v131 = bsl_w(v125, add64(v116, v129), v116);
									v132 = bic_r(v125, v86);
									v133 = any(&v132);
									if v133 {
										v137 = bsl_r(v132, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116) = (v132, v137, v131);
										continue 'l13;
									} else {
										v119 = v131;
										break 'b18;
									}
								} else {
									v119 = v116;
									break 'b18;
								}
							} else {
								v119 = v116;
								break 'b18;
							}
						}
						v121 = bsl_r(v88, (lo::<1, 2>(v119)), v87);
						v52 = v121;
						break 'b5;
					}
				} else {
					v52 = v87;
					break 'b5;
				}
			} else {
				v52 = v46;
				break 'b5;
			}
		} else {
			v50 = id0b0de9c87cdbc5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v23, v27, v32, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf6b2ff68cbf4fa4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v203: u64;
	let mut v204: R<2>;
	let mut v206: R<1>;
	v9 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 55296);
	{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v9, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v9, v98);
		v100 = bic_r(v9, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla(cx.fp as u64 + 19968, 208);
				v113 = fla(cx.fp as u64 + 26624, 208);
				if4e3f51396e6b45e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v67, v70, true);
				v115 = fla(cx.fp as u64 + 57856, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v100, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v100, 208);
				v118 = fla(cx.fp as u64 + 33280, 64);
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v120);
				v122 = fla(cx.fp as u64 + 20172, 208);
				v123 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v124 = fla(cx.fp as u64 + 35328, 64);
				v126 = splat(if ((v121 == v121)) { u32::MAX } else { 0 });
				v127 = bic_r(v100, v126);
				v128 = any(&v127);
				if v128 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, splat64(v121 as u64), v123);
					v132 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v100, 64);
					break 'b13;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v121, v123);
					v136 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v100, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v100, 64);
				v140 = (((v119 as u64)) as *const u32).read_unaligned();
				v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v140);
				v142 = fla(cx.fp as u64 + 20144, 208);
				v143 = ld_u64(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
				v145 = lda_u32(add64(v143, splat64(340u64 as u64)), v100);
				v148 = bsl_r(v100, cne_r(v145, splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
				v149 = and_r(v100, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla(cx.fp as u64 + 38400, 64);
					cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v149, 64);
					v154 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v154, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v149); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v159 = fla(cx.fp as u64 + 38400, 64);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v100, 64);
				v161 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v163 = lda_u32(add64(v161, splat64(8u64 as u64)), v100);
				v166 = ceq_r(cne_r(v163, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v167 = and_r(v100, v166);
				v168 = any(&v167);
				if v168 {
					icf028bbdfd9337d6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v167, v112, v141);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v174 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v53, v174);
				i151e87d2b266458c(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v100, v112, v118, v141, v175);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v100, 64);
				v178 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v180 = lda_u32(add64(v178, splat64(8u64 as u64)), v100);
				v183 = ceq_r(cne_r(v180, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v184 = and_r(v100, v183);
				v185 = any(&v184);
				if v185 {
					v187 = v78.wrapping_add(372u64);
					v189 = (((v141.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v187 as u64)) as *mut u32).write_unaligned(((v189 as u32)));
					break 'b22;
				} else {
					break 'b22;
				}
			}
			cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v100, 64);
			v195 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
			v197 = lda_u32(add64(v195, splat64(8u64 as u64)), v100);
			v199 = cne_r(v197, splat(0u32 as u32));
			v200 = and_r(v100, v199);
			v201 = any(&v200);
			if v201 {
				v203 = v78.wrapping_add(360u64);
				v204 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v206 = lda_u32(add64(v204, splat64(8u64 as u64)), v200);
				(((v203 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v206))[last(&v200)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf91583f8af6f884(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: bool;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v61: bool;
	let mut v52: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v80: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: bool;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: bool;
	let mut v92: u32;
	let mut v97: u32;
	let mut v101: u32;
	let mut v102: u32;
	let mut v105: u32;
	let mut v110: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v119: bool;
	let mut v144: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v130: bool;
	let mut v131: R<1>;
	let mut v134: u32;
	let mut v135: u32;
	let mut v140: bool;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v14 = 0u32;
		v19 = 1200u32.wrapping_add(16u32.wrapping_mul(a3));
		v23 = (((a0.wrapping_add(((v19.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 0u32);
		if v24 {
			v29 = (((a0.wrapping_add(((v19.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 > 0u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v24;
			break 'b3;
		}
	}
	'b6: {
		if ((!v33)) {
			v39 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v41, v42, v43, v44, v45, v46, v47, v48, v49, v50) = (v2, 0u32, v13, v14, v14, v14, v13, v7, v14, false);
					'l9: loop {
						'b13: {
							v52 = 1200u32.wrapping_add(16u32.wrapping_mul(v42));
							v56 = (((base_on(&v41, (a0.wrapping_add(((v52.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v57 = (v56 == 0u32);
							if v57 {
								v80 = (((base_on(&v41, (a0.wrapping_add(((v52.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v82 = if any(&v41) { ((v80 > 0u32)) } else { v57 };
								v85 = v82;
								break 'b13;
							} else {
								v85 = v57;
								break 'b13;
							}
						}
						'b16: {
							v86 = if any(&v41) { v85 } else { v43 };
							if ((!v86)) {
								(v67, v68, v69, v70, v71, v72, v73) = (v48, v44, v45, v46, v47, v49, v50);
								break 'b16;
							} else {
								v92 = (((base_on(&v41, (a0.wrapping_add(((v52 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v97 = (((base_on(&v41, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v92)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v101 = (((base_on(&v41, (a0.wrapping_add(((v97.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v102 = if any(&v41) { v101 } else { v44 };
								v105 = (((base_on(&v41, (a0.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v110 = (((base_on(&v41, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v105)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v114 = (((base_on(&v41, (a0.wrapping_add(((v110.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v115 = if any(&v41) { v114 } else { v45 };
								if ((v102 != v115)) {
									(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v46, v47, v49, v50);
									break 'b16;
								} else {
									v119 = any(&v41);
									if v119 {
										v123 = a0.wrapping_add(((v52.wrapping_add(8u32) as u64)));
										v124 = (((v123 as u64)) as *const u32).read_unaligned();
										v125 = if any(&v41) { v124 } else { v46 };
										if ((((v125 & 2u32)) != 0u32)) {
											v130 = if any(&v41) { false } else { v47 };
											v131 = orr_r(v48, v41);
											(v67, v68, v69, v70, v71, v72, v73) = (v131, v102, v115, v125, v130, v49, v50);
											break 'b16;
										} else {
											if v119 {
												v134 = (((v123 as u64)) as *const u32).read_unaligned();
												v135 = if any(&v41) { v134 } else { v49 };
												if ((((v135 & 1u32)) != 0u32)) {
													v140 = if any(&v41) { true } else { v50 };
													(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v135, v140);
													break 'b16;
												} else {
													(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v135, v50);
													break 'b16;
												}
											} else {
												(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v125, v47, v49, v50);
												break 'b16;
											}
										}
									} else {
										(v67, v68, v69, v70, v71, v72, v73) = (v48, v102, v115, v46, v47, v49, v50);
										break 'b16;
									}
								}
							}
						}
						v74 = bic_r(v41, v67);
						v75 = any(&v74);
						if v75 {
							v144 = if any(&v74) { v42.wrapping_add(1u32) } else { v42 };
							if v75 {
								if ((v144 < a1)) {
									(v41, v42, v43, v44, v45, v46, v47, v48, v49, v50) = (v74, v144, v86, v68, v69, v70, v71, v67, v72, v73);
									continue 'l9;
								} else {
									(v59, v60, v61) = (v67, v73, v71);
									break 'b10;
								}
							} else {
								(v59, v60, v61) = (v67, v73, v71);
								break 'b10;
							}
						} else {
							(v59, v60, v61) = (v67, v73, v71);
							break 'b10;
						}
					}
				} else {
					(v59, v60, v61) = (v7, false, v13);
					break 'b10;
				}
			}
			v62 = bic_r(v2, v59);
			v63 = if any(&v62) { v60 } else { v61 };
			v39 = v63;
			break 'b6;
		}
	}
	return v39;
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfed4ae6a3021454(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v6);
			'l3: loop {
				'b9: {
					v32 = any(&v28);
					if v32 {
						v40 = lda_u32(add64(a0, splat64(56u64 as u64)), v28);
						v42 = clt_r(v29, v40);
						v43 = and_r(v28, v42);
						v44 = any(&v43);
						if v44 {
							v48 = lda_u64(add64(a0, splat64(24u64 as u64)), v43);
							v51 = lda_u8(add64(v48, cat_w(v29, R([vdupq_n_u32(0); 1]))), v43);
							v52 = v51;
							v53 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, a1, v52);
							v54 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a2, a3, v52);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = bsl_r(v57, lt64s(v53, v54), v30);
							v60 = orr_r(v31, v57);
							v61 = bic_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v66 = bsl_r(v61, add_r(v29, splat(1u32 as u32)), v29);
								(v28, v29, v30, v31) = (v61, v66, v59, v60);
								continue 'l3;
							} else {
								(v34, v35) = (v60, v59);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v1, v34);
				v37 = bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
				v26 = v37;
				break 'b4;
			}
		} else {
			v24 = iaea6d20af65c16a7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, v16, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie02ab8d9d9afa1c9(cx: Cx) {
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
	i5dd903579285f81e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie04e2af948a04277(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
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
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		if4e3f51396e6b45e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 58880, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v4, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v4, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v38);
		v40 = fla(cx.fp as u64 + 39424, 64);
		cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v4, 64);
		v42 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v4);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			v50 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v47, 64);
			v52 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v47);
			v56 = lda_u32(add64(v50, splat64(24u64 as u64)), v47);
			v58 = clt_r(v56, v54);
			v59 = bic_r(v47, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v54);
			v61 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v62 = fla(cx.fp as u64 + 25088, 216);
			i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v11);
			v64 = fla(cx.fp as u64 + 54784, 216);
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v47, 216);
			v66 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
			v67 = fla(cx.fp as u64 + 32000, 216);
			i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v11);
			cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v47, 216);
			v71 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v72 = add_r(v66, v71);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v47, 64);
			v74 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v76 = lda_u32(add64(v74, splat64(4u64 as u64)), v47);
			v77 = mul_r(v72, v76);
			v79 = lda_u32(add64(v61, splat64(32u64 as u64)), v47);
			v81 = clt_r(v79, v77);
			v82 = bic_r(v47, v81);
			v85 = bsl_r(v47, add_r(v60, bsl_r(v82, splat(0u32 as u32), v77)), splat(0u32 as u32));
			v88 = v85;
			break 'b6;
		} else {
			v88 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v88;
}

