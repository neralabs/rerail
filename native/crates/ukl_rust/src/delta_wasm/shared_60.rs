//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic8e14d8fa9790fef(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ibea88bcb6aa12b88(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic8e1bc5c69ceb842(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i70161924d3d8ce6c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic90aaacf43a57c87(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i226af2b0a69f40c0(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ix_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic92aed77c90d6b12(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v11);
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v20 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v81 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v71);
											v82 = ib82fbbdb0f912a55(cx, fp.wrapping_add(13824), v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, a4);
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic94c49c072f15747(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = if9e5aedbe9f67625(cx, fp.wrapping_add(5120), v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = i26812921695202d3(cx, fp.wrapping_add(3072), v43, a0, a1, a2, a6, v44);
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

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic95313c20bdf516a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v20: u64;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v6 = fla((fp as u64).wrapping_add(6400), 376);
		v7 = fla((fp as u64).wrapping_add(37632), 376);
		v8 = fla((fp as u64).wrapping_add(49664), 376);
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			i89c8144a56c242b0(cx, fp.wrapping_add(74240), v0, a0, splat(a1 as u32));
			v16 = fla((fp as u64).wrapping_add(92160), 376);
			cpyb((fp as u64).wrapping_add(49664), (fp as u64).wrapping_add(92160), &v0, 376);
			break 'b3;
		} else {
			i88870a30583ce648(cx, fp.wrapping_add(74240), v0, v9, a1);
			v20 = (fp as u64).wrapping_add(92160);
			cpy(at((fp as u64).wrapping_add(49664), iota(0), 376), [(v20 as u64); 8], &v0, 376);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v0, 376);
	v24 = fla((fp as u64).wrapping_add(37936), 376);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 376)) as *mut u8);
	v26 = fla((fp as u64).wrapping_add(37912), 376);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 376)) as *mut u8);
	v29 = fla((fp as u64).wrapping_add(37896), 376);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 376)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(61952), 376);
	cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(37632), &v0, 376);
	v33 = fla((fp as u64).wrapping_add(18432), 376);
	cpyb((fp as u64).wrapping_add(18432), (fp as u64).wrapping_add(61952), &v0, 376);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 376);
	v36 = i299de39ca2e47a90(cx, fp.wrapping_add(31232), v0, v6);
	return v36;
}

/// `order_open`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic983c85be6a32513(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ie9a3125fa6f7b094(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic983ffdc7d46b627(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: i64;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v188: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: i64;
	let mut v218: bool;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v230: R<4>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v241: R<4>;
	let mut v246: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v264: R<4>;
	let mut v295: u64;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v282: R<4>;
	let mut v289: R<2>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v278: R<2>;
	let mut v280: R<4>;
	'b5: {
		v2 = k;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = any(&v38);
		if v39 {
			v42 = ceq_r(a5, splat(0u32 as u32));
			v43 = and_r(v2, v42);
			v44 = bic_r(v2, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ceq_r(a3, splat(6u32 as u32));
				v53 = and_r(v44, v52);
				v54 = add64(a1, splat64(16u64 as u64));
				v55 = lda_u64(v54, v53);
				v56 = ceq_r(a5, splat(1u32 as u32));
				v57 = v56;
				v58 = bic_r(v53, v57);
				v62 = lda_u32_o(add64(v55, cat_w(bsl_r(v58, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v64 = bsl_w(v53, cat_w(v62, R([vdupq_n_u32(0); 2])), a2);
				v65 = orr_r(v43, v53);
				v66 = bic_r(v44, v65);
				v67 = any(&v66);
				if v67 {
					'b10: {
						v70 = cle_r(a3, splat(1u32 as u32));
						v71 = ceq_r(a5, splat(2u32 as u32));
						v73 = and_r(v70, v71);
						v74 = and_r(v66, v73);
						v75 = any(&v74);
						if v75 {
							v78 = i5333a261a3b94b12(cx, fp.wrapping_add(3584), v74, a1, a4);
							v84 = lda_u32_o(add64(a0, cat_w(add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 2]))), v74);
							v86 = bsl_w(v74, cat_w(v84, R([vdupq_n_u32(0); 2])), v64);
							v87 = orr_r(v65, v74);
							(v90, v91) = (v87, v86);
							break 'b10;
						} else {
							(v90, v91) = (v65, v64);
							break 'b10;
						}
					}
					v92 = bic_r(v66, v90);
					v93 = any(&v92);
					if v93 {
						'b15: {
							v95 = ceq_r(a3, splat(0u32 as u32));
							v96 = ceq_r(a5, splat(3u32 as u32));
							v98 = and_r(v95, v96);
							v99 = and_r(v92, v98);
							v100 = any(&v99);
							if v100 {
								v103 = add64(a1, splat64(8u64 as u64));
								v104 = lda_u64(v103, v99);
								v105 = add64(a1, splat64(40u64 as u64));
								v106 = lda_u64(v103, v99);
								v107 = i487e6d9eb86b0207(cx, fp.wrapping_add(2560), v99, v104, v105, v106, a4);
								v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 2])), v91);
								v110 = orr_r(v90, v99);
								(v113, v114) = (v110, v109);
								break 'b15;
							} else {
								(v113, v114) = (v90, v91);
								break 'b15;
							}
						}
						v115 = bic_r(v92, v113);
						v116 = any(&v115);
						if v116 {
							'b20: {
								v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
								v121 = and_r(v115, v120);
								v122 = any(&v121);
								if v122 {
									v125 = add64(a1, splat64(8u64 as u64));
									v126 = lda_u64(v125, v121);
									v127 = add64(a1, splat64(40u64 as u64));
									v128 = lda_u64(v125, v121);
									v129 = i7d1d6ba40840015e(cx, fp.wrapping_add(2560), v121, v126, v127, v128, a4);
									v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 2])), v114);
									v132 = orr_r(v113, v121);
									(v135, v136) = (v132, v131);
									break 'b20;
								} else {
									(v135, v136) = (v113, v114);
									break 'b20;
								}
							}
							v137 = bic_r(v115, v135);
							v138 = any(&v137);
							if v138 {
								'b25: {
									v140 = ceq_r(a3, splat(2u32 as u32));
									v141 = ceq_r(a3, splat(3u32 as u32));
									v144 = and_r(orr_r(v140, v141), v56);
									v145 = and_r(v137, v144);
									v146 = any(&v145);
									if v146 {
										v149 = add64(a1, splat64(8u64 as u64));
										v150 = lda_u64(v149, v145);
										v151 = add64(a1, splat64(40u64 as u64));
										v152 = lda_u64(v149, v145);
										v153 = i162d2c7e0974e5c0(cx, fp.wrapping_add(4096), v145, v150, v151, v152, a4);
										v155 = ceq_r(v153, splat(4294967295u32 as u32));
										v156 = bic_r(v145, v155);
										v157 = bsl_r(v156, v153, splat(4294967295u32 as u32));
										v159 = ceq_r(v157, splat(4294967295u32 as u32));
										v160 = bic_r(v145, v159);
										v161 = ((-1i64 as i32) as i64);
										v164 = bsl_w(v145, bsl_w(v160, cat_w(v157, R([vdupq_n_u32(0); 2])), splat64(v161 as u64)), v136);
										v165 = orr_r(v135, v145);
										(v168, v169) = (v165, v164);
										break 'b25;
									} else {
										(v168, v169) = (v135, v136);
										break 'b25;
									}
								}
								v170 = bic_r(v137, v168);
								v171 = any(&v170);
								if v171 {
									'b30: {
										v174 = and_r(v140, v71);
										v175 = and_r(v170, v174);
										v176 = any(&v175);
										if v176 {
											v179 = i5333a261a3b94b12(cx, fp.wrapping_add(3584), v175, a1, a4);
											v188 = lda_u32_o(add64(a0, cat_w(add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v179, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 2]))), v175);
											v190 = bsl_w(v175, cat_w(v188, R([vdupq_n_u32(0); 2])), v169);
											v191 = orr_r(v168, v175);
											(v194, v195) = (v191, v190);
											break 'b30;
										} else {
											(v194, v195) = (v168, v169);
											break 'b30;
										}
									}
									v196 = bic_r(v170, v194);
									v197 = any(&v196);
									if v197 {
										'b37: {
											v200 = and_r(v141, v96);
											v201 = and_r(v196, v200);
											v202 = any(&v201);
											if v202 {
												'b38: {
													v205 = add64(a1, splat64(8u64 as u64));
													v206 = lda_u64(v205, v201);
													v207 = add64(a1, splat64(40u64 as u64));
													v208 = lda_u64(v205, v201);
													v209 = i162d2c7e0974e5c0(cx, fp.wrapping_add(4096), v201, v206, v207, v208, a4);
													v211 = ceq_r(v209, splat(4294967295u32 as u32));
													v212 = bic_r(v201, v211);
													v213 = bsl_r(v212, v209, splat(4294967295u32 as u32));
													v215 = ceq_r(v213, splat(4294967295u32 as u32));
													v216 = bic_r(v201, v215);
													v217 = ((-1i64 as i32) as i64);
													v218 = any(&v216);
													if v218 {
														v226 = ie8ea7127cde58a16(cx, fp.wrapping_add(2560), v216, a1, v213, a4);
														v227 = bsl_w(v216, v226, splat64(v217 as u64));
														v230 = v227;
														break 'b38;
													} else {
														v230 = splat64(v217 as u64);
														break 'b38;
													}
												}
												v231 = bsl_w(v201, v230, v195);
												v232 = orr_r(v194, v201);
												(v221, v222) = (v232, v231);
												break 'b37;
											} else {
												(v221, v222) = (v194, v195);
												break 'b37;
											}
										}
										v223 = bic_r(v196, v221);
										v224 = any(&v223);
										if v224 {
											'b43: {
												v236 = and_r(ceq_r(a3, splat(4u32 as u32)), v71);
												v237 = and_r(v223, v236);
												v238 = any(&v237);
												if v238 {
													v241 = lda_u64(v54, v237);
													v246 = lda_u32_o(add64(v241, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v237);
													v248 = bsl_w(v237, cat_w(v246, R([vdupq_n_u32(0); 2])), v222);
													v249 = orr_r(v221, v237);
													(v252, v253) = (v249, v248);
													break 'b43;
												} else {
													(v252, v253) = (v221, v222);
													break 'b43;
												}
											}
											v254 = bic_r(v223, v252);
											v255 = any(&v254);
											if v255 {
												'b50: {
													v259 = and_r(ceq_r(a3, splat(5u32 as u32)), v71);
													v260 = and_r(v254, v259);
													v261 = any(&v260);
													if v261 {
														v264 = fla((fp as u64).wrapping_add(1536), 4);
														v295 = (fp as u64).wrapping_add(1536);
														{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v260, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v260, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
														v266 = i65b30f1c6f728c38(cx, fp.wrapping_add(2560), v260, a1, a4, v295);
														v267 = v266;
														v268 = and_r(v260, v267);
														v269 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
														v270 = bsl_w(v268, v269, v253);
														v271 = orr_r(v252, v268);
														v272 = bic_r(v260, v271);
														v273 = any(&v272);
														if v273 {
															v282 = lda_u64(v54, v272);
															v289 = lda_u32_o(add64(v282, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v272);
															v291 = bsl_w(v272, cat_w(v289, R([vdupq_n_u32(0); 2])), v270);
															v292 = orr_r(v271, v272);
															(v276, v277) = (v292, v291);
															break 'b50;
														} else {
															(v276, v277) = (v271, v270);
															break 'b50;
														}
													} else {
														(v276, v277) = (v252, v253);
														break 'b50;
													}
												}
												v278 = bic_r(v254, v276);
												v280 = bsl_w(v278, cat_w(a4, R([vdupq_n_u32(0); 2])), v277);
												v49 = v280;
												break 'b5;
											} else {
												v49 = v253;
												break 'b5;
											}
										} else {
											v49 = v222;
											break 'b5;
										}
									} else {
										v49 = v195;
										break 'b5;
									}
								} else {
									v49 = v169;
									break 'b5;
								}
							} else {
								v49 = v136;
								break 'b5;
							}
						} else {
							v49 = v114;
							break 'b5;
						}
					} else {
						v49 = v91;
						break 'b5;
					}
				} else {
					v49 = v64;
					break 'b5;
				}
			} else {
				v49 = a2;
				break 'b5;
			}
		} else {
			v47 = ibcf8b2de95ed084f(cx, fp.wrapping_add(0), v2, v30, v34, a2, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic9ab32c1c7ff8aa6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v155: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v165: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v166: u64;
	let mut v145: u32;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v140 = (((((v137 as u64)) as u64)).count_ones() as u64);
				v142 = v90.wrapping_add(((v140 as u32)));
				v143 = any(&v5);
				if v143 {
					v145 = v89.wrapping_add(8u32);
					if v143 {
						if ((v145 < v81)) {
							(v89, v90) = (v145, v142);
							continue 'l15;
						} else {
							v94 = v142;
							break 'b16;
						}
					} else {
						v94 = v142;
						break 'b16;
					}
				} else {
					v94 = v142;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v155 = v106;
			break 'b22;
		} else {
			v155 = v42;
			break 'b22;
		}
	}
	'b28: {
		v156 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v155, 2u32);
		v158 = v83.wrapping_add(((v156 as u32)));
		v160 = v158.wrapping_add(v94.wrapping_mul(v103));
		if ((v160 < v42)) {
			v165 = v160;
			break 'b28;
		} else {
			v165 = v42;
			break 'b28;
		}
	}
	'b35: {
		v166 = ice07057a28c3e1de(cx, fp.wrapping_add(9216), v5, a0, v29, v165, 8u32);
		if ((v103 >= 8u32)) {
			v169 = (!0u64);
			v176 = v169;
			break 'b35;
		} else {
			v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v176 = v174;
			break 'b35;
		}
	}
	return ((v166 & v176));
}

/// `wv_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic9ddc5ce83cd30f5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v58: u32;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v2);
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lda_u32_o(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, 0u32, v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(splat(v35 as u32), a2);
					v42 = and_r(v39, clt_r(splat(v35 as u32), v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v58 = v35.wrapping_add(1u32);
							(v34, v35, v36) = (v43, v58, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i5527a98cc14bed51(cx, fp.wrapping_add(0), v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica2b5cc3eef04ca6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i3453afe4e46fe144(cx, fp.wrapping_add(1024), v1, a0, v12);
	return v13;
}

/// `plan_lines_fold_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica2fe028ceee30e1(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v8: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v8);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v46)) {
									v79 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica485ad8cc61fdaf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> u32 {
	let mut v0: R<2>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u32;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = ice07057a28c3e1de(cx, fp.wrapping_add(5120), v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v18)).wrapping_add(a4), 1u32);
		v23 = (v22 as u32);
		if ((v23 != 255u32)) {
			v29 = v23;
			break 'b3;
		} else {
			v27 = i26812921695202d3(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a6, a7);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ica4edfbfc5581e9f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v26: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v9 = (v8 == 4294967295u32);
		if v9 {
			v13 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b8: {
				if v9 {
					v26 = 0u32;
					break 'b8;
				} else {
					v19 = (fp as u64).wrapping_add(13568);
					i103490caf0103824(cx, fp.wrapping_add(16896), v0, a0, v8);
					v21 = (fp as u64).wrapping_add(25600);
					core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 80);
					v24 = (((v19.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v26 = v24;
					break 'b8;
				}
			}
			v27 = cge_r(a1, splat(v26 as u32));
			v13 = v27;
			break 'b3;
		}
	}
	'b9: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v29 = i39c3922cbd18c70b(cx, fp.wrapping_add(7680), v15, a0, v8, a1);
			v31 = bsl_r(v15, ceq_r(v29, R([vdupq_n_u32(0); 2])), v13);
			v34 = v31;
			break 'b9;
		} else {
			v34 = v13;
			break 'b9;
		}
	}
	v35 = v34;
	v36 = and_r(v0, v35);
	v37 = bic_r(v0, v36);
	return bsl_r(v37, a1, splat(4294967295u32 as u32));
}

/// `live_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icaba211f464d76e2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v16: R<2>;
	let mut v35: R<4>;
	let mut v39: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b9: {
						v25 = fla((fp as u64).wrapping_add(7680), 80);
						v26 = fla((fp as u64).wrapping_add(10240), 80);
						v27 = (l64(a0)[first(&v21) & 7] as u64);
						v29 = eq64(a0, splat64(v27 as u64));
						v30 = bic_r(v21, v29);
						v31 = any(&v30);
						if v31 {
							i6c2bb3ea4d06efc4(cx, fp.wrapping_add(13824), v21, a0, v10);
							v35 = fla((fp as u64).wrapping_add(22528), 80);
							cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22528), &v21, 80);
							break 'b9;
						} else {
							i7f2369e7e182d623(cx, fp.wrapping_add(13824), v21, v27, v10);
							v39 = fla((fp as u64).wrapping_add(22528), 80);
							cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22528), &v21, 80);
							break 'b9;
						}
					}
					'b12: {
						cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v21, 80);
						v44 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v45 = bsl_r(v21, v44, v11);
						v46 = i102dd1861f650e87(cx, fp.wrapping_add(13824), v21, a0, v25, a2);
						v47 = cne_r(v46, splat(4294967295u32 as u32));
						v48 = v47;
						v49 = and_r(v21, v48);
						v50 = any(&v49);
						if v50 {
							v52 = i58cdbe007fa95b80(cx, fp.wrapping_add(13824), v49, a0, splat(a1 as u32), v46);
							v53 = bsl_r(v49, v52, v47);
							v56 = v53;
							break 'b12;
						} else {
							v56 = v47;
							break 'b12;
						}
					}
					v57 = v56;
					v58 = and_r(v21, v57);
					v59 = bsl_r(v58, v46, v12);
					v60 = orr_r(v13, v58);
					v61 = bic_r(v21, v60);
					v62 = bsl_r(v61, v45, v10);
					(v9, v10, v11, v12, v13) = (v61, v62, v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icabcc59144930e4a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	idc242e0c410063d1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icacba695d022b512(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v31: R<2>;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: u64;
	let mut v147: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v174: u32;
	let mut v198: R<2>;
	let mut v219: u32;
	let mut v190: u32;
	let mut v194: u32;
	let mut v195: bool;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v221: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v207: bool;
	let mut v208: R<2>;
	let mut v211: u32;
	let mut v238: u32;
	let mut v243: u32;
	let mut v247: u32;
	let mut v248: bool;
	let mut v264: u32;
	let mut v251: u32;
	let mut v266: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: bool;
	let mut v256: u32;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v351: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v353: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v293: bool;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v373: u32;
	let mut v391: R<2>;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v403: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v414: u32;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v304: u64;
	let mut v305: u32;
	let mut v383: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v447: bool;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v310: u32;
	let mut v311: bool;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v449: bool;
	let mut v601: R<2>;
	let mut v602: u32;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v316: u32;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v577: u32;
	let mut v620: u32;
	let mut v623: u32;
	let mut v627: u32;
	let mut v631: u32;
	let mut v1001: u64;
	let mut v1002: R<2>;
	let mut v1029: u64;
	let mut v1034: u64;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v452: R<2>;
	let mut v453: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v669: R<2>;
	let mut v670: R<4>;
	let mut v671: R<2>;
	let mut v672: R<4>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v687: bool;
	let mut v326: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v468: u32;
	let mut v469: u32;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v689: bool;
	let mut v1053: u64;
	let mut v1055: u32;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v993: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v493: bool;
	let mut v692: R<2>;
	let mut v693: u32;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v706: u32;
	let mut v711: u32;
	let mut v715: u32;
	let mut v716: u32;
	let mut v717: u32;
	let mut v343: u32;
	let mut v569: u32;
	let mut v499: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v514: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v744: bool;
	let mut v548: u32;
	let mut v552: u32;
	let mut v553: bool;
	let mut v556: R<2>;
	let mut v519: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v748: u64;
	let mut v749: u32;
	let mut v752: R<2>;
	let mut v753: u32;
	let mut v754: R<2>;
	let mut v566: R<2>;
	let mut v563: bool;
	let mut v564: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v524: R<2>;
	let mut v985: u32;
	let mut v755: bool;
	let mut v567: R<2>;
	let mut v529: R<2>;
	let mut v783: bool;
	let mut v757: R<2>;
	let mut v534: R<2>;
	let mut v787: R<2>;
	let mut v790: R<2>;
	let mut v758: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v772: u64;
	let mut v773: u32;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v779: u32;
	let mut v781: R<2>;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v818: R<2>;
	let mut v820: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v839: R<2>;
	let mut v841: R<2>;
	let mut v846: bool;
	let mut v803: u32;
	let mut v810: R<2>;
	let mut v951: R<2>;
	let mut v851: u32;
	let mut v852: u32;
	let mut v853: bool;
	let mut v856: R<2>;
	let mut v807: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v939: R<2>;
	let mut v940: u32;
	let mut v866: R<2>;
	let mut v863: bool;
	let mut v864: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v814: u32;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v949: R<2>;
	let mut v867: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v878: R<2>;
	let mut v959: u32;
	let mut v879: bool;
	let mut v967: R<2>;
	let mut v969: R<4>;
	let mut v970: R<2>;
	let mut v980: bool;
	let mut v884: R<2>;
	let mut v886: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v924: R<2>;
	let mut v926: R<2>;
	let mut v932: R<2>;
	let mut v934: R<2>;
	v31 = k;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (fp as u64).wrapping_add(7936);
	v94 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(47616), v31);
	v96 = (fp as u64).wrapping_add(64512);
	core::ptr::copy((v96 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	core::ptr::copy((v94 as u64) as *const u8, (v93 as u64) as *mut u8, 176);
	v99 = ic2c17aa8155b9af3(cx, fp.wrapping_add(47616), v31, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v103 = ib9bd12cf59c960a7(cx, fp.wrapping_add(47616), v31, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v119 = v118.wrapping_add(360u64);
			v120 = (((v119 as u64)) as *const u32).read_unaligned();
			v121 = (v120 != 0u32);
			if v121 {
				v128 = v121;
				break 'b5;
			} else {
				v125 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v126 = (v125 != 0u32);
				v128 = v126;
				break 'b5;
			}
		}
		if v128 {
			return ;
		} else {
			v133 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v138 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v140 = cge_r(v133, splat(v138 as u32));
			v141 = and_r(v31, v140);
			v142 = bic_r(v31, v141);
			v143 = any(&v142);
			if v143 {
				'b14: {
					v145 = (fp as u64).wrapping_add(26880);
					i102fc6711a2d6a7c(cx, fp.wrapping_add(47616), v142, v93, v110);
					v147 = (fp as u64).wrapping_add(62464);
					core::ptr::copy((v147 as u64) as *const u8, (v145 as u64) as *mut u8, 216);
					v150 = (((v145.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v152 = (((v107.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v153 = if4efe24dd03617c6(cx, fp.wrapping_add(47616), v142, v93, v152);
					v154 = i97ff22b2ae30e519(cx, fp.wrapping_add(47616), v142, v93, v110);
					v156 = (((v153.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v157 = v153.wrapping_add(536u64);
					v158 = (((v157 as u64)) as *const u32).read_unaligned();
					if v143 {
						if ((0u32 < v154)) {
							v161 = 0u32;
							'l15: loop {
								'b25: {
									v163 = 2560u32.wrapping_add(24u32.wrapping_mul(v161));
									v166 = (((v153.wrapping_add(((v163 as u64))) as u64)) as *const u32).read_unaligned();
									v170 = (((v153.wrapping_add(((v163.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v174 = (((v153.wrapping_add(((v163.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v174 == 0u32)) {
										if ((v170 > 0u32)) {
											v190 = (((v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v166)) as u64))) as u64)) as *const u32).read_unaligned();
											v194 = (((v153.wrapping_add(((v190.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v195 = (v194 != 0u32);
											if v195 {
												v207 = i1b29bb8c80bf4452(cx, fp.wrapping_add(47616), v142, v153, v190);
												v208 = bsl_r(v142, splat(if v207 { u32::MAX } else { 0 }), splat(if v195 { u32::MAX } else { 0 }));
												v198 = v208;
												break 'b25;
											} else {
												v198 = splat(if v195 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v198 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v198 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v201 = v153.wrapping_add(((v163.wrapping_add(8u32) as u64)));
								v202 = v198;
								v203 = bic_r(v142, v202);
								(((v201 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v203, splat(0u32 as u32), splat(1u32 as u32)))[last(&v142)] as u32));
								if v143 {
									v211 = v161.wrapping_add(1u32);
									if v143 {
										if ((v211 < v154)) {
											v161 = v211;
											continue 'l15;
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
					} else {
						break 'b14;
					}
				}
				'b22: {
					if v143 {
						if ((0u32 < v154)) {
							v219 = 0u32;
							'l26: loop {
								'b42: {
									v221 = 2560u32.wrapping_add(24u32.wrapping_mul(v219));
									v224 = v153.wrapping_add(((v221.wrapping_add(8u32) as u64)));
									v225 = (((v224 as u64)) as *const u32).read_unaligned();
									if ((((v225 & 1u32)) != 0u32)) {
										v238 = (((v153.wrapping_add(((v221 as u64))) as u64)) as *const u32).read_unaligned();
										v243 = (((v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v238)) as u64))) as u64)) as *const u32).read_unaligned();
										v247 = (((v153.wrapping_add(((v243.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v248 = i0aedd1bc37e30457(cx, fp.wrapping_add(49664), v142, v153, v154, v156, v247, v247);
										if v248 {
											v251 = (((v224 as u64)) as *const u32).read_unaligned();
											(((v224 as u64)) as *mut u32).write_unaligned(((v251 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v143 {
									v256 = v219.wrapping_add(1u32);
									if v143 {
										if ((v256 < v154)) {
											v219 = v256;
											continue 'l26;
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
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v143 {
						if ((0u32 < v154)) {
							v264 = 0u32;
							'l43: loop {
								'b57: {
									v266 = 2560u32.wrapping_add(24u32.wrapping_mul(v264));
									v269 = v153.wrapping_add(((v266.wrapping_add(12u32) as u64)));
									v270 = (((v269 as u64)) as *const u32).read_unaligned();
									v271 = (v270 == 0u32);
									if v271 {
										v283 = (((v153.wrapping_add(((v266.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v285 = bsl_r(v142, splat(if ((v283 > 0u32)) { u32::MAX } else { 0 }), splat(if v271 { u32::MAX } else { 0 }));
										v288 = v285;
										break 'b57;
									} else {
										v288 = splat(if v271 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v289 = v288;
									v290 = and_r(v142, v289);
									v291 = any(&v290);
									if v291 {
										v293 = i56c06231f8774461(cx, fp.wrapping_add(47616), v290, v153, v154, v156, v264);
										v294 = bsl_r(v290, splat(if v293 { u32::MAX } else { 0 }), v288);
										v297 = v294;
										break 'b70;
									} else {
										v297 = v288;
										break 'b70;
									}
								}
								'b85: {
									v298 = v297;
									v299 = and_r(v142, v298);
									v300 = any(&v299);
									if v300 {
										v304 = v153.wrapping_add(((v266.wrapping_add(8u32) as u64)));
										v305 = (((v304 as u64)) as *const u32).read_unaligned();
										(((v304 as u64)) as *mut u32).write_unaligned(((v305 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v310 = (((v269 as u64)) as *const u32).read_unaligned();
									v311 = (v310 == 0u32);
									if v311 {
										v316 = (((v153.wrapping_add(((v266.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = bsl_r(v142, splat(if ((v316 > 0u32)) { u32::MAX } else { 0 }), splat(if v311 { u32::MAX } else { 0 }));
										v321 = v318;
										break 'b105;
									} else {
										v321 = splat(if v311 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v322 = v321;
									v323 = and_r(v142, v322);
									v324 = any(&v323);
									if v324 {
										v326 = ia22e48046fde28c1(cx, fp.wrapping_add(47616), v323, v153, v154, v156, v264);
										v327 = bsl_r(v323, splat(if v326 { u32::MAX } else { 0 }), v321);
										v330 = v327;
										break 'b123;
									} else {
										v330 = v321;
										break 'b123;
									}
								}
								'b141: {
									v331 = v330;
									v332 = and_r(v142, v331);
									v333 = any(&v332);
									if v333 {
										v337 = v153.wrapping_add(((v266.wrapping_add(8u32) as u64)));
										v338 = (((v337 as u64)) as *const u32).read_unaligned();
										(((v337 as u64)) as *mut u32).write_unaligned(((v338 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v143 {
									v343 = v264.wrapping_add(1u32);
									if v143 {
										if ((v343 < v154)) {
											v264 = v343;
											continue 'l43;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v143 {
						if ((0u32 < v154)) {
							v351 = 0u32;
							'l58: loop {
								'b71: {
									v353 = 2560u32.wrapping_add(24u32.wrapping_mul(v351));
									v356 = v153.wrapping_add(((v353.wrapping_add(8u32) as u64)));
									v357 = (((v356 as u64)) as *const u32).read_unaligned();
									if ((((v357 & 8u32)) != 0u32)) {
										(((v153.wrapping_add(((v353.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v373 = (((v356 as u64)) as *const u32).read_unaligned();
										if ((((v373 & 16u32)) != 0u32)) {
											(((v153.wrapping_add(((v353.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v143 {
									v383 = v351.wrapping_add(1u32);
									if v143 {
										if ((v383 < v154)) {
											v351 = v383;
											continue 'l58;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b69: {
					if v143 {
						if ((0u32 < v154)) {
							(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401) = (v142, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v403 = 2560u32.wrapping_add(24u32.wrapping_mul(v392));
									v406 = (((base_on(&v391, (v153.wrapping_add(((v403 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v410 = (((base_on(&v391, (v153.wrapping_add(((v403.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v414 = (((base_on(&v391, (v153.wrapping_add(((v403.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v414 != 0u32)) {
										(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
										break 'b88;
									} else {
										v447 = any(&v391);
										if v447 {
											v449 = id2547a0caa978baa(cx, fp.wrapping_add(47616), v391, v153, v154, v156, v392);
											if v447 {
												if ((0u32 < v410)) {
													(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v391, 0u32, v393, v394, v395, v396, v397, v398, v399, v400, v401);
													'l118: loop {
														'b142: {
															'b136: {
																v468 = (((base_on(&v452, (v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v406.wrapping_add(v453))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v469 = i29570e5f5e70ae7a(cx, fp.wrapping_add(47616), v452, v153, v468);
																if v449 {
																	if ((v469 == 3u32)) {
																		(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v454, v455, v456, v457, v458, v459, v460, v461, v462);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v493 = any(&v452);
															if v493 {
																'b160: {
																	if ((v469 == 0u32)) {
																		v499 = bsl_r(v452, add_r(v454, splat(1u32 as u32)), v454);
																		(v503, v504, v505, v506, v507, v508, v509, v510) = (v499, v455, v456, v457, v458, v459, v460, v461);
																		break 'b160;
																	} else {
																		if ((v469 == 1u32)) {
																			v514 = bsl_r(v452, add_r(v455, splat(1u32 as u32)), v455);
																			(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v514, v456, v457, v458, v459, v460, v461);
																			break 'b160;
																		} else {
																			if ((v469 == 2u32)) {
																				v519 = bsl_r(v452, add_r(v456, splat(1u32 as u32)), v456);
																				(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v519, v457, v458, v459, v460, v461);
																				break 'b160;
																			} else {
																				if ((v469 == 3u32)) {
																					v524 = bsl_r(v452, add_r(v457, splat(1u32 as u32)), v457);
																					(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v524, v458, v459, v460, v461);
																					break 'b160;
																				} else {
																					if ((v469 == 4u32)) {
																						v529 = bsl_r(v452, add_r(v458, splat(1u32 as u32)), v458);
																						(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v529, v459, v460, v461);
																						break 'b160;
																					} else {
																						if ((v469 == 5u32)) {
																							v534 = bsl_r(v452, add_r(v459, splat(1u32 as u32)), v459);
																							(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v534, v460, v461);
																							break 'b160;
																						} else {
																							if ((v469 == 6u32)) {
																								v539 = bsl_r(v452, add_r(v460, splat(1u32 as u32)), v460);
																								(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v459, v539, v461);
																								break 'b160;
																							} else {
																								v542 = bsl_r(v452, add_r(v461, splat(1u32 as u32)), v461);
																								(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v459, v460, v542);
																								break 'b160;
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v511 = (v469 == 2u32);
																	if v511 {
																		'b185: {
																			v548 = (((v153.wrapping_add(((v468.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v552 = (((v153.wrapping_add(((v468.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v553 = (v548 == v552);
																			if v553 {
																				v566 = splat(if v553 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v563 = i0aedd1bc37e30457(cx, fp.wrapping_add(49664), v452, v153, v154, v156, v548, v552);
																				v564 = bsl_r(v452, splat(if v563 { u32::MAX } else { 0 }), splat(if v553 { u32::MAX } else { 0 }));
																				v566 = v564;
																				break 'b185;
																			}
																		}
																		v567 = bsl_r(v452, v566, splat(if v511 { u32::MAX } else { 0 }));
																		v556 = v567;
																		break 'b179;
																	} else {
																		v556 = splat(if v511 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v557 = v556;
																v558 = and_r(v452, v557);
																v560 = bsl_r(v558, add_r(v462, splat(1u32 as u32)), v462);
																(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v503, v504, v505, v506, v507, v508, v509, v510, v560);
																break 'b142;
															} else {
																(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v454, v455, v456, v457, v458, v459, v460, v461, v462);
																break 'b142;
															}
														}
														v485 = bic_r(v452, v141);
														v486 = any(&v485);
														if v486 {
															v569 = v453.wrapping_add(1u32);
															if v486 {
																if ((v569 < v410)) {
																	(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v485, v569, v476, v477, v478, v479, v480, v481, v482, v483, v484);
																	continue 'l118;
																} else {
																	(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
																	break 'b88;
																}
															} else {
																(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
																break 'b88;
															}
														} else {
															(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
															break 'b88;
														}
													}
												} else {
													(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
													break 'b88;
												}
											} else {
												(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
												break 'b88;
											}
										} else {
											(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
											break 'b88;
										}
									}
								}
								v443 = bic_r(v391, v141);
								v444 = any(&v443);
								if v444 {
									v577 = v392.wrapping_add(1u32);
									if v444 {
										if ((v577 < v154)) {
											(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401) = (v443, v577, v434, v435, v436, v437, v438, v439, v440, v441, v442);
											continue 'l74;
										} else {
											(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
											break 'b69;
										}
									} else {
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
										break 'b69;
									}
								} else {
									(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
									break 'b69;
								}
							}
						} else {
							(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v426 = bic_r(v142, v141);
				v427 = any(&v426);
				if v427 {
					'b93: {
						v586 = add_r(splat(v158 as u32), mul_r(splat(4u32 as u32), v417));
						v588 = add_r(v586, mul_r(splat(4u32 as u32), v418));
						v590 = add_r(v588, mul_r(splat(4u32 as u32), v419));
						v592 = add_r(v590, mul_r(splat(4u32 as u32), v420));
						v594 = add_r(v592, mul_r(splat(4u32 as u32), v421));
						v596 = add_r(v594, mul_r(splat(4u32 as u32), v422));
						v598 = add_r(v596, mul_r(splat(4u32 as u32), v423));
						if v427 {
							if ((0u32 < v154)) {
								(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618) = (v426, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v424, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v620 = 2560u32.wrapping_add(24u32.wrapping_mul(v602));
										v623 = (((base_on(&v601, (v153.wrapping_add(((v620 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v627 = (((base_on(&v601, (v153.wrapping_add(((v620.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v631 = (((base_on(&v601, (v153.wrapping_add(((v620.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v631 != 0u32)) {
											v669 = bsl_r(v601, add_r(v603, splat(1u32 as u32)), v603);
											v670 = i901a19da726b1650(cx, fp.wrapping_add(47616), v601, v93, v150, v602, 0u32);
											v671 = lo::<2, 4>(v670);
											v672 = i901a19da726b1650(cx, fp.wrapping_add(47616), v601, v93, v150, v602, 1u32);
											v673 = lo::<2, 4>(v672);
											v674 = ceq_r(v604, splat(0u32 as u32));
											v676 = orr_r(v674, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v671.0[r]), vreinterpretq_s32_u32(v605.0[r])))));
											v677 = ceq_r(v671, v605);
											v681 = orr_r(v676, and_r(v677, clt_r(v673, v606)));
											v682 = and_r(v601, v681);
											v683 = bsl_r(v682, v671, v605);
											v684 = bsl_r(v682, v673, v606);
											v685 = bsl_r(v682, splat(v631 as u32), v604);
											(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v669, v685, v683, v684, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
											break 'b119;
										} else {
											v687 = any(&v601);
											if v687 {
												v689 = id2547a0caa978baa(cx, fp.wrapping_add(47616), v601, v153, v154, v156, v602);
												if v687 {
													if ((0u32 < v627)) {
														(v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705) = (v601, 0u32, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
														'l147: loop {
															'b174: {
																'b165: {
																	v706 = v623.wrapping_add(v693);
																	v711 = (((base_on(&v692, (v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v706)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v715 = (((base_on(&v692, (v153.wrapping_add(((v711.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v716 = v711.wrapping_add(48u32);
																	v717 = i29570e5f5e70ae7a(cx, fp.wrapping_add(47616), v692, v153, v711);
																	if v689 {
																		if ((v717 == 3u32)) {
																			(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v744 = any(&v692);
																if v744 {
																	v748 = v153.wrapping_add(((v711.wrapping_add(8u32) as u64)));
																	v749 = (((v748 as u64)) as *const u32).read_unaligned();
																	(v752, v753, v754) = (v692, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b198: {
																			v755 = any(&v752);
																			if v755 {
																				'b201: {
																					v783 = (v753 < 8u32);
																					if v783 {
																						v787 = bsl_r(v752, ceq_r(v754, splat(4294967295u32 as u32)), splat(if v783 { u32::MAX } else { 0 }));
																						v790 = v787;
																						break 'b201;
																					} else {
																						v790 = splat(if v783 { u32::MAX } else { 0 });
																						break 'b201;
																					}
																				}
																				v791 = v790;
																				v792 = and_r(v752, v791);
																				v793 = any(&v792);
																				if v793 {
																					'b217: {
																						if ((v749 != 0u32)) {
																							v803 = (((v153.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v753))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v803 == v749)) {
																								v807 = bsl_r(v792, splat(v753 as u32), v754);
																								v810 = v807;
																								break 'b217;
																							} else {
																								v810 = v754;
																								break 'b217;
																							}
																						} else {
																							v810 = v754;
																							break 'b217;
																						}
																					}
																					v811 = bic_r(v792, v141);
																					v812 = any(&v811);
																					if v812 {
																						v814 = v753.wrapping_add(1u32);
																						(v752, v753, v754) = (v811, v814, v810);
																						continue 'l184;
																					} else {
																						v757 = v810;
																						break 'b198;
																					}
																				} else {
																					v757 = v754;
																					break 'b198;
																				}
																			} else {
																				v757 = v754;
																				break 'b198;
																			}
																		}
																		'b206: {
																			v758 = bic_r(v692, v141);
																			if any(&v758) { (((v153.wrapping_add(((v711.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v757)[last(&v758)] as u32)); }
																			v763 = ceq_r(v757, splat(4294967295u32 as u32));
																			v764 = (v717 == 0u32);
																			v766 = and_r(v763, splat(if v764 { u32::MAX } else { 0 }));
																			v767 = and_r(v758, v766);
																			v769 = bsl_r(v767, add_r(v694, splat(1u32 as u32)), v694);
																			v772 = v153.wrapping_add(((v711.wrapping_add(28u32) as u64)));
																			v773 = (((base_on(&v758, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																			v775 = cgt_r(splat(v773 as u32), v695);
																			v776 = and_r(v758, v775);
																			v777 = (((base_on(&v776, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																			v778 = bsl_r(v776, splat(v777 as u32), v695);
																			v779 = i59ea1f512f47d581(cx, fp.wrapping_add(47616), v758, v153, v711);
																			v781 = bsl_r(v758, add_r(v696, splat(v779 as u32)), v696);
																			if v764 {
																				v818 = bsl_r(v758, add_r(v697, splat(1u32 as u32)), v697);
																				v820 = add_r(splat(v158 as u32), mul_r(splat(4u32 as u32), v697));
																				{ let i = words2(v820); stj_u32(v758, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v818, v698, v699, v700, v701, v702, v703, v704, v705);
																				break 'b206;
																			} else {
																				if ((v717 == 1u32)) {
																					v839 = bsl_r(v758, add_r(v698, splat(1u32 as u32)), v698);
																					v841 = add_r(v586, mul_r(splat(4u32 as u32), v698));
																					{ let i = words2(v841); stj_u32(v758, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v839, v699, v700, v701, v702, v703, v704, v705);
																					break 'b206;
																				} else {
																					'b223: {
																						v846 = (v717 == 2u32);
																						if v846 {
																							'b229: {
																								v851 = (((base_on(&v758, (v153.wrapping_add(((v716.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v852 = (((base_on(&v758, (v748 as u64)) as u64)) as *const u32).read_unaligned();
																								v853 = (v851 == v852);
																								if v853 {
																									v866 = splat(if v853 { u32::MAX } else { 0 });
																									break 'b229;
																								} else {
																									v863 = i0aedd1bc37e30457(cx, fp.wrapping_add(49664), v758, v153, v154, v156, v851, v852);
																									v864 = bsl_r(v758, splat(if v863 { u32::MAX } else { 0 }), splat(if v853 { u32::MAX } else { 0 }));
																									v866 = v864;
																									break 'b229;
																								}
																							}
																							v867 = bsl_r(v758, v866, splat(if v846 { u32::MAX } else { 0 }));
																							v856 = v867;
																							break 'b223;
																						} else {
																							v856 = splat(if v846 { u32::MAX } else { 0 });
																							break 'b223;
																						}
																					}
																					'b237: {
																						v857 = v856;
																						v858 = and_r(v758, v857);
																						v859 = bic_r(v758, v857);
																						v860 = any(&v858);
																						if v860 {
																							v870 = bsl_r(v858, add_r(v699, splat(1u32 as u32)), v699);
																							v872 = add_r(v588, mul_r(splat(4u32 as u32), v699));
																							{ let i = words2(v872); stj_u32(v858, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v878 = v870;
																							break 'b237;
																						} else {
																							v878 = v699;
																							break 'b237;
																						}
																					}
																					v879 = any(&v859);
																					if v879 {
																						if v846 {
																							v884 = bsl_r(v859, add_r(v700, splat(1u32 as u32)), v700);
																							v886 = add_r(v588, mul_r(splat(4u32 as u32), v700));
																							{ let i = words2(v886); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v884, v701, v702, v703, v704, v705);
																							break 'b206;
																						} else {
																							if ((v717 == 3u32)) {
																								v894 = bsl_r(v859, add_r(v701, splat(1u32 as u32)), v701);
																								v896 = add_r(v590, mul_r(splat(4u32 as u32), v701));
																								{ let i = words2(v896); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v894, v702, v703, v704, v705);
																								break 'b206;
																							} else {
																								if ((v717 == 4u32)) {
																									v904 = bsl_r(v859, add_r(v702, splat(1u32 as u32)), v702);
																									v906 = add_r(v592, mul_r(splat(4u32 as u32), v702));
																									{ let i = words2(v906); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v904, v703, v704, v705);
																									break 'b206;
																								} else {
																									if ((v717 == 5u32)) {
																										v914 = bsl_r(v859, add_r(v703, splat(1u32 as u32)), v703);
																										v916 = add_r(v594, mul_r(splat(4u32 as u32), v703));
																										{ let i = words2(v916); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v914, v704, v705);
																										break 'b206;
																									} else {
																										if ((v717 == 6u32)) {
																											v924 = bsl_r(v859, add_r(v704, splat(1u32 as u32)), v704);
																											v926 = add_r(v596, mul_r(splat(4u32 as u32), v704));
																											{ let i = words2(v926); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v924, v705);
																											break 'b206;
																										} else {
																											v932 = bsl_r(v859, add_r(v705, splat(1u32 as u32)), v705);
																											v934 = add_r(v598, mul_r(splat(4u32 as u32), v705));
																											{ let i = words2(v934); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v704, v932);
																											break 'b206;
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v704, v705);
																						break 'b206;
																					}
																				}
																			}
																		}
																		'b220: {
																			v836 = any(&v758);
																			if v836 {
																				if ((0u32 < v715)) {
																					(v939, v940) = (splat(v716 as u32), 0u32);
																					'l226: loop {
																						v941 = add_r(v939, splat(8u32 as u32));
																						v944 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v758, v941), 1);
																						v949 = bsl_r(v758, add_r(v939, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v944)))), v939);
																						if v836 {
																							v959 = v940.wrapping_add(1u32);
																							if v836 {
																								if ((v959 < v715)) {
																									(v939, v940) = (v949, v959);
																									continue 'l226;
																								} else {
																									v951 = v949;
																									break 'b220;
																								}
																							} else {
																								v951 = v949;
																								break 'b220;
																							}
																						} else {
																							v951 = v949;
																							break 'b220;
																						}
																					}
																				} else {
																					v951 = splat(v716 as u32);
																					break 'b220;
																				}
																			} else {
																				v951 = splat(v716 as u32);
																				break 'b220;
																			}
																		}
																		'b240: {
																			'b236: {
																				if ((v717 < 4u32)) {
																					if v689 {
																						break 'b240;
																					} else {
																						break 'b236;
																					}
																				} else {
																					break 'b236;
																				}
																			}
																			if ((v717 >= 4u32)) {
																				v980 = ide903a289dca9d9c(cx, fp.wrapping_add(47616), v758, v153, v711);
																				if v980 {
																					break 'b240;
																				} else {
																					(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																					break 'b174;
																				}
																			} else {
																				(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																				break 'b174;
																			}
																		}
																		v967 = add_r(v951, splat(12u32 as u32));
																		v969 = add64(splat64(v153 as u64), cat_w(v967, R([vdupq_n_u32(0); 2])));
																		v970 = ld_u32(base_on(&v758, 0u64.wrapping_add((v153 as u64))), ix_on(v758, v967), 1);
																		{ let i = words2(v967); stj_u32(v758, orr_r(v970, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																		break 'b174;
																	}
																} else {
																	(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705);
																	break 'b174;
																}
															}
															v736 = bic_r(v692, v141);
															v737 = any(&v736);
															if v737 {
																v985 = v693.wrapping_add(1u32);
																if v737 {
																	if ((v985 < v627)) {
																		(v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705) = (v736, v985, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																		continue 'l147;
																	} else {
																		(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																		break 'b119;
																	}
																} else {
																	(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																	break 'b119;
																}
															} else {
																(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																break 'b119;
															}
														}
													} else {
														(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
														break 'b119;
													}
												} else {
													(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
													break 'b119;
												}
											} else {
												(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
												break 'b119;
											}
										}
									}
									v665 = bic_r(v601, v141);
									v666 = any(&v665);
									if v666 {
										v993 = v602.wrapping_add(1u32);
										if v666 {
											if ((v993 < v154)) {
												(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618) = (v665, v993, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664);
												continue 'l102;
											} else {
												(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
												break 'b93;
											}
										} else {
											(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
											break 'b93;
										}
									} else {
										(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
										break 'b93;
									}
								}
							} else {
								(v634, v635, v636, v637, v638, v639, v640) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v634, v635, v636, v637, v638, v639, v640) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v641 = bic_r(v426, v141);
					v642 = any(&v641);
					if v642 {
						'b122: {
							v1001 = v153.wrapping_add(508u64);
							v1002 = ide4f96bbe0722099(cx, fp.wrapping_add(47616), v641, v153, v154);
							(((v1001 as u64)) as *mut u32).write_unaligned((words2(v1002)[last(&v641)] as u32));
							(((v153.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v634)[last(&v641)] as u32));
							(((v153.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v635)[last(&v641)] as u32));
							(((v153.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v417)[last(&v641)] as u32));
							(((v157 as u64)) as *mut u32).write_unaligned(v158);
							(((v153.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v641)] as u32));
							(((v153.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v586)[last(&v641)] as u32));
							(((v153.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v641)] as u32));
							(((v153.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v588)[last(&v641)] as u32));
							(((v153.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v641)] as u32));
							(((v153.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v590)[last(&v641)] as u32));
							(((v153.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v636)[last(&v641)] as u32));
							(((v153.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v424)[last(&v641)] as u32));
							(((v153.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v637)[last(&v641)] as u32));
							v1029 = v153.wrapping_add(576u64);
							(((v1029 as u64)) as *mut u32).write_unaligned((words2(add_r(v421, v422))[last(&v641)] as u32));
							(((v153.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v592)[last(&v641)] as u32));
							v1034 = v153.wrapping_add(592u64);
							(((v1034 as u64)) as *mut u32).write_unaligned((words2(add_r(v423, v425))[last(&v641)] as u32));
							(((v153.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words2(v596)[last(&v641)] as u32));
							v1040 = cne_r(v638, splat(0u32 as u32));
							v1041 = and_r(v641, v1040);
							v1042 = any(&v1041);
							if v1042 {
								(((v153.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v638)[last(&v1041)] as u32));
								(((v153.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v639)[last(&v1041)] as i32));
								(((v153.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v640)[last(&v1041)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1053 = v118.wrapping_add(412u64);
						v1055 = (((v153.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						(((v1053 as u64)) as *mut u32).write_unaligned(v1055.wrapping_sub(320u32));
						v1059 = cne_r(v634, splat(0u32 as u32));
						v1060 = and_r(v641, v1059);
						v1061 = any(&v1060);
						if v1061 {
							(((v119 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v638))[last(&v1060)] as u32));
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

