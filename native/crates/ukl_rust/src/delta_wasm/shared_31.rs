//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `state_reading`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i529f6735553ca763(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v96: u64;
	let mut v65: R<4>;
	let mut v97: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v94: R<2>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v13 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v15 = add64(a3, splat64(8u64 as u64));
	sta_u64(v15, v1, splat64(0u64 as u64));
	v17 = add64(a3, splat64(16u64 as u64));
	sta_u64(v17, v1, splat64(0u64 as u64));
	(v20, v21, v22, v23, v24) = (v1, a1, splat(v13 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		v25 = any(&v20);
		if v25 {
			v28 = cne_r(v21, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = any(&v29);
			if v30 {
				'b8: {
					v33 = fla((fp as u64).wrapping_add(6656), 80);
					v34 = (l64(a0)[first(&v29) & 7] as u64);
					v36 = eq64(a0, splat64(v34 as u64));
					v37 = bic_r(v29, v36);
					v38 = any(&v37);
					if v38 {
						v41 = (fp as u64).wrapping_add(6656);
						v42 = (fp as u64).wrapping_add(20992);
						ifc1d43d8dda39799(cx, fp.wrapping_add(12288), v29, a0, v21, v41.wrapping_sub(v42));
						break 'b8;
					} else {
						v46 = (fp as u64).wrapping_add(6656);
						v47 = (fp as u64).wrapping_add(20992);
						ic4e8e1a5f2f5117e(cx, fp.wrapping_add(12288), v29, v34, v21, v46.wrapping_sub(v47));
						break 'b8;
					}
				}
				'b13: {
					v52 = ld_u32(((fp as u64).wrapping_add(6656).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v54 = cne_r(ld_u8(((fp as u64).wrapping_add(6656).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v55 = bsl_r(v29, v52, v22);
					v56 = bsl_r(v29, v54, v23);
					v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
					v59 = and_r(v29, v58);
					v60 = any(&v59);
					if v60 {
						'b14: {
							v62 = fla((fp as u64).wrapping_add(12288), 80);
							cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(6656), &v59, 80);
							v64 = fla((fp as u64).wrapping_add(15360), 4);
							v96 = (fp as u64).wrapping_add(15360);
							v65 = fla((fp as u64).wrapping_add(15616), 4);
							v97 = (fp as u64).wrapping_add(15616);
							v66 = i60dea7a45ffa72a2(cx, fp.wrapping_add(16384), v59, v62, a2, v96, v97);
							v67 = v66;
							v68 = and_r(v59, v67);
							v69 = any(&v68);
							if v69 {
								v76 = ld_u64(((fp as u64).wrapping_add(12288)) as *const u8, iota(0), 80);
								v77 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v78 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v79 = i5efbb0c5b32251d5(cx, fp.wrapping_add(16384), v68, v76, v77, v78, a3);
								v80 = bsl_r(v68, v79, v66);
								v83 = v80;
								break 'b14;
							} else {
								v83 = v66;
								break 'b14;
							}
						}
						'b17: {
							v85 = ceq_r(v83, R([vdupq_n_u32(0); 2]));
							v86 = and_r(v59, v85);
							v87 = any(&v86);
							if v87 {
								sta_u64(a3, v86, splat64(0u64 as u64));
								sta_u64(v15, v86, splat64(0u64 as u64));
								sta_u64(v17, v86, splat64(0u64 as u64));
								break 'b17;
							} else {
								break 'b17;
							}
						}
						v94 = orr_r(v24, v59);
						v72 = v94;
						break 'b13;
					} else {
						v72 = v24;
						break 'b13;
					}
				}
				v73 = bic_r(v29, v72);
				v74 = bsl_r(v73, v55, v21);
				(v20, v21, v22, v23, v24) = (v73, v74, v55, v56, v72);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i52ec588a2c767470(cx: Cx) {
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
	i64be5824b8ca1dc4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5307d571fcab2a00(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i31434b7f8e92c9fb(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = ib2db6f2c241a9775(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = iee6a88f93748ac73(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `rr_entry`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i536c77087ed2a5fe(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(40u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = ibc84552eae819b6d(cx, fp.wrapping_add(1024), v0, v17, v18, v19, a1);
			v25 = lda_u32_o(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i9bdd6fbd3b168157(cx, fp.wrapping_add(0), v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i538e85c337c66d8f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v9: u32;
	let mut v14: u32;
	let mut v19: u32;
	let mut v24: u32;
	'b3: {
		v0 = k;
		v8 = ie19a4290e719bc42(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		v9 = ic1ec91341d69ac82(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		if ((v9 < v8)) {
			v14 = v8;
			break 'b3;
		} else {
			v14 = v9;
			break 'b3;
		}
	}
	'b6: {
		v19 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 < v19)) {
			v24 = v14;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	return v24;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53b8025cec7aafe9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> u64 {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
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
	let mut v99: u64;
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
					v99 = i4bf8919d35c2485d(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = 0u64;
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i4bf8919d35c2485d(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `merge_ranges_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53d28908c5246aad(cx: Cx) {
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
	i9698beb61e261cda(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53d29fadf9a37259(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v34: u64;
	let mut v40: R<4>;
	let mut v41: i64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v24: R<2>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v40 = i97c2483ec8ffd8d3(cx, fp.wrapping_add(4608), v29, a1, a2, ((((v34.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v41 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v29, a0, v17);
					v43 = ne64(v40, splat64(v41 as u64));
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, splat64(v41 as u64));
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53d75619e9a5634d(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = if2f7b2cd81d404b5(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53f3a1ff33dfc2ee(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v18: R<2>;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<4>;
	let mut v70: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v132: u32;
	let mut v175: R<2>;
	let mut v156: u32;
	let mut v164: R<2>;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v172: u32;
	let mut v217: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v184: R<2>;
	let mut v189: bool;
	let mut v251: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v192: u32;
	let mut v197: u32;
	let mut v201: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v208: u32;
	let mut v230: u32;
	let mut v236: u32;
	let mut v242: u32;
	let mut v248: u32;
	let mut v266: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v273: bool;
	let mut v378: u32;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v286: bool;
	let mut v282: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v299: u32;
	let mut v302: u32;
	let mut v370: R<2>;
	let mut v375: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v315: u32;
	let mut v316: u32;
	let mut v361: u32;
	let mut v319: R<2>;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v322: R<4>;
	let mut v327: R<4>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v338: u64;
	let mut v343: R<4>;
	let mut v345: R<2>;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v353: u32;
	v18 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(42496);
	ifda0216f638d56dc(cx, fp.wrapping_add(25600), v18, v65.wrapping_sub(v66));
	v69 = fla((fp as u64).wrapping_add(7936), 176);
	v70 = (l64(v69)[first(&v18) & 7] as u64);
	core::ptr::copy((v70 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v72 = ic2c17aa8155b9af3(cx, fp.wrapping_add(25600), v18, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = ib9bd12cf59c960a7(cx, fp.wrapping_add(25600), v18, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v86 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v18, v110);
			v112 = bic_r(v18, v111);
			v113 = any(&v112);
			if v113 {
				'b14: {
					v116 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v117 = if4efe24dd03617c6(cx, fp.wrapping_add(25600), v112, v65, v116);
					v119 = (((v80.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v120 = if4efe24dd03617c6(cx, fp.wrapping_add(25600), v112, v65, v119);
					v122 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v123 = if4efe24dd03617c6(cx, fp.wrapping_add(25600), v112, v65, v122);
					v125 = (((v117.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v127 = (((v117.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					if v113 {
						if ((0u32 < v127)) {
							v130 = 0u32;
							'l15: loop {
								v132 = v125.wrapping_add(8u32.wrapping_mul(v130));
								(((v117.wrapping_add(((v132 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								(((v117.wrapping_add(((v132.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v113 {
									v156 = v130.wrapping_add(1u32);
									if v113 {
										if ((v156 < v127)) {
											v130 = v156;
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
					v141 = v117.wrapping_add(476u64);
					v143 = (((v117.wrapping_add(448u64) as u64)) as *const u32).read_unaligned();
					v144 = id9f3ae0ad6bbe324(cx, fp.wrapping_add(25600), v112, v117, v143);
					(((v141 as u64)) as *mut u32).write_unaligned(v144);
					v146 = v117.wrapping_add(496u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = v117.wrapping_add(452u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					if v113 {
						if ((0u32 < v149)) {
							(v164, v165, v166) = (v112, 0u32, splat(v147 as u32));
							'l25: loop {
								'b34: {
									v172 = (((base_on(&v164, (v120.wrapping_add(((336u32.wrapping_add(1704u32.wrapping_mul(v165)).wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v172 == 0u32)) {
										v184 = v166;
										break 'b34;
									} else {
										v189 = any(&v164);
										if v189 {
											v192 = (((v117.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
											v197 = (((v117.wrapping_add(((v192.wrapping_add(4u32.wrapping_mul(v165)) as u64))) as u64)) as *const u32).read_unaligned();
											v201 = (((v117.wrapping_add(((v197.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
											v203 = cgt_r(splat(v201 as u32), v166);
											v204 = and_r(v164, v203);
											v205 = bsl_r(v204, splat(v201 as u32), v166);
											v184 = v205;
											break 'b34;
										} else {
											v184 = v166;
											break 'b34;
										}
									}
								}
								v185 = bic_r(v164, v111);
								v186 = any(&v185);
								if v186 {
									v208 = v165.wrapping_add(1u32);
									if v186 {
										if ((v208 < v149)) {
											(v164, v165, v166) = (v185, v208, v184);
											continue 'l25;
										} else {
											v175 = v184;
											break 'b22;
										}
									} else {
										v175 = v184;
										break 'b22;
									}
								} else {
									v175 = v184;
									break 'b22;
								}
							}
						} else {
							v175 = splat(v147 as u32);
							break 'b22;
						}
					} else {
						v175 = splat(v147 as u32);
						break 'b22;
					}
				}
				v176 = bic_r(v112, v111);
				v177 = any(&v176);
				if v177 {
					'b39: {
						(((v146 as u64)) as *mut u32).write_unaligned((words2(v175)[last(&v176)] as u32));
						v217 = (((v148 as u64)) as *const u32).read_unaligned();
						v219 = 336u32.wrapping_add(1704u32.wrapping_mul(v217));
						v220 = (((v148 as u64)) as *const u32).read_unaligned();
						v222 = v219.wrapping_add(4u32.wrapping_mul(v220));
						v224 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if v177 {
							if ((0u32 < v224)) {
								(v227, v228, v229) = (v176, 0u32, splat(0u32 as u32));
								'l42: loop {
									'b51: {
										v230 = 8u32.wrapping_mul(v228);
										v236 = (((base_on(&v227, (v123.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v242 = (((base_on(&v227, (v123.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(3u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v248 = (((base_on(&v227, (v123.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v242 != 4294967295u32)) {
											v266 = v242;
											break 'b51;
										} else {
											v266 = v248;
											break 'b51;
										}
									}
									'b54: {
										if ((v236 == 0u32)) {
											v260 = v229;
											break 'b54;
										} else {
											if ((v266 == 4294967295u32)) {
												v260 = v229;
												break 'b54;
											} else {
												v273 = any(&v227);
												if v273 {
													(v277, v278, v279) = (v227, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l63: loop {
														'b70: {
															v280 = any(&v277);
															if v280 {
																'b71: {
																	v286 = (v278 < v127);
																	if v286 {
																		v290 = bsl_r(v277, ceq_r(v279, R([vdupq_n_u32(0); 2])), splat(if v286 { u32::MAX } else { 0 }));
																		v293 = v290;
																		break 'b71;
																	} else {
																		v293 = splat(if v286 { u32::MAX } else { 0 });
																		break 'b71;
																	}
																}
																v294 = v293;
																v295 = and_r(v277, v294);
																v296 = any(&v295);
																if v296 {
																	'b80: {
																		v299 = v125.wrapping_add(8u32.wrapping_mul(v278));
																		v302 = (((v117.wrapping_add(((v299 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v302 != v236)) {
																			v308 = v279;
																			break 'b80;
																		} else {
																			if v296 {
																				'b88: {
																					v315 = (((v117.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v316 = v315.wrapping_shr(16u32 as u32);
																					if v296 {
																						(v319, v320, v321, v322) = (v295, 0u32, splat(0u32 as u32), splat64(0u64 as u64));
																						'l87: loop {
																							'b91: {
																								if ((((v316.wrapping_shr(v320 as u32) & 1u32)) != 0u32)) {
																									v338 = (v320 as u64);
																									v343 = bsl_w(v319, orr_r(v322, shlv64(splat64(v338 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v321), R([vdupq_n_u32(0); 2]))), splat(63)))), v322);
																									v345 = bsl_r(v319, add_r(v321, splat(1u32 as u32)), v321);
																									(v348, v349) = (v345, v343);
																									break 'b91;
																								} else {
																									(v348, v349) = (v321, v322);
																									break 'b91;
																								}
																							}
																							v350 = bic_r(v319, v111);
																							v351 = any(&v350);
																							if v351 {
																								v353 = v320.wrapping_add(1u32);
																								if v351 {
																									if ((v353 < 16u32)) {
																										(v319, v320, v321, v322) = (v350, v353, v348, v349);
																										continue 'l87;
																									} else {
																										(v327, v328) = (v349, v348);
																										break 'b88;
																									}
																								} else {
																									(v327, v328) = (v349, v348);
																									break 'b88;
																								}
																							} else {
																								(v327, v328) = (v349, v348);
																								break 'b88;
																							}
																						}
																					} else {
																						(v327, v328) = (splat64(0u64 as u64), splat(0u32 as u32));
																						break 'b88;
																					}
																				}
																				v329 = bic_r(v295, v111);
																				v330 = (l64(v327)[first(&v329) & 7] as u64);
																				v331 = (words2(v328)[first(&v329) & 7] as u32);
																				v332 = i90734e4fbbaa0520(cx, fp.wrapping_add(25600), v329, v65, v266, v330, v331);
																				v334 = bsl_r(v329, ceq_r(v332, R([vdupq_n_u32(0); 2])), v279);
																				v308 = v334;
																				break 'b80;
																			} else {
																				v308 = v279;
																				break 'b80;
																			}
																		}
																	}
																	v309 = bic_r(v295, v111);
																	v310 = any(&v309);
																	if v310 {
																		v361 = v278.wrapping_add(1u32);
																		(v277, v278, v279) = (v309, v361, v308);
																		continue 'l63;
																	} else {
																		v282 = v308;
																		break 'b70;
																	}
																} else {
																	v282 = v279;
																	break 'b70;
																}
															} else {
																v282 = v279;
																break 'b70;
															}
														}
														v283 = bic_r(v227, v111);
														v284 = any(&v283);
														if v284 {
															v364 = v282;
															v365 = and_r(v283, v364);
															v366 = any(&v365);
															if v366 {
																v370 = add_r(splat(v222 as u32), mul_r(splat(4u32 as u32), v229));
																{ let i = words2(v370); stj_u32(v365, splat(v236 as u32), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v375 = bsl_r(v365, add_r(v229, splat(1u32 as u32)), v229);
																v260 = v375;
																break 'b54;
															} else {
																v260 = v229;
																break 'b54;
															}
														} else {
															v260 = v229;
															break 'b54;
														}
													}
												} else {
													v260 = v229;
													break 'b54;
												}
											}
										}
									}
									v261 = bic_r(v227, v111);
									v262 = any(&v261);
									if v262 {
										v378 = v228.wrapping_add(1u32);
										if v262 {
											if ((v378 < v224)) {
												(v227, v228, v229) = (v261, v378, v260);
												continue 'l42;
											} else {
												v251 = v260;
												break 'b39;
											}
										} else {
											v251 = v260;
											break 'b39;
										}
									} else {
										v251 = v260;
										break 'b39;
									}
								}
							} else {
								v251 = splat(0u32 as u32);
								break 'b39;
							}
						} else {
							v251 = splat(0u32 as u32);
							break 'b39;
						}
					}
					v252 = bic_r(v176, v111);
					v253 = any(&v252);
					if v253 {
						(((v120.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v251)[last(&v252)] as u32));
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

/// `consolidate_passes_more`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54092d4a316bd838(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v43: bool;
	let mut v35: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v41: bool;
	'b3: {
		v4 = k;
		v13 = (fp as u64).wrapping_add(14336);
		v14 = (fp as u64).wrapping_add(46080);
		ic4b0088e2dc91b26(cx, fp.wrapping_add(26112), v4, a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v4, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		v23 = (fp as u64).wrapping_add(29184);
		i19f34fa7df511e7d(cx, fp.wrapping_add(26112), v4, v21, v18, v22.wrapping_sub(v23));
		v27 = (((v22.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v28 = (((v19 as u64)) as *const u32).read_unaligned();
		v29 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v4, a0, v28);
		v30 = v27.wrapping_add(12u64);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		if ((v31 >= v18)) {
			v43 = false;
			break 'b3;
		} else {
			v35 = 16u32.wrapping_mul(v31);
			(((v30 as u64)) as *mut u32).write_unaligned(v35);
			v37 = v27.wrapping_add(16u64);
			v38 = (((v37 as u64)) as *const u32).read_unaligned();
			(((v37 as u64)) as *mut u32).write_unaligned(((v38 ^ 1u32)));
			v41 = (v35 < v18);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `sk_register`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i542e9ec2627063fc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v36: u32;
	let mut v33: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = a0.wrapping_add(51536u64);
			v19 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), splat(v13 as u32)), splat(1u32 as u32));
			v23 = ld_u32(base_on(&v12, 0u64.wrapping_add((v16 as u64))), ix_on(v12, v19), 4);
			v25 = cgt_r(v23, splat(0u32 as u32));
			v26 = and_r(v12, v25);
			v28 = bsl_r(v26, splat(((v13 as u8)) as u32), v14);
			v29 = orr_r(v15, v26);
			v30 = bic_r(v12, v29);
			v31 = any(&v30);
			if v31 {
				v36 = v13.wrapping_sub(1u32);
				if v31 {
					if ((v36 > 0u32)) {
						(v12, v13, v14, v15) = (v30, v36, v28, v29);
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
		v33 = bic_r(v1, v29);
		return bsl_r(v33, splat(0u8 as u32), v28);
	}
}

/// `wv_xown`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i545ec2ca151443d9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v13 = (l64(a0)[first(&v0) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = add64(a0, splat64(184u64 as u64));
				v20 = lda_u64(v19, v0);
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v0);
				v26 = lda_u32_o(add64(v22, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
				v27 = i8096fd2ab1584026(cx, fp.wrapping_add(10240), v0, v20, v26);
				v28 = ceq_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = bic_r(v0, v29);
				v31 = any(&v30);
				if v31 {
					v37 = lda_u64(v21, v30);
					v41 = lda_u32_o(add64(v37, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v30);
					v45 = bsl_r(v30, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v41.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32)), v28);
					v48 = v45;
					break 'b6;
				} else {
					v48 = v28;
					break 'b6;
				}
			}
			v49 = v48;
			v50 = bic_r(v0, v49);
			v51 = any(&v50);
			if v51 {
				v53 = lda_u64(v19, v50);
				v55 = i270af7355fdaf75b(cx, fp.wrapping_add(10240), v50, v53, add64(a0, splat64(200u64 as u64)), v27);
				v57 = bsl_r(v50, cne_r(v55, splat(4294967295u32 as u32)), v48);
				v35 = v57;
				break 'b5;
			} else {
				v35 = v48;
				break 'b5;
			}
		} else {
			v33 = ia7ab77692704348d(cx, fp.wrapping_add(0), v0, v13, a1, a2);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `text_len`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i547aee073256a533(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v36: bool;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v7 = (fp as u64).wrapping_add(768);
		(((v7 as u64)) as *mut u32).write_unaligned(v6);
		v9 = (fp as u64).wrapping_add(1024);
		v10 = ifcdba2eac49526b4(cx, fp.wrapping_add(2560), v0, a0, v7, v9);
		v11 = (words2(v10)[first(&v0) & 7] as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (v11 != 4294967295u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b7: {
		if v24 {
			(v14, v15) = (v11, 0u32);
			'l6: loop {
				v16 = v15.wrapping_add(v14);
				v17 = any(&v0);
				if v17 {
					'b12: {
						v28 = ifcdba2eac49526b4(cx, fp.wrapping_add(2560), v0, a0, v7, v9);
						v29 = (words2(v28)[first(&v0) & 7] as u32);
						v30 = (v29 != 0u32);
						if v30 {
							v33 = (v29 != 4294967295u32);
							v36 = v33;
							break 'b12;
						} else {
							v36 = v30;
							break 'b12;
						}
					}
					if v36 {
						(v14, v15) = (v29, v16);
						continue 'l6;
					} else {
						v19 = v16;
						break 'b7;
					}
				} else {
					v19 = v16;
					break 'b7;
				}
			}
		} else {
			v19 = 0u32;
			break 'b7;
		}
	}
	return v19;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54b83b1546fc88d9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<4> {
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54bfcbd470e126ed(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i3d9c21afb570ba1c(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = i271f6e9b7a33b98d(cx, fp.wrapping_add(0), v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `po_group_walk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54e28a47b8f1e601(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v248: u64;
	let mut v38: R<4>;
	let mut v249: u64;
	let mut v40: R<4>;
	let mut v42: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v60: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v246: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v221: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v118: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v196: R<4>;
	let mut v250: u64;
	let mut v198: R<4>;
	let mut v251: u64;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: u32;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = i04c5abbccc3966b5(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v19 = i5acf55d81cb14172(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, splat64(1u64.wrapping_shl(((a2 as u64)) as u32) as u64));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla((fp as u64).wrapping_add(11264), 4);
								v248 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v22, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v38 = fla((fp as u64).wrapping_add(11520), 4);
								v249 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v22, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v40 = fla((fp as u64).wrapping_add(11776), 4);
								{ let p = ((fp as u64).wrapping_add(11776)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v22.0[r], v.0[r], o)); } }
								v42 = (v32 == a2);
								if v42 {
									v60 = splat(if v42 { u32::MAX } else { 0 });
									break 'b16;
								} else {
									v54 = (v32 as u64);
									v58 = bsl_r(v22, ne64(and_r(shr64(a3, (v54 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if v42 { u32::MAX } else { 0 }));
									v60 = v58;
									break 'b16;
								}
							}
							'b20: {
								v61 = v60;
								v62 = bic_r(v22, v61);
								v63 = any(&v62);
								if v63 {
									v65 = i88a4a5fab5906233(cx, fp.wrapping_add(14848), v62, a0, a1, v32);
									v67 = bsl_r(v62, ceq_r(v65, R([vdupq_n_u32(0); 2])), v60);
									v70 = v67;
									break 'b20;
								} else {
									v70 = v60;
									break 'b20;
								}
							}
							'b23: {
								v71 = v70;
								v72 = bic_r(v22, v71);
								v73 = any(&v72);
								if v73 {
									v75 = i5acf55d81cb14172(cx, fp.wrapping_add(14848), v72, a0, a1, v32);
									v76 = bsl_r(v72, v75, v70);
									v79 = v76;
									break 'b23;
								} else {
									v79 = v70;
									break 'b23;
								}
							}
							'b26: {
								v80 = v79;
								v81 = bic_r(v22, v80);
								v82 = any(&v81);
								if v82 {
									v84 = i3cc590668fc936b7(cx, fp.wrapping_add(14848), v81, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v248, v249);
									v86 = bsl_r(v81, ceq_r(v84, splat(4294967295u32 as u32)), v79);
									v89 = v86;
									break 'b26;
								} else {
									v89 = v79;
									break 'b26;
								}
							}
							'b31: {
								v90 = v89;
								v91 = and_r(v22, v90);
								v92 = bic_r(v22, v91);
								v93 = bic_r(v92, v21);
								v94 = any(&v93);
								if v94 {
									v96 = i16a23d47637b21cd(cx, fp.wrapping_add(14848), v93, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v40);
									v97 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v99 = ceq_r(v97, splat(0u32 as u32));
									v100 = and_r(v93, v99);
									v101 = orr_r(v91, v100);
									v102 = bic_r(v93, v101);
									v103 = bic_r(v102, v21);
									v104 = any(&v103);
									if v104 {
										(v113, v114, v115) = (v103, 0u32, splat(0u32 as u32));
										'l32: loop {
											'b41: {
												v116 = any(&v113);
												if v116 {
													v128 = clt_r(splat(v114 as u32), v18);
													v129 = and_r(v113, v128);
													v130 = any(&v129);
													if v130 {
														'b48: {
															v133 = fla((fp as u64).wrapping_add(12544), 8);
															{ let o = ld64n((fp as u64).wrapping_add(12544) as u64); st64n((fp as u64).wrapping_add(12544) as u64, bsl_w(v129, splat64((0i64 as i64) as u64), o)); }
															v135 = ib2c89241ddb68df0(cx, fp.wrapping_add(14848), v129, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v114, v133);
															v136 = ceq_r(v135, splat(1u32 as u32));
															v137 = v136;
															v138 = and_r(v129, v137);
															v139 = any(&v138);
															if v139 {
																v142 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v143 = iabfd5939dfaaf891(cx, fp.wrapping_add(14848), v138, splat64(a0 as u64), a1, v142, a3);
																v145 = bsl_r(v138, ceq_r(v143, R([vdupq_n_u32(0); 2])), v136);
																v148 = v145;
																break 'b48;
															} else {
																v148 = v136;
																break 'b48;
															}
														}
														'b55: {
															v149 = v148;
															v150 = and_r(v129, v149);
															v151 = any(&v150);
															if v151 {
																v153 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v154 = iab8359804d8b3587(cx, fp.wrapping_add(14848), v150, a0, a1, v32, v153);
																v156 = bsl_r(v150, ceq_r(v154, R([vdupq_n_u32(0); 2])), v148);
																v159 = v156;
																break 'b55;
															} else {
																v159 = v148;
																break 'b55;
															}
														}
														v160 = v159;
														v161 = and_r(v129, v160);
														v162 = bsl_r(v161, splat(1u32 as u32), v115);
														v163 = bic_r(v129, v21);
														v164 = any(&v163);
														if v164 {
															v166 = v114.wrapping_add(1u32);
															(v113, v114, v115) = (v163, v166, v162);
															continue 'l32;
														} else {
															v118 = v162;
															break 'b41;
														}
													} else {
														v118 = v115;
														break 'b41;
													}
												} else {
													v118 = v115;
													break 'b41;
												}
											}
											v120 = cne_r(v118, splat(0u32 as u32));
											v121 = and_r(v103, v120);
											v122 = orr_r(v101, v121);
											v123 = bic_r(v103, v122);
											v124 = bic_r(v123, v21);
											v125 = any(&v124);
											if v125 {
												v169 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v171 = cne_r(v169, splat(4294967295u32 as u32));
												v172 = and_r(v124, v171);
												v173 = bic_r(v124, v171);
												v174 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v175 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v176 = bsl_r(v173, v175, v174);
												v178 = ceq_r(v176, splat(4294967295u32 as u32));
												v179 = and_r(v124, v178);
												v180 = orr_r(v122, v179);
												v181 = bic_r(v124, v180);
												v182 = bic_r(v181, v21);
												v183 = any(&v182);
												if v183 {
													v186 = i16a23d47637b21cd(cx, fp.wrapping_add(14848), v182, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v40);
													v188 = ceq_r(v186, splat(0u32 as u32));
													v189 = and_r(v182, v188);
													v190 = orr_r(v180, v189);
													v191 = bic_r(v182, v190);
													v192 = bic_r(v191, v21);
													v193 = any(&v192);
													if v193 {
														v196 = fla((fp as u64).wrapping_add(12800), 4);
														v250 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v192, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v198 = fla((fp as u64).wrapping_add(13056), 4);
														v251 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v192, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v200 = fla((fp as u64).wrapping_add(13312), 8);
														{ let o = ld64n((fp as u64).wrapping_add(13312) as u64); st64n((fp as u64).wrapping_add(13312) as u64, bsl_w(v192, splat64(0u64 as u64), o)); }
														v202 = i04c5abbccc3966b5(cx, fp.wrapping_add(14848), v192, a0, a1, v32);
														v203 = i7f3aca8f0fb668fd(cx, fp.wrapping_add(14848), v192, v202, v186, v250);
														v204 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v205 = idb59ab8f424d1828(cx, fp.wrapping_add(14848), v192, splat64(a0 as u64), v176, v203, v204, v200);
														v206 = i03d00a0b3b219da9(cx, fp.wrapping_add(14848), v192, a0, v176, 0u64, 0u32);
														v207 = i153758efa28c4dd4(cx, fp.wrapping_add(14848), v192, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v176, v186, v206, v251);
														v209 = lt64(v207, v33);
														v210 = and_r(v192, v209);
														v211 = bsl_w(v210, v207, v33);
														v212 = add64(v34, v205);
														v214 = lt64(v212, v34);
														v215 = bic_r(v192, v214);
														v217 = bsl_w(v192, bsl_w(v215, v212, splat64(18446744073709551615u64 as u64)), v34);
														v218 = bsl_r(v192, splat(1u32 as u32), v35);
														(v107, v108, v109) = (v211, v217, v218);
														break 'b31;
													} else {
														(v107, v108, v109) = (v33, v34, v35);
														break 'b31;
													}
												} else {
													(v107, v108, v109) = (v33, v34, v35);
													break 'b31;
												}
											} else {
												(v107, v108, v109) = (v33, v34, v35);
												break 'b31;
											}
										}
									} else {
										(v107, v108, v109) = (v33, v34, v35);
										break 'b31;
									}
								} else {
									(v107, v108, v109) = (v33, v34, v35);
									break 'b31;
								}
							}
							if v23 {
								v221 = v32.wrapping_add(1u32);
								if v23 {
									if ((v221 < v17)) {
										(v32, v33, v34, v35) = (v221, v107, v108, v109);
										continue 'l9;
									} else {
										(v44, v45, v46) = (v109, v107, v108);
										break 'b8;
									}
								} else {
									(v44, v45, v46) = (v109, v107, v108);
									break 'b8;
								}
							} else {
								(v44, v45, v46) = (v109, v107, v108);
								break 'b8;
							}
						}
					} else {
						(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v230 = cne_r(v44, splat(0u32 as u32));
					v231 = and_r(v22, v230);
					v232 = bic_r(v22, v230);
					v233 = any(&v231);
					if v233 {
						v236 = ia7cd0f33a5fc0408(cx, fp.wrapping_add(14848), v231, v46, 65536u64);
						v237 = add64(v45, v236);
						v239 = lt64(v237, v45);
						v240 = bic_r(v231, v239);
						v241 = bsl_w(v240, v237, splat64(18446744073709551615u64 as u64));
						v244 = v241;
						break 'b17;
					} else {
						v244 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v246 = bsl_w(v22, bsl_w(v232, splat64(18446744073709551615u64 as u64), v244), splat64(18446744073709551615u64 as u64));
				v30 = v246;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `wv_hole`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54e6dadaae05261a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<4>;
	let mut v36: u32;
	let mut v39: u32;
	v1 = k;
	v9 = add64(a0, splat64(324u64 as u64));
	v10 = lda_u32(v9, v1);
	v11 = lda_u32(v9, v1);
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v11, a1), splat(0u32 as u32))));
	(v17, v18) = (v1, 0u32);
	'l1: loop {
		v19 = any(&v17);
		if v19 {
			v22 = clt_r(splat(v18 as u32), v10);
			v23 = and_r(v17, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = add64(a0, cat_w(add_r(v15, splat(4u32.wrapping_mul(v18) as u32)), R([vdupq_n_u32(0); 2])));
					if ((v18 == 0u32)) {
						v36 = 4294967295u32;
						break 'b8;
					} else {
						v36 = 0u32;
						break 'b8;
					}
				}
				sta_u32(v30, v23, splat(v36 as u32));
				if v24 {
					v39 = v18.wrapping_add(1u32);
					(v17, v18) = (v23, v39);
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

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55037bbe0222494c(cx: Cx) {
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
	ibfde6f343d5a5442(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i550c6dceea6ee77c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v64: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v65: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(180u64 as u64));
			v21 = lda_u32(v20, v1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v1, v23);
			v25 = bic_r(v1, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((fp as u64).wrapping_add(8960), 368);
					v33 = lda_u32(v20, v25);
					v34 = fla((fp as u64).wrapping_add(20736), 368);
					v35 = (l64(a0)[first(&v25) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v25, v37);
					v39 = any(&v38);
					if v39 {
						v42 = (words2(v33)[first(&v25) & 7] as u32);
						v43 = (fp as u64).wrapping_add(20736);
						v44 = (fp as u64).wrapping_add(64512);
						i5bb92c00972b34a6(cx, fp.wrapping_add(33792), v25, a0, v42, 0u32, a1, 1u32, a2, v43.wrapping_sub(v44));
						break 'b8;
					} else {
						v48 = (words2(v33)[first(&v25) & 7] as u32);
						v49 = (fp as u64).wrapping_add(20736);
						v50 = (fp as u64).wrapping_add(64512);
						ie81bc385f6fe1e0c(cx, fp.wrapping_add(33792), v25, v35, v48, 0u32, a1, 1u32, a2, v49.wrapping_sub(v50));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20736), &v25, 368);
				v55 = i6655a995e4991f7a(cx, fp.wrapping_add(33792), v25, v32);
				(v57, v58, v59, v60, v61) = (v25, v55, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v62 = any(&v57);
						if v62 {
							v68 = cne_r(v58, splat(4294967295u32 as u32));
							v69 = and_r(v57, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v20, v69);
									v74 = i22882db191c11df5(cx, fp.wrapping_add(33792), v69, a0, v73, v58, splat(2u32 as u32));
									v75 = lda_u32(v20, v69);
									v76 = i22882db191c11df5(cx, fp.wrapping_add(33792), v69, a0, v75, v58, splat(3u32 as u32));
									v77 = ceq_r(a3, R([vdupq_n_u32(0); 2]));
									v78 = v77;
									v79 = and_r(v69, v78);
									v80 = any(&v79);
									if v80 {
										v83 = lt64s(a4, v74);
										v84 = eq64(a4, v74);
										v89 = bsl_r(v79, ceq_r(orr_r(v83, and_r(v84, lt64s(a5, v76))), R([vdupq_n_u32(0); 2])), v77);
										v92 = v89;
										break 'b17;
									} else {
										v92 = v77;
										break 'b17;
									}
								}
								'b22: {
									v93 = v92;
									v94 = and_r(v69, v93);
									v95 = bic_r(v69, v94);
									v96 = bic_r(v95, v24);
									v97 = any(&v96);
									if v97 {
										'b23: {
											v99 = ceq_r(v59, splat(4294967295u32 as u32));
											v100 = v99;
											v101 = bic_r(v96, v100);
											v102 = any(&v101);
											if v102 {
												v111 = lt64s(v74, v60);
												v112 = eq64(v74, v60);
												v116 = bsl_r(v101, orr_r(v111, and_r(v112, lt64s(v76, v61))), v99);
												v119 = v116;
												break 'b23;
											} else {
												v119 = v99;
												break 'b23;
											}
										}
										v120 = v119;
										v121 = and_r(v96, v120);
										v122 = bsl_r(v121, v58, v59);
										v123 = bsl_w(v121, v74, v60);
										v124 = bsl_w(v121, v76, v61);
										(v105, v106, v107) = (v122, v123, v124);
										break 'b22;
									} else {
										(v105, v106, v107) = (v59, v60, v61);
										break 'b22;
									}
								}
								v108 = bic_r(v69, v24);
								v109 = any(&v108);
								if v109 {
									v126 = i6655a995e4991f7a(cx, fp.wrapping_add(33792), v108, v32);
									(v57, v58, v59, v60, v61) = (v108, v126, v105, v106, v107);
									continue 'l9;
								} else {
									v64 = v105;
									break 'b14;
								}
							} else {
								v64 = v59;
								break 'b14;
							}
						} else {
							v64 = v59;
							break 'b14;
						}
					}
					v65 = bsl_r(v25, v64, splat(4294967295u32 as u32));
					v30 = v65;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i4e40aff47f4b6cbe(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `probe_of2`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i552030089b4b1fc9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: i64, a6: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<4>;
	v1 = k;
	v10 = (fp as u64).wrapping_add(6912);
	v11 = (fp as u64).wrapping_add(60416);
	i0c715286aed29137(cx, fp.wrapping_add(42496), v1, a0, a1, v10.wrapping_sub(v11));
	v14 = fla((fp as u64).wrapping_add(6912), 368);
	v15 = (l64(v14)[first(&v1) & 7] as u64);
	core::ptr::copy((v15 as u64) as *const u8, (v10 as u64) as *mut u8, 368);
	v17 = (fp as u64).wrapping_add(7216);
	(((v17 as u64)) as *mut u32).write_unaligned(2u32);
	v19 = (fp as u64).wrapping_add(7192);
	v20 = (a2 as u64);
	(((v19 as u64)) as *mut u64).write_unaligned(((v20 | (((a4 as u64)).wrapping_shl(4u64 as u32)))));
	v25 = (fp as u64).wrapping_add(7176);
	(((v25 as u64)) as *mut i64).write_unaligned(a3);
	v27 = (fp as u64).wrapping_add(7184);
	(((v27 as u64)) as *mut i64).write_unaligned(a5);
	v29 = fla((fp as u64).wrapping_add(30720), 368);
	cpy(at((fp as u64).wrapping_add(30720).wrapping_add((a6 as u64)), iota(0), 368), [(v10 as u64); 8], &v1, 368);
	return ;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i558c1e28e4807d3c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v21: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v36: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		if ((a3 == 0u32)) {
			v14 = (4294967295u32 as u64);
			v21 = v14;
			break 'b3;
		} else {
			v16 = a3.wrapping_sub(1u32);
			v17 = i4ea9f200b04bb09c(cx, fp.wrapping_add(4096), v4, a0, a1, a2, 0u32, v16);
			if ((((v17 & 1u64)) == 0u64)) {
				v23 = (v16 as u64);
				v21 = v23;
				break 'b3;
			} else {
				v26 = (v17.wrapping_shr(2u64 as u32) as u32);
				if ((v26.wrapping_sub(1u32) >= a3)) {
					v30 = (4294967295u32 as u64);
					v21 = v30;
					break 'b3;
				} else {
					v32 = a3.wrapping_sub(v26);
					if ((((v17 & 2u64)) != 0u64)) {
						v36 = (v32 as u64);
						v21 = v36;
						break 'b3;
					} else {
						if ((v32 == 0u32)) {
							v40 = (4294967295u32 as u64);
							v21 = v40;
							break 'b3;
						} else {
							v42 = 1u64.wrapping_shl(32u64 as u32);
							v44 = (v42 | ((v32 as u64)));
							v21 = v44;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v21;
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55b02ebd707150bd(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `chains_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55bb0f5da534bf5b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v125: u32;
	let mut v126: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(44544);
	ifda0216f638d56dc(cx, fp.wrapping_add(27648), v5, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v5) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = ic2c17aa8155b9af3(cx, fp.wrapping_add(27648), v5, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = ib9bd12cf59c960a7(cx, fp.wrapping_add(27648), v5, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v108 = i76d19a73e3c2516c(cx, fp.wrapping_add(27648), v101, v77, 11u32, cat_w(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), add_r(v92, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
				v110 = ceq_r(v108, R([vdupq_n_u32(0); 2]));
				v111 = and_r(v101, v110);
				v112 = orr_r(v100, v111);
				v113 = bic_r(v101, v112);
				v114 = any(&v113);
				if v114 {
					v117 = (fp as u64).wrapping_add(19968);
					v118 = (fp as u64).wrapping_add(42496);
					i3fe28fe04fd8f4ed(cx, fp.wrapping_add(27648), v113, v51, v69, v117.wrapping_sub(v118));
					v121 = fla((fp as u64).wrapping_add(19968), 216);
					v122 = (l64(v121)[first(&v113) & 7] as u64);
					core::ptr::copy((v122 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
					v125 = (((v66.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v126 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v113, v51, v125);
					ic79ec81b55b39d85(cx, fp.wrapping_add(27648), v113, v117, v126, v92);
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

/// `delta_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55eb5aa80f3b8899(cx: &Cx, fp: *mut u8, k: R<2>, a1: u64, a2: u32) -> u32 {
	let a0: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `drop_parts_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56396dc1b1e576ac(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = (((v50.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v5, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v5, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v48) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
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
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v5, v100);
			v102 = bic_r(v5, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(8u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v102, v50, v113);
					v116 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v118 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v102, v50, ((v116 as u32)));
					i98a7ebda611b083b(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v102, v50, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v102, v121, v125);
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

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i565515c79882bfb7(cx: Cx) {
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
	ifc88170d8be087b9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

