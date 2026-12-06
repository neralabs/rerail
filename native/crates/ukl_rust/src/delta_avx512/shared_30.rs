//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65905ecf5ddfa8fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: i64;
	let mut v18: i64;
	let mut v21: u32;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v28: R<1>;
	'b3: {
		v0 = k;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v18 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		if ((a2 < 64u32)) {
			v21 = v14.wrapping_add(1704u32);
			v26 = (((v12.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = splat(v26 as u32);
			break 'b3;
		} else {
			v28 = ib3440cd3c15e83ea(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat64(v16 as u64), splat64(v18 as u64), a2);
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65c9927971b39822(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = if90c527ef9325c00(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = if90c527ef9325c00(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65d83dc72d687034(cx: Cx) {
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
	i799c4c9bfda8bac3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66332c11ea42863d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v63: u32;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a1, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v18);
			v20 = any(&v19);
			if v20 {
				(v28, v29, v30, v31) = (v19, 0u32, splat(4294967295u32 as u32), v18);
				'l6: loop {
					'b11: {
						v32 = any(&v28);
						if v32 {
							v40 = lda_u32(add64(a0, splat64(320u64 as u64)), v28);
							v42 = clt_r(splat(v29 as u32), v40);
							v43 = and_r(v28, v42);
							v44 = any(&v43);
							if v44 {
								v53 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v29).wrapping_add(0u32))) as u64)) as u64)), v43);
								v55 = ceq_r(v53, a1);
								v56 = and_r(v43, v55);
								v57 = bsl_r(v56, splat(v29 as u32), v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v43, v58);
								v60 = any(&v59);
								if v60 {
									v63 = v29.wrapping_add(1u32);
									(v28, v29, v30, v31) = (v59, v63, v57, v58);
									continue 'l6;
								} else {
									(v34, v35) = (v58, v57);
									break 'b11;
								}
							} else {
								(v34, v35) = (v31, v30);
								break 'b11;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b11;
						}
					}
					v36 = bic_r(v19, v34);
					v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
					v24 = v37;
					break 'b5;
				}
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v22 = i3b9f42a83c9e7232(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66518b97d93df6e0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v7 = a3.wrapping_add(a4);
		v8 = a3.wrapping_add(1u32);
		if ((v7 < v8)) {
			v13 = v8;
			break 'b3;
		} else {
			v13 = v7;
			break 'b3;
		}
	}
	'b6: {
		v18 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 < v18)) {
			v23 = v13;
			break 'b6;
		} else {
			v23 = v18;
			break 'b6;
		}
	}
	'b9: {
		if ((v23 < v8)) {
			v28 = v8;
			break 'b9;
		} else {
			v28 = v23;
			break 'b9;
		}
	}
	return v28;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6681cb856185277a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = iab615aa08b383605(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i669733073d3952f7(cx: Cx) {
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
	idc1b3fad83d1f4c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i669958cca7b02cb0(cx: Cx) {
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
	i5b4b396996991e28(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i671a00a86e0520b9(cx: Cx) {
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
	i625716b14c40c015(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i672887dcee288521(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v17 = fla((cx.fp as u64).wrapping_add(7680), 80);
		v19 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v20 = fla((cx.fp as u64).wrapping_add(10240), 80);
		v21 = (l64(a0)[first(&v2) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i2916a8746e4c6ca6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v19);
			v28 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		} else {
			i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v21, v19);
			v32 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v2, 80);
	v37 = ld_u64(((cx.fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v39 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v43 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v45, v46, v47, v48, v49, v50, v51, v52) = (v2, v41, v39, a1, 0u32, v37, v8, v43);
	'l4: loop {
		'b9: {
			v53 = sub_r(v46, v47);
			v54 = i42fbaff1daa27655(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, v17);
			v55 = add_r(v53, v54);
			v56 = clt_r(v48, v55);
			v57 = v56;
			v58 = bic_r(v45, v57);
			v59 = v49.wrapping_add(1u32);
			v61 = lda_u32(add64(a0, splat64(204u64 as u64)), v58);
			v64 = orr_r(v56, ceq_r(splat(v59 as u32), v61));
			v65 = and_r(v45, v64);
			v66 = any(&v65);
			if v66 {
				'b10: {
					sta_u8(a3, v65, and_r(cge_r(v48, v53), splat(1)));
					v70 = cne_r(lda_u8(a3, v65), R([vdupq_n_u32(0); 1]));
					v71 = v70;
					v72 = and_r(v65, v71);
					v73 = bic_r(v65, v71);
					v74 = any(&v72);
					if v74 {
						v82 = lda_u32(add64(v50, splat64(8u64 as u64)), v72);
						v85 = ibb8375981666d472(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v72, v50, 0u32, sub_r(add_r(v82, v48), v53), splat(1u32 as u32), 0u64);
						v87 = lo::<1, 2>(v85);
						v90 = v87;
						break 'b10;
					} else {
						v90 = splat(v16 as u32);
						break 'b10;
					}
				}
				sta_u32(a2, v65, bsl_r(v73, add_r(v47, v48), v90));
				v94 = fla((cx.fp as u64).wrapping_add(16384), 80);
				cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(7680), &v65, 80);
				v96 = orr_r(v51, v65);
				v77 = v96;
				break 'b9;
			} else {
				v77 = v51;
				break 'b9;
			}
		}
		'b15: {
			v78 = bic_r(v45, v77);
			v79 = any(&v78);
			if v79 {
				'b16: {
					v99 = bsl_r(v78, sub_r(v48, v55), v48);
					v100 = fla((cx.fp as u64).wrapping_add(13568), 80);
					v101 = (l64(a0)[first(&v78) & 15] as u64);
					v103 = eq64(a0, splat64(v101 as u64));
					v104 = bic_r(v78, v103);
					v105 = any(&v104);
					if v105 {
						i2916a8746e4c6ca6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v78, a0, v52);
						v115 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					} else {
						i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v78, v101, v52);
						v119 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(13568), &v78, 80);
				v124 = ld_u64(((cx.fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v126 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v128 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v130 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v131 = bsl_w(v78, v124, v50);
				v132 = bsl_r(v78, v126, v47);
				v133 = bsl_r(v78, v128, v46);
				v134 = bsl_r(v78, v130, v52);
				(v108, v109, v110, v111, v112) = (v133, v132, v99, v131, v134);
				break 'b15;
			} else {
				(v108, v109, v110, v111, v112) = (v46, v47, v48, v50, v52);
				break 'b15;
			}
		}
		if v79 {
			if v79 {
				(v45, v46, v47, v48, v49, v50, v51, v52) = (v78, v108, v109, v110, v59, v111, v77, v112);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67869a1d6133d8b3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v50: R<1>;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v160: bool;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: u32;
	let mut v370: u32;
	let mut v371: u64;
	let mut v373: u32;
	let mut v375: u32;
	let mut v376: u32;
	let mut v378: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u32;
	let mut v389: bool;
	let mut v393: u32;
	let mut v394: bool;
	let mut v397: bool;
	let mut v199: u64;
	let mut v200: u32;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: u32;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v214: u32;
	let mut v216: u32;
	let mut v222: u32;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v239: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: bool;
	let mut v294: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v259: u32;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v315: R<1>;
	let mut v264: u32;
	let mut v267: u32;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v269: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v339: u64;
	let mut v336: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v337: bool;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v353: u32;
	let mut v358: R<1>;
	let mut v359: u64;
	let mut v364: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(16u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v19, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v19, v121);
		v123 = bic_r(v19, v122);
		v124 = any(&v123);
		if v124 {
			v136 = cne_r(v104, splat(0u32 as u32));
			v137 = and_r(v123, v136);
			v138 = orr_r(v122, v137);
			v139 = bic_r(v123, v138);
			v140 = any(&v139);
			if v140 {
				'b21: {
					'b20: {
						'b15: {
							v144 = (((v93.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v145 = (((v93 as u64)) as *const u32).read_unaligned();
							if ((v145 == 4u32)) {
								break 'b15;
							} else {
								if ((v145 == 3u32)) {
									break 'b15;
								} else {
									break 'b20;
								}
							}
						}
						v153 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v154 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v76, v153);
						v156 = (((v154.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v160 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v101, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v156)) as u64)));
						if ((!v160)) {
							break 'b21;
						} else {
							if v140 {
								v172 = (((v90.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v173 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v76, v172);
								(((v173.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								if ((v145 == 3u32)) {
									break 'b21;
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
					}
					if v140 {
						v182 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v183 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v76, v182);
						v185 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v186 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v76, v185);
						v187 = v186.wrapping_add(352u64);
						v188 = (((v187 as u64)) as *const u32).read_unaligned();
						if ((v188 == 0u32)) {
							break 'b21;
						} else {
							v193 = v186.wrapping_add(356u64);
							v194 = (((v193 as u64)) as *const u32).read_unaligned();
							if ((v194 != 0u32)) {
								break 'b21;
							} else {
								if v140 {
									v199 = v186.wrapping_add(324u64);
									v200 = (((v199 as u64)) as *const u32).read_unaligned();
									if ((v200 != 0u32)) {
										(((v193 as u64)) as *mut u32).write_unaligned(1u32);
										break 'b21;
									} else {
										if v140 {
											'b48: {
												if v140 {
													(v209, v210, v211, v212) = (v139, 0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													'l47: loop {
														'b53: {
															v214 = v144.wrapping_mul(8u32).wrapping_add(v210);
															v216 = (((base_on(&v209, (v183.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
															v222 = (((base_on(&v209, (v183.wrapping_add(((v216.wrapping_add(128u32.wrapping_mul(v214)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((!((v222 != 0u32)))) {
																(v233, v234) = (v211, v212);
																break 'b53;
															} else {
																v239 = any(&v209);
																if v239 {
																	'b68: {
																		v245 = (((v90.wrapping_add((((2u32.wrapping_add(v210) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v246 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v209, v76, v245);
																		v248 = (((v246.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																		v249 = (v248 == 810440018u32);
																		if v249 {
																			v253 = (((v246.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																			v255 = (((v246.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																			if ((v253 < v255)) {
																				v259 = v253;
																				break 'b68;
																			} else {
																				v259 = v255;
																				break 'b68;
																			}
																		} else {
																			v259 = 0u32;
																			break 'b68;
																		}
																	}
																	'b76: {
																		if v249 {
																			v264 = (((v246.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
																			v267 = v264;
																			break 'b76;
																		} else {
																			v267 = 0u32;
																			break 'b76;
																		}
																	}
																	'b83: {
																		v269 = 384u32.wrapping_add(8u32.wrapping_mul(v210));
																		v272 = v186.wrapping_add(((v269.wrapping_add(4u32) as u64)));
																		v273 = (((v272 as u64)) as *const u32).read_unaligned();
																		if ((v267 > 0u32)) {
																			v276 = bsl_r(v209, splat(if true { u32::MAX } else { 0 }), v211);
																			v279 = v276;
																			break 'b83;
																		} else {
																			v279 = v211;
																			break 'b83;
																		}
																	}
																	'b92: {
																		if ((v259 > v273)) {
																			v282 = bsl_r(v209, splat(if true { u32::MAX } else { 0 }), v212);
																			v285 = v282;
																			break 'b92;
																		} else {
																			v285 = v212;
																			break 'b92;
																		}
																	}
																	if ((v145 == 2u32)) {
																		(((v186.wrapping_add(((v269 as u64))) as u64)) as *mut u32).write_unaligned(v273);
																		(((v272 as u64)) as *mut u32).write_unaligned(v259);
																		(v233, v234) = (v279, v285);
																		break 'b53;
																	} else {
																		(v233, v234) = (v279, v285);
																		break 'b53;
																	}
																} else {
																	(v233, v234) = (v211, v212);
																	break 'b53;
																}
															}
														}
														v235 = bic_r(v209, v138);
														v236 = any(&v235);
														if v236 {
															v294 = v210.wrapping_add(1u32);
															if v236 {
																if ((v294 < 8u32)) {
																	(v209, v210, v211, v212) = (v235, v294, v233, v234);
																	continue 'l47;
																} else {
																	(v226, v227) = (v233, v234);
																	break 'b48;
																}
															} else {
																(v226, v227) = (v233, v234);
																break 'b48;
															}
														} else {
															(v226, v227) = (v233, v234);
															break 'b48;
														}
													}
												} else {
													(v226, v227) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													break 'b48;
												}
											}
											v228 = bic_r(v139, v138);
											v229 = any(&v228);
											if v229 {
												if ((v145 == 2u32)) {
													break 'b21;
												} else {
													if v229 {
														'b75: {
															v307 = v226;
															v308 = and_r(v228, v307);
															v309 = any(&v308);
															if v309 {
																(((v193 as u64)) as *mut u32).write_unaligned(2u32);
																v315 = v308;
																break 'b75;
															} else {
																v315 = v50;
																break 'b75;
															}
														}
														v316 = bic_r(v228, v315);
														v317 = bic_r(v316, v138);
														v318 = any(&v317);
														if v318 {
															'b90: {
																v320 = v186.wrapping_add(364u64);
																v321 = (((v320 as u64)) as *const u32).read_unaligned();
																if ((v321 == 1u32)) {
																	v325 = v186.wrapping_add(372u64);
																	v326 = (((v325 as u64)) as *const u32).read_unaligned();
																	(((v325 as u64)) as *mut u32).write_unaligned(0u32);
																	if ((v326 != 0u32)) {
																		v339 = v186.wrapping_add(368u64);
																		(((v339 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v326));
																		v336 = v317;
																		break 'b90;
																	} else {
																		(((v320 as u64)) as *mut u32).write_unaligned(2u32);
																		v336 = v317;
																		break 'b90;
																	}
																} else {
																	'b91: {
																		(((v320 as u64)) as *mut u32).write_unaligned(0u32);
																		v332 = ceq_r(v227, R([vdupq_n_u32(0); 1]));
																		v333 = and_r(v317, v332);
																		v334 = any(&v333);
																		if v334 {
																			(((v193 as u64)) as *mut u32).write_unaligned(1u32);
																			v346 = orr_r(v315, v333);
																			v349 = v346;
																			break 'b91;
																		} else {
																			v349 = v315;
																			break 'b91;
																		}
																	}
																	v350 = bic_r(v317, v349);
																	v351 = bic_r(v350, v138);
																	v336 = v351;
																	break 'b90;
																}
															}
															v337 = any(&v336);
															if v337 {
																v353 = (((v187 as u64)) as *const u32).read_unaligned();
																if ((v353 >= 1024u32)) {
																	(((v193 as u64)) as *mut u32).write_unaligned(1u32);
																	{ let a = [(v199 as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v336); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v359 = v101.wrapping_add(360u64);
																	(((v359 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
																	break 'b21;
																} else {
																	if v337 {
																		v364 = (((v187 as u64)) as *const u32).read_unaligned();
																		(((v187 as u64)) as *mut u32).write_unaligned(v364.wrapping_add(1u32));
																		break 'b21;
																	} else {
																		break 'b21;
																	}
																}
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
											} else {
												break 'b21;
											}
										} else {
											break 'b21;
										}
									}
								} else {
									break 'b21;
								}
							}
						}
					} else {
						break 'b21;
					}
				}
				v149 = bic_r(v139, v138);
				v150 = any(&v149);
				if v150 {
					v370 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v371 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v149, v76, v370);
					v373 = (((v93.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v375 = 320u32.wrapping_add(4u32.wrapping_mul(v373));
					v376 = v375.wrapping_add(4u32);
					v378 = (((v101.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					if ((v376 <= v378)) {
						'b40: {
							v383 = (((v90.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v384 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v149, v76, v383);
							v386 = v384.wrapping_add(((v375 as u64)));
							v388 = (((v371.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v389 = (v388 != 0u32);
							if v389 {
								v393 = (((v371.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v394 = (v393 == 0u32);
								v397 = v394;
								break 'b40;
							} else {
								v397 = v389;
								break 'b40;
							}
						}
						v398 = splat(if v397 { u32::MAX } else { 0 });
						v399 = bic_r(v149, v398);
						v401 = (words1(bsl_r(v399, splat(0u32 as u32), splat(1u32 as u32)))[first(&v149) & 15] as u32);
						(((v386 as u64)) as *mut u32).write_unaligned(v401);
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

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67c9e58c44ecfbae(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6823a1b66e6a9542(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v0 = k;
	v9 = i238243f21d5cf1e6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
	v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v16 = clt_r(v9, splat(v14 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(v14 as u32), v9);
	v19 = i238243f21d5cf1e6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
	v20 = i6ec97c1c724de101(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a1, a2, 2u32, a3);
	v22 = add_r(v19, (lo::<1, 2>(v20)));
	v24 = clt_r(v22, v18);
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, v18);
	v27 = (((v13 as u64)) as *const u32).read_unaligned();
	v29 = clt_r(v26, splat(v27 as u32));
	v30 = bic_r(v0, v29);
	return bsl_r(v30, splat(v27 as u32), v26);
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68961e1968eda8e5(cx: Cx) {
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
	i8ba4fa9521525b26(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68abb4308b80f46d(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i9bd5fa1a5e0303a6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68b3ddff28543154(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68d7df11abd44cf7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 15] as u64);
				v71 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(34816), 216);
								v149 = (l64(v146)[first(&v115) & 15] as u64);
								ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v142, v145, false);
								v151 = (cx.fp as u64).wrapping_add(66560);
								cpy(at((cx.fp as u64).wrapping_add(34816), iota(0), 216), [(v151 as u64); 16], &v115, 216);
								v154 = ld_u32(((cx.fp as u64).wrapping_add(34816).wrapping_add(212u64)) as *const u8, iota(0), 216);
								v155 = bsl_r(v115, v154, v85);
								v156 = fla((cx.fp as u64).wrapping_add(41728), 64);
								v157 = v142.wrapping_add(4u64);
								v158 = (((v157 as u64)) as *const u32).read_unaligned();
								v159 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v158);
								v160 = (words1(v155)[first(&v115) & 15] as u32);
								v161 = fla((cx.fp as u64).wrapping_add(43776), 64);
								idef47040e179673a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v159, v160);
								v163 = (cx.fp as u64).wrapping_add(49664);
								cpy(at((cx.fp as u64).wrapping_add(43776), iota(0), 64), [(v163 as u64); 16], &v115, 64);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v166 = (((v157 as u64)) as *const u32).read_unaligned();
								v167 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v166);
								(v170, v171) = (v160, v155);
								break 'b25;
							} else {
								(v170, v171) = (v45, v85);
								break 'b25;
							}
						}
						v173 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v170 as u32)))[first(&v62) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v173);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69411a0fb6921a39(cx: Cx) {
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
	i7d3c806712d176a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69873713621c946e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	'b3: {
		v0 = k;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		v14 = a0.wrapping_add(8u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = a0.wrapping_add(40u64);
		v17 = (((v14 as u64)) as *const u64).read_unaligned();
		v18 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, v15, v16, v17, a1);
		v20 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v18));
		v23 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v20), 1);
		v26 = ceq_r(cne_r(and_r(v23, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v27 = v26;
		v28 = and_r(v0, v27);
		v29 = any(&v28);
		if v29 {
			v31 = (((v12 as u64)) as *const u64).read_unaligned();
			v32 = (((v14 as u64)) as *const u64).read_unaligned();
			v33 = (((v14 as u64)) as *const u64).read_unaligned();
			v34 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v28, v32, v16, v33, a1);
			v36 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v34));
			v39 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v28, v36), 1);
			v42 = bsl_r(v28, clt_r(and_r(v39, splat(65535u32 as u32)), splat(51u32 as u32)), v26);
			v45 = v42;
			break 'b3;
		} else {
			v45 = v26;
			break 'b3;
		}
	}
	return v45;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69ba9fbf46d6675c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = ib29bb11ad35caf33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i969aaf1e63f2b345(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i6f82782de47f6863(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words1(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v53 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v54 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v55 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v56 = i951cafb6df7ba5a2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), splat(v53 as u32), v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `wave_join_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69baec95078a7f21(cx: Cx) {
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
	if8e0d15550f95c55(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69ee54d9dd1de1a5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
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
	v8 = iea4c14749a274e84(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let i = words1(iota(0)); stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v26 = i77cabb0da45bcb26(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v11, v24);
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

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a053a667bfa0966(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = id51bdd7ac8ed395a(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v3, v19);
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v32 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v30 = i80860005638c8526(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v21, a3, a4, v16);
					v32 = v30;
					break 'b6;
				}
			}
			(v34, v35, v36, v37, v38) = (v21, splat(a1 as u32), splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v20);
			'l7: loop {
				'b12: {
					v39 = any(&v34);
					if v39 {
						v45 = cne_r(v35, splat(a2 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v51 = fla((cx.fp as u64).wrapping_add(12032), 80);
								i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, a0, v35);
								v53 = fla((cx.fp as u64).wrapping_add(24064), 80);
								cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v46, 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v46, 80);
								v57 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v58 = bsl_r(v46, v57, v36);
								v59 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v46, 80);
								v61 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v62 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = bic_r(v46, v63);
								v66 = any(&v64);
								if v66 {
									v69 = i5596223dbb4b2f30(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v64, v59, splat64(a3 as u64), a4);
									v71 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v69.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v74 = v71;
									break 'b15;
								} else {
									v74 = splat(v13 as u32);
									break 'b15;
								}
							}
							'b18: {
								v75 = any(&v65);
								if v75 {
									v77 = i8499cdad2a733b00(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v65, v59, v32, a4);
									v79 = bsl_r(v65, and_r(v77, splat(1)), v74);
									v82 = v79;
									break 'b18;
								} else {
									v82 = v74;
									break 'b18;
								}
							}
							v84 = cne_r(v82, R([vdupq_n_u32(0); 1]));
							v85 = and_r(v46, v84);
							v86 = bsl_r(v85, splat(if false { u32::MAX } else { 0 }), v37);
							v87 = orr_r(v38, v85);
							v88 = bic_r(v46, v87);
							v89 = bsl_r(v88, v58, v35);
							(v34, v35, v36, v37, v38) = (v88, v89, v58, v86, v87);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v41 = bic_r(v21, v38);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v37);
				v27 = v42;
				break 'b5;
			}
		} else {
			v27 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v27;
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a610b04acacb6ba(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<2>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 1]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((cx.fp as u64).wrapping_add(14592), 32);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((cx.fp as u64).wrapping_add(15616), 32);
			v83 = (l64(v21)[first(&v2) & 15] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				i3218fb40e1b0df12(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v77, v81, v66);
				v116 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i21473683f88fe1eb(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v83, v77, v81, v66);
				v120 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(15616), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((cx.fp as u64).wrapping_add(16640), 32);
					v128 = (l64(v21)[first(&v124) & 15] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						i85ab33a4522ca0b9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v21, v56, v61);
						v159 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						id254b4cdb2b9054c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v128, v56, v61);
						v163 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(16640), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v145 = lda_u32(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 1]))), v2);
		v149 = lo::<1, 2>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 1])));
		v155 = i8e4f970eb4b26d57(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v41, v73, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		sta_u64(v153, v2, v155);
		return ;
	}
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

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a78c337bd4ed60f(cx: Cx) {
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
	i4535d138be21c89c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a86a97d96b48a31(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	'b3: {
		v4 = k;
		v20 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = (v20.wrapping_shr(12u32 as u32) & 15u32);
		v24 = ic95df2d0dbd20655(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v29 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, v24, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v22)), 8u32);
		if ((v22 >= 8u32)) {
			v32 = (!0u64);
			v39 = v32;
			break 'b3;
		} else {
			v37 = 1u64.wrapping_shl(((v22.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v39 = v37;
			break 'b3;
		}
	}
	return ((v29 & v39));
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aa2ab7866f0e128(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v34: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v51: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v97: u32;
	v3 = k;
	v15 = and_r(a1, splat(15));
	v16 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
	v17 = a2.checked_div(16u32).unwrap_or(0);
	(v19, v20) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v21 = id2959aa9ba3f16ed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v19, v20);
			v23 = cge_r(v15, splat(v20 as u32));
			v24 = and_r(v3, v23);
			v26 = bsl_w(v24, add64(v19, v21), v19);
			v27 = any(&v3);
			if v27 {
				v34 = v20.wrapping_shl(1u32 as u32);
				if v27 {
					if ((v34 < 16u32)) {
						(v19, v20) = (v26, v34);
						continue 'l1;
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
		'b11: {
			v30 = ceq_r(v15, splat(15u32 as u32));
			v31 = and_r(v3, v30);
			v32 = any(&v31);
			if v32 {
				v42 = mul_r(splat(2u32 as u32), v16);
				v45 = add64(splat64(a3 as u64), mul64(cat_w(v42, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v42); stj_u32(v31, (lo::<1, 2>(v26)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v48 = add_r(v42, splat(1u32 as u32));
				v51 = add64(splat64(a3 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v48); stj_u32(v31, (lo::<1, 2>(shr64(v26, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v17)) {
				(v60, v61, v62) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v60);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v60 as u32), v16);
					v79 = bic_r(v3, v78);
					v81 = add64(v61, bsl_w(v79, splat64(0u64 as u64), splat64(v76 as u64)));
					v82 = v62.wrapping_add(v76);
					if v27 {
						v97 = v60.wrapping_add(1u32);
						if v27 {
							if ((v97 < v17)) {
								(v60, v61, v62) = (v97, v81, v82);
								continue 'l14;
							} else {
								(v84, v85) = (v81, v82);
								break 'b15;
							}
						} else {
							(v84, v85) = (v81, v82);
							break 'b15;
						}
					} else {
						(v84, v85) = (v81, v82);
						break 'b15;
					}
				}
			} else {
				(v84, v85) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v88 = sub64(add64(v84, v26), a0);
		v89 = fla((cx.fp as u64).wrapping_add(3072), 16);
		{ let i = words1(iota(0)); stj_u64(v3, v88, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, splat64(v85 as u64), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		return ;
	}
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ae358d8e4d78711(cx: Cx) {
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
	i6d414773e7fe412d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b6218236ca4bc53(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		if a3 {
			v12 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v16 = v12;
			break 'b3;
		} else {
			v14 = lda_u32(a1, v1);
			v16 = v14;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v18 = lda_u32(a1, v1);
			v23 = v18;
			break 'b6;
		} else {
			v21 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v23 = v21;
			break 'b6;
		}
	}
	'b9: {
		v24 = i0d79113a791c869e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v16, a4);
		v25 = ceq_r(v24, R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i0d79113a791c869e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v27, a0, v23, a4);
			v31 = bsl_r(v27, v30, v25);
			v34 = v31;
			break 'b9;
		} else {
			v34 = v25;
			break 'b9;
		}
	}
	'b14: {
		v35 = v34;
		v36 = and_r(v1, v35);
		v37 = bic_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			'b15: {
				v40 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v37, a0, v16, a4, splat(a2 as u32));
				sta_u64(a5, v37, v40);
				v42 = lda_u64(a5, v37);
				v43 = (words1(v23)[first(&v37) & 15] as u32);
				v44 = i76a222cd9d40d4e7(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v37, a0, v43, a2, v42);
				v46 = ceq_r(cne_r(v44, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
				v47 = v46;
				v48 = and_r(v37, v47);
				v49 = any(&v48);
				if v49 {
					v54 = lda_u64(a5, v48);
					v55 = (words1(v16)[first(&v48) & 15] as u32);
					v56 = i76a222cd9d40d4e7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v48, a0, v55, a2, v54);
					v58 = bsl_r(v48, ceq_r(v56, a4), v46);
					v61 = v58;
					break 'b15;
				} else {
					v61 = v46;
					break 'b15;
				}
			}
			v62 = bsl_r(v37, v61, splat(if false { u32::MAX } else { 0 }));
			v52 = v62;
			break 'b14;
		} else {
			v52 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v52;
}

/// `merge_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b62fcfef7f7cd6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v8: R<1>;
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
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v122: R<1>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v186: R<2>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: bool;
	let mut v211: bool;
	let mut v208: u32;
	let mut v209: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v221: u32;
	let mut v222: bool;
	let mut v229: bool;
	let mut v226: u32;
	let mut v227: bool;
	let mut v232: R<2>;
	let mut v234: R<2>;
	v8 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(8704);
	v57 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(94208);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, a5, a3, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v8, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 15] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			'b16: {
				v125 = fla((cx.fp as u64).wrapping_add(20992), 216);
				v126 = fla((cx.fp as u64).wrapping_add(27904), 216);
				i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v56, v70, v73, false);
				v128 = fla((cx.fp as u64).wrapping_add(97280), 216);
				cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(97280), &v8, 216);
				cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v8, 216);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(27904).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = fla((cx.fp as u64).wrapping_add(34816), 64);
				v136 = v70.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v56, v137);
				v139 = fla((cx.fp as u64).wrapping_add(36864), 64);
				i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v138, v134);
				v141 = fla((cx.fp as u64).wrapping_add(80384), 64);
				cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(80384), &v8, 64);
				cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v8, 64);
				v144 = (((v136 as u64)) as *const u32).read_unaligned();
				v145 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v56, v144);
				i51ff74a96b5baf8e(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v135, a30, a31, a27);
				v147 = cne_r(a30, splat(0u32 as u32));
				v148 = v147;
				v149 = bic_r(v8, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla((cx.fp as u64).wrapping_add(77312), 64);
					cpyb((cx.fp as u64).wrapping_add(77312), (cx.fp as u64).wrapping_add(34816), &v149, 64);
					v154 = ld_u64(((cx.fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					v155 = (((cx.fp as u64).wrapping_add(77312).wrapping_add(first(&v149) as u64 * 64)) as *const u64).read_unaligned();
					v157 = (((v155.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = bsl_r(v149, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), v147);
					v162 = v159;
					break 'b16;
				} else {
					v162 = v147;
					break 'b16;
				}
			}
			v163 = v162;
			v164 = and_r(v8, v163);
			v165 = bic_r(v8, v164);
			v166 = any(&v165);
			if v166 {
				v169 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v170 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v56, v169);
				v172 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v173 = v145.wrapping_add(432u64);
				v174 = (((cx.fp as u64).wrapping_add(27904).wrapping_add(192u64).wrapping_add(first(&v165) as u64 * 216)) as *const u64).read_unaligned();
				v175 = idc8a386de00afdc0(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v174, v170, v172, v173);
				if ((!v175)) {
					v179 = fla((cx.fp as u64).wrapping_add(77312), 64);
					cpyb((cx.fp as u64).wrapping_add(77312), (cx.fp as u64).wrapping_add(34816), &v165, 64);
					v181 = ld_u64(((cx.fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v181, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v165); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					return ;
				} else {
					if v166 {
						'b25: {
							v186 = fla((cx.fp as u64).wrapping_add(39168), 104);
							v188 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v189 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v56, v188);
							v190 = fla((cx.fp as u64).wrapping_add(77312), 64);
							cpyb((cx.fp as u64).wrapping_add(77312), (cx.fp as u64).wrapping_add(34816), &v165, 64);
							v192 = ld_u64(((cx.fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
							v194 = lda_u32(add64(v192, splat64(4u64 as u64)), v165);
							v195 = fla((cx.fp as u64).wrapping_add(42496), 104);
							ifce23d0a78fa5d15(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, splat64(v189 as u64), v125, v194);
							v197 = fla((cx.fp as u64).wrapping_add(103424), 104);
							cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(103424), &v165, 104);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v165, 104);
							i3beffd8715779e0d(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v125, v135, v145, v186, 2u32, v81);
							v201 = v81.wrapping_add(360u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = (v202 != 0u32);
							if v203 {
								v211 = v203;
								break 'b25;
							} else {
								v208 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v209 = (v208 != 0u32);
								v211 = v209;
								break 'b25;
							}
						}
						'b28: {
							if ((!v211)) {
								v214 = fla((cx.fp as u64).wrapping_add(45824), 480);
								i43a4d2eb4e574114(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v125, splat64(v145 as u64));
								v216 = fla((cx.fp as u64).wrapping_add(114688), 480);
								cpyb((cx.fp as u64).wrapping_add(45824), (cx.fp as u64).wrapping_add(114688), &v165, 480);
								i090424294fee5f6e(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v145, v214, v81);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v221 = (((v201 as u64)) as *const u32).read_unaligned();
							v222 = (v221 != 0u32);
							if v222 {
								v229 = v222;
								break 'b31;
							} else {
								v226 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v227 = (v226 != 0u32);
								v229 = v227;
								break 'b31;
							}
						}
						if ((!v229)) {
							v232 = fla((cx.fp as u64).wrapping_add(61184), 480);
							i43a4d2eb4e574114(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v125, splat64(v145 as u64));
							v234 = fla((cx.fp as u64).wrapping_add(114688), 480);
							cpyb((cx.fp as u64).wrapping_add(61184), (cx.fp as u64).wrapping_add(114688), &v165, 480);
							i764f23a8dfd3f589(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v125, v145, v232, v81);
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
		}
	}
}

