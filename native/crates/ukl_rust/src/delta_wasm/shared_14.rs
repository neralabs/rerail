//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a847024405ef9cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v34: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: u64;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v97: u32;
	v3 = k;
	v15 = and_r(a1, splat(7));
	v16 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v17 = a2.checked_div(8u32).unwrap_or(0);
	(v19, v20) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v21 = i8f8b98b10456ed81(cx, fp.wrapping_add(3584), v3, v19, v20);
			v23 = cge_r(v15, splat(v20 as u32));
			v24 = and_r(v3, v23);
			v26 = bsl_w(v24, add64(v19, v21), v19);
			v27 = any(&v3);
			if v27 {
				v34 = v20.wrapping_shl(1u32 as u32);
				if v27 {
					if ((v34 < 8u32)) {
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
			v30 = ceq_r(v15, splat(7u32 as u32));
			v31 = and_r(v3, v30);
			v32 = any(&v31);
			if v32 {
				v42 = mul_r(splat(2u32 as u32), v16);
				v45 = add64(splat64(a3 as u64), mul64(cat_w(v42, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v42, 4, v31, (lo::<2, 4>(v26)));
				v48 = add_r(v42, splat(1u32 as u32));
				v51 = add64(splat64(a3 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v48, 4, v31, (lo::<2, 4>(shr64(v26, (32u64 as u32) % 64))));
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
		v89 = fla((fp as u64).wrapping_add(3072), 4);
		{ let v: R<4> = v88; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v: R<4> = splat64(v85 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		return ;
	}
}

/// `wv_run_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a95c8b71cf800ea(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v100: u64;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v72: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v73: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	'b5: {
		v0 = k;
		v13 = add64(a0, splat64(200u64 as u64));
		v14 = fla((fp as u64).wrapping_add(11776), 56);
		cpy(at((fp as u64).wrapping_add(11776), iota(0), 56), l64(v13), &v0, 56);
		v16 = fla((fp as u64).wrapping_add(11828), 56);
		v17 = ld_u32(((fp as u64).wrapping_add(11828)) as *const u8, iota(0), 56);
		v18 = ceq_r(v17, splat(2u32 as u32));
		v19 = v18;
		v20 = and_r(v0, v19);
		v21 = fla((fp as u64).wrapping_add(11820), 56);
		v22 = ld_u32(((fp as u64).wrapping_add(11820)) as *const u8, iota(0), 56);
		v24 = and_r(v18, ceq_r(v22, splat(1u32 as u32)));
		v25 = v24;
		v26 = and_r(v0, v25);
		v27 = fla((fp as u64).wrapping_add(11816), 56);
		v28 = ld_u32(((fp as u64).wrapping_add(11816)) as *const u8, iota(0), 56);
		v31 = and_r(v24, cne_r(v28, splat(0u32 as u32)));
		v32 = and_r(v0, v31);
		v33 = bic_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = fla((fp as u64).wrapping_add(9728), 4);
			v100 = (fp as u64).wrapping_add(9728);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v33, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v38 = i5e90d5074aa9069a(cx, fp.wrapping_add(11776), v33, a0, a1, a2, a3, v100);
			v40 = ceq_r(v38, splat(4294967295u32 as u32));
			v41 = and_r(v33, v40);
			v42 = orr_r(v32, v41);
			v43 = bic_r(v33, v42);
			v44 = any(&v43);
			if v44 {
				v49 = fla((fp as u64).wrapping_add(17408), 56);
				cpy(at((fp as u64).wrapping_add(17408), iota(0), 56), l64(v13), &v43, 56);
				v51 = ld_u64(((fp as u64).wrapping_add(17408)) as *const u8, iota(0), 56);
				v52 = fla((fp as u64).wrapping_add(17440), 56);
				v53 = ld_u32(((fp as u64).wrapping_add(17440)) as *const u8, iota(0), 56);
				v58 = lda_u32_o(add64(v51, mul64(cat_w(add_r(v53, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v43);
				v59 = i68faf86f9c46b729(cx, fp.wrapping_add(19968), v43, a0, v58);
				v60 = add64(a0, splat64(216u64 as u64));
				v61 = lda_u64(v60, v43);
				v64 = lda_u32_o(add64(v61, cat_w(v38, R([vdupq_n_u32(0); 2]))), v43);
				(v67, v68, v69) = (v43, v64, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v70 = any(&v67);
						if v70 {
							v76 = cne_r(v68, splat(0u32 as u32));
							v77 = and_r(v67, v76);
							v78 = any(&v77);
							if v78 {
								v81 = sub_r(v68, splat(1u32 as u32));
								v82 = if12092abcf73a1e1(cx, fp.wrapping_add(11776), v77, a0, a1, a2, v59, v81);
								v83 = v82;
								v84 = and_r(v77, v83);
								v86 = bsl_r(v84, add_r(v69, splat(1u32 as u32)), v69);
								v87 = bic_r(v77, v42);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(v60, v87);
									v92 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r))));
									v97 = lda_u32(add64(v91, cat_w(add_r(v92, mul_r(splat(4u32 as u32), v81)), R([vdupq_n_u32(0); 2]))), v87);
									(v67, v68, v69) = (v87, v97, v86);
									continue 'l6;
								} else {
									v72 = v86;
									break 'b11;
								}
							} else {
								v72 = v69;
								break 'b11;
							}
						} else {
							v72 = v69;
							break 'b11;
						}
					}
					v73 = bsl_r(v43, v72, splat(0u32 as u32));
					v47 = v73;
					break 'b5;
				}
			} else {
				v47 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v47 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v47;
}

/// `delta_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a99190bff3d97c7(cx: &Cx, fp: *mut u8, k: R<2>, a1: R<4>, a2: u32) -> R<2> {
	let a0: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v37: u32;
	'b3: {
		v4 = k;
		v11 = (l64(a1)[first(&v4) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a1, splat64(8u64 as u64)), v4);
			v25 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v18, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v26 = lda_u32(a1, v4);
			v31 = add64(add64(v25, mul64(cat_w(mul_r(v26, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32_o(add64(v31, splat64((((a2 as u64)).wrapping_mul(4u64)) as u64)), v4);
			v39 = v35;
			break 'b3;
		} else {
			v37 = i55eb5aa80f3b8899(cx, fp.wrapping_add(0), v4, v11, a2);
			v39 = splat(v37 as u32);
			break 'b3;
		}
	}
	return v39;
}

/// `merge_ranges`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a99aa927e9c33fe(cx: Cx) {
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
	i80e0c53fbfafedca(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2acd0c3e8f9a6392(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `po_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2adb6ea60f05b99c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = ib1211661342c4f31(cx, fp.wrapping_add(10240), v0, a0, v10, v12, a2);
	v16 = ie86b9a480c4ed17b(cx, fp.wrapping_add(17920), v0, a0, v14, v15, 2u32);
	v17 = ie86b9a480c4ed17b(cx, fp.wrapping_add(17920), v0, a0, v14, v15, 3u32);
	v18 = ibe9f5c56a6e2001d(cx, fp.wrapping_add(10240), v0, a0, v10, v12, v16, v17);
	return v18;
}

/// `phase_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b32860bb6751b98(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v3: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v168: bool;
	let mut v201: u32;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: u32;
	v3 = k;
	v29 = lda_u64(a1, v3);
	v31 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v32 = 4u32.wrapping_mul(a3);
	v36 = lda_u32_o(add64(v29, cat_w(add_r(v31, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v37 = lda_u64(a1, v3);
	v39 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v43 = lda_u32_o(add64(v37, cat_w(add_r(v39, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	(v45, v46, v47) = (0u32, v36, v43);
	'l1: loop {
		'b6: {
			v50 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v45) as u32), a4);
			v52 = clt_r(add_r(splat(v45 as u32), a4), splat(64u32 as u32));
			v53 = v52;
			v54 = and_r(v3, v53);
			v56 = lda_u32(add64(a0, splat64(212u64 as u64)), v54);
			v59 = and_r(v52, clt_r(v50, v56));
			v60 = and_r(v3, v59);
			v61 = bic_r(v3, v59);
			v62 = lda_u64(a1, v60);
			v64 = lda_u32(add64(a1, splat64(24u64 as u64)), v60);
			v65 = mul_r(splat(4u32 as u32), v50);
			v69 = lda_u32(add64(v62, cat_w(add_r(v64, v65), R([vdupq_n_u32(0); 2]))), v60);
			v70 = bsl_r(v61, splat((0i64 as i32) as u32), v69);
			v71 = fla((fp as u64).wrapping_add(11520), 8);
			v73 = cne_r(v70, splat((0i64 as i32) as u32));
			v74 = bic_r(v3, v73);
			v75 = bsl_r(v74, splat(0u32 as u32), splat(1u32 as u32));
			v76 = fla((fp as u64).wrapping_add(11776), 4);
			ib9044d1bbeaeff39(cx, fp.wrapping_add(14336), v3, v75, a4, a5, a6);
			v78 = fla((fp as u64).wrapping_add(17408), 8);
			cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(17408), &v3, 8);
			v81 = fla((fp as u64).wrapping_add(12032), 8);
			v82 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v70.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v83 = v82;
			v84 = bic_r(v3, v83);
			v85 = bsl_r(v84, splat(0u32 as u32), splat(1u32 as u32));
			v86 = fla((fp as u64).wrapping_add(12288), 4);
			ib9044d1bbeaeff39(cx, fp.wrapping_add(14336), v3, v85, a4, a5, a6);
			cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(17408), &v3, 8);
			v90 = and_r(v3, v73);
			v91 = any(&v90);
			if v91 {
				'b7: {
					v93 = ld_u32(((fp as u64).wrapping_add(11520)) as *const u8, iota(0), 8);
					v94 = add_r(v46, v93);
					v95 = ld_u32(((fp as u64).wrapping_add(12032)) as *const u8, iota(0), 8);
					v96 = add_r(v47, v95);
					v97 = lda_u64(a1, v90);
					v98 = lda_u64(a1, v90);
					v100 = lda_u32(add64(a1, splat64(16u64 as u64)), v90);
					v102 = lda_u32(add64(a1, splat64(20u64 as u64)), v90);
					v104 = lda_u32(add64(v98, splat64(16u64 as u64)), v90);
					v106 = cne_r(v104, splat(0u32 as u32));
					v107 = bic_r(v90, v106);
					v112 = lda_u32(add64(v97, cat_w(add_r(bsl_r(v107, v100, v102), v65), R([vdupq_n_u32(0); 2]))), v90);
					v113 = lda_u64(a1, v90);
					v115 = lda_u32(add64(a1, splat64(36u64 as u64)), v90);
					v116 = mul_r(splat(4u32 as u32), v94);
					sta_u32(add64(v113, cat_w(add_r(v115, v116), R([vdupq_n_u32(0); 2]))), v90, v112);
					v121 = lda_u64(a1, v90);
					v123 = lda_u32(add64(a1, splat64(40u64 as u64)), v90);
					v126 = add64(v121, cat_w(add_r(v123, v116), R([vdupq_n_u32(0); 2])));
					v127 = bic_r(v90, v83);
					sta_u32(v126, v90, bsl_r(v127, splat(4294967295u32 as u32), splat(1u32 as u32)));
					v130 = lda_u64(a1, v90);
					v132 = lda_u32(add64(a1, splat64(48u64 as u64)), v90);
					sta_u32(add64(v130, cat_w(add_r(v132, v116), R([vdupq_n_u32(0); 2]))), v90, v96);
					v137 = and_r(v90, v83);
					v138 = add64(a0, splat64(184u64 as u64));
					v139 = lda_u64(v138, v137);
					v141 = lda_u32(add64(v139, splat64(12u64 as u64)), v137);
					v144 = and_r(v82, cne_r(v141, splat(0u32 as u32)));
					v145 = and_r(v90, v144);
					v146 = bic_r(v90, v144);
					v147 = any(&v145);
					if v147 {
						v158 = lda_u64(a1, v145);
						v160 = lda_u32(add64(a1, splat64(60u64 as u64)), v145);
						sta_u32(add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v145, v112);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v168 = any(&v146);
				if v168 {
					v170 = and_r(v146, v83);
					v171 = any(&v170);
					if v171 {
						v174 = lda_u64(v138, v170);
						v176 = lda_u32(add64(v174, splat64(0u64 as u64)), v170);
						(v179, v180) = (v170, 0u32);
						'l18: loop {
							v181 = any(&v179);
							if v181 {
								v184 = clt_r(splat(v180 as u32), v176);
								v185 = and_r(v179, v184);
								v186 = any(&v185);
								if v186 {
									v190 = lda_u64(add64(a2, splat64(336u64 as u64)), v185);
									v191 = lo::<2, 4>(v190);
									v192 = i9c7a26076f95cad4(cx, fp.wrapping_add(14336), v185, a0, v112, splat(v180 as u32));
									v193 = add_r(v191, splat(40u32 as u32));
									v195 = i00a61419e7c50ad2(cx, fp.wrapping_add(16384), v185, a2, v193, v96, v180, v192);
									if v186 {
										v198 = v180.wrapping_add(1u32);
										(v179, v180) = (v185, v198);
										continue 'l18;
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
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v150 = fla((fp as u64).wrapping_add(11524), 8);
		v151 = ld_u32(((fp as u64).wrapping_add(11524)) as *const u8, iota(0), 8);
		v152 = add_r(v46, v151);
		v153 = fla((fp as u64).wrapping_add(12036), 8);
		v154 = ld_u32(((fp as u64).wrapping_add(12036)) as *const u8, iota(0), 8);
		v155 = add_r(v47, v154);
		v156 = any(&v3);
		if v156 {
			v201 = v45.wrapping_add(a5);
			if v156 {
				if ((v201 < 64u32)) {
					(v45, v46, v47) = (v201, v152, v155);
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

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b57ac47cc863f39(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v16: R<2>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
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
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v186: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v216: bool;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v258: u32;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v233: R<2>;
	let mut v235: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v248: u32;
	let mut v252: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: u32;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v317: R<4>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v328: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v335: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v349: R<4>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v355: R<2>;
	let mut v357: u32;
	let mut v361: R<2>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (fp as u64).wrapping_add(7936);
	v70 = (fp as u64).wrapping_add(13568);
	id2cda19a67145539(cx, fp.wrapping_add(28672), v16);
	v72 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v72 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v75 = ic2c17aa8155b9af3(cx, fp.wrapping_add(28672), v16, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v79 = ib9bd12cf59c960a7(cx, fp.wrapping_add(28672), v16, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v67) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v95 = v94.wrapping_add(360u64);
			v96 = (((v95 as u64)) as *const u32).read_unaligned();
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
			v109 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v114 = (((v93.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v116 = cge_r(v109, splat(v114 as u32));
			v117 = and_r(v16, v116);
			v118 = bic_r(v16, v117);
			v119 = any(&v118);
			if v119 {
				v122 = (((v83.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v123 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v118, v69, v122);
				v125 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v126 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v118, v69, v125);
				v128 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v129 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v118, v69, v128);
				v131 = (((v83.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v132 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v118, v69, v131);
				v134 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v118, v69, v134);
				v137 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v138 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v118, v69, v137);
				v139 = v135.wrapping_add(324u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v140 as u32), v109), splat(3u32 as u32))));
				v147 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v118, v144), 1);
				v149 = cne_r(v147, splat(1610612737u32 as u32));
				v150 = and_r(v118, v149);
				v151 = orr_r(v117, v150);
				v152 = bic_r(v118, v151);
				v153 = any(&v152);
				if v153 {
					'b16: {
						v156 = (((v86 as u64)) as *const u32).read_unaligned();
						v158 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v159 = (((v139 as u64)) as *const u32).read_unaligned();
						v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v109), splat(0u32 as u32))));
						v166 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v152, v163), 1);
						v167 = ie50afa1099bab5a1(cx, fp.wrapping_add(28672), v152, v123, v166, v156);
						v168 = id2c270e16102143f(cx, fp.wrapping_add(28672), v152, splat64(v123 as u64), v132, v135, v109, v156);
						v169 = i79c34d5260f92a37(cx, fp.wrapping_add(28672), v152, v123, v132, v135, v109, v156, v158);
						v170 = (fp as u64).wrapping_add(22784);
						v171 = v83.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v152, v69, v172);
						v175 = (((v83.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v176 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v152, v69, v175);
						v178 = (((v83.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v179 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v152, v69, v178);
						v180 = (fp as u64).wrapping_add(24576);
						ib4e65cb38e3db20f(cx, fp.wrapping_add(28672), v152, v83, v173, v176, 5u32, v158, 2u32, v179);
						v182 = (fp as u64).wrapping_add(32256);
						core::ptr::copy((v182 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						core::ptr::copy((v182 as u64) as *const u8, (v170 as u64) as *mut u8, 56);
						v186 = (((v180.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v188 = cne_r(v168, splat(4294967295u32 as u32));
						v189 = and_r(v152, v188);
						v190 = bic_r(v152, v188);
						v191 = any(&v189);
						if v191 {
							'b17: {
								v194 = i96c4609f7a3774e7(cx, fp.wrapping_add(28672), v189, v69, v123, v126, v129, v132, v170, v135, v138, v109, v167, v169, v156, v158);
								v195 = add_r(v167, splat(8u32 as u32));
								v198 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v189, v195), 1);
								v199 = i7d061b33a13a2513(cx, fp.wrapping_add(28672), v189, v69, v132, v138, v194, v198, v168);
								v200 = mul_r(splat(4u32 as u32), v194);
								v203 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v200, splat(1u32 as u32))));
								v206 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v189, v203), 1);
								v209 = add64(v199, sx64(v206));
								v211 = lt64s(v209, splat64((0i64 as i64) as u64));
								v212 = and_r(v189, v211);
								v213 = any(&v212);
								if v213 {
									v218 = (((v171 as u64)) as *const u32).read_unaligned();
									v219 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v212, v69, v218);
									{ let a = [(v219.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v212); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
									(((v95 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									v224 = orr_r(v151, v212);
									v227 = v224;
									break 'b17;
								} else {
									v227 = v151;
									break 'b17;
								}
							}
							v228 = bic_r(v189, v227);
							v229 = any(&v228);
							if v229 {
								v233 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v200, splat(2u32 as u32))));
								v235 = add64(splat64(v138 as u64), cat_w(v233, R([vdupq_n_u32(0); 2])));
								stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v233, 1, v228, (lo::<2, 4>(v199)));
								v238 = eq64(v199, splat64((0i64 as i64) as u64));
								v239 = eq64(v209, splat64((0i64 as i64) as u64));
								v240 = and_r(v238, splat(1));
								v243 = ceq_r(v240, and_r(v239, splat(1)));
								v244 = and_r(v228, v243);
								v245 = any(&v244);
								if v245 {
									v248 = (((v139 as u64)) as *const u32).read_unaligned();
									v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v248 as u32), v109), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v135 as u64))) as *mut u8, v252, 1, v244, splat(1879048190u32 as u32));
									break 'b16;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v216 = any(&v190);
					if v216 {
						'b26: {
							v258 = (((v139 as u64)) as *const u32).read_unaligned();
							v262 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v258 as u32), v109), splat(2u32 as u32))));
							v265 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v190, v262), 1);
							v267 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v265.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v268 = v267;
							v269 = and_r(v190, v268);
							v270 = any(&v269);
							if v270 {
								v273 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(28672), v269, v123, v132, v135, v109, v156);
								v275 = bsl_r(v269, cne_r(v273, splat(4294967295u32 as u32)), v267);
								v278 = v275;
								break 'b26;
							} else {
								v278 = v267;
								break 'b26;
							}
						}
						v279 = v278;
						v280 = and_r(v190, v279);
						v281 = any(&v280);
						if v281 {
							'b33: {
								v283 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(28672), v280, v123, v132, v135, v109, v156);
								v284 = and_r(v169, splat(2147483647u32 as u32));
								v285 = i96c4609f7a3774e7(cx, fp.wrapping_add(28672), v280, v69, v123, v126, v129, v132, v170, v135, v138, v109, v167, v284, v156, v158);
								v286 = cne_r(v285, splat(4294967295u32 as u32));
								v288 = add_r(splat(v158.wrapping_mul(8u32) as u32), v284);
								v290 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v293 = add_r(add_r(splat(v290 as u32), mul_r(splat(128u32 as u32), v288)), splat(8u32 as u32));
								v296 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v280, v293), 1);
								v297 = cne_r(v296, splat(0u32 as u32));
								v300 = and_r(v297, splat(if ((v186 != 0u32)) { u32::MAX } else { 0 }));
								v301 = and_r(v280, v300);
								v302 = any(&v301);
								if v302 {
									'b34: {
										v305 = i96c4609f7a3774e7(cx, fp.wrapping_add(28672), v301, v69, v123, v126, v129, v132, v170, v135, v138, v109, v167, v169, v156, v158);
										v306 = add_r(v167, splat(8u32 as u32));
										v309 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v301, v306), 1);
										v310 = (fp as u64).wrapping_add(28672);
										core::ptr::copy((v69 as u64) as *const u8, (v310 as u64) as *mut u8, 176);
										v312 = mul_r(splat(8u32 as u32), v283);
										v315 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v312, splat(2u32 as u32))));
										v317 = add64(splat64(v132 as u64), cat_w(v315, R([vdupq_n_u32(0); 2])));
										v318 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v301, v315), 1);
										v319 = ic6bf145aedcfe1a8(cx, fp.wrapping_add(36352), v301, v310, v138, v305, v309, v318);
										v323 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v305), splat(2u32 as u32))));
										v326 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v301, v323), 1);
										v328 = cat_w(sub_r(splat(4294967295u32 as u32), v326), R([vdupq_n_u32(0); 2]));
										v329 = ceq_r(v319, splat(4294967295u32 as u32));
										v330 = v329;
										v331 = bic_r(v301, v330);
										v332 = any(&v331);
										if v332 {
											v341 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v331, v315), 1);
											v344 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v312, splat(1u32 as u32))));
											v347 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v331, v344), 1);
											v349 = ia4308b50906eeef5(cx, fp.wrapping_add(28672), v331, v69, v341, v319, sub_r(v347, splat(1u32 as u32)));
											v351 = bsl_r(v331, lt64s(v349, v328), v329);
											v354 = v351;
											break 'b34;
										} else {
											v354 = v329;
											break 'b34;
										}
									}
									v355 = bsl_r(v301, v354, splat(if false { u32::MAX } else { 0 }));
									v335 = v355;
									break 'b33;
								} else {
									v335 = splat(if false { u32::MAX } else { 0 });
									break 'b33;
								}
							}
							v337 = orr_r(v286, v335);
							v338 = and_r(v280, v337);
							v339 = any(&v338);
							if v339 {
								v357 = (((v139 as u64)) as *const u32).read_unaligned();
								v361 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v357 as u32), v109), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v135 as u64))) as *mut u8, v361, 1, v338, splat(1879048191u32 as u32));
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
			} else {
				return ;
			}
		}
	}
}

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b6a486a08a3d2b8(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v14: R<2>;
	let mut v48: R<2>;
	let mut v57: u32;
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
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v132: R<2>;
	let mut v157: bool;
	let mut v163: bool;
	let mut v159: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v212: R<4>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: R<4>;
	let mut v223: R<4>;
	let mut v226: R<4>;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v239: u64;
	let mut v240: R<2>;
	let mut v241: u32;
	let mut v244: u64;
	let mut v245: R<2>;
	let mut v246: u32;
	let mut v248: u64;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v251: i64;
	let mut v255: R<2>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v260: R<2>;
	let mut v261: u32;
	let mut v198: u32;
	let mut v262: R<4>;
	let mut v264: u64;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v270: R<2>;
	let mut v282: u32;
	let mut v274: u32;
	let mut v283: bool;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v295: u32;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v370: R<2>;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v381: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v307: u32;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v363: u32;
	let mut v373: R<4>;
	let mut v375: u64;
	let mut v376: R<4>;
	let mut v377: R<2>;
	let mut v378: u32;
	let mut v382: R<2>;
	let mut v383: u64;
	let mut v435: bool;
	let mut v318: R<2>;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v322: R<4>;
	let mut v400: u32;
	let mut v394: u32;
	let mut v395: u64;
	let mut v396: R<2>;
	let mut v397: u32;
	let mut v398: u32;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v328: u32;
	let mut v332: R<2>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v337: u64;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v406: u64;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: u32;
	let mut v414: u32;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v419: u32;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v345: R<4>;
	let mut v347: u64;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v425: u32;
	let mut v445: R<2>;
	let mut v446: u32;
	let mut v355: u32;
	let mut v449: u32;
	let mut v453: R<2>;
	let mut v455: R<4>;
	let mut v458: u64;
	let mut v459: u32;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v472: R<2>;
	let mut v468: u32;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v485: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v477: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	id2cda19a67145539(cx, fp.wrapping_add(38400), v14);
	v69 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v69 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ic2c17aa8155b9af3(cx, fp.wrapping_add(38400), v14, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = ib9bd12cf59c960a7(cx, fp.wrapping_add(38400), v14, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = and_r(v14, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words2(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = if4efe24dd03617c6(cx, fp.wrapping_add(38400), v14, v66, v136);
			v138 = (fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = if4efe24dd03617c6(cx, fp.wrapping_add(45056), v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = if4efe24dd03617c6(cx, fp.wrapping_add(38400), v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v157 = any(&v14);
					if v157 {
						v163 = ((v155 < v153));
						if v163 {
							'b24: {
								v166 = add_r(splat(v155 as u32), a30);
								v167 = clt_r(v166, splat(v153 as u32));
								v168 = v167;
								v169 = and_r(v14, v168);
								v170 = any(&v169);
								if v170 {
									v175 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
									v179 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v166), splat(0u32 as u32))));
									v182 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v169, v179), 1);
									v184 = bsl_r(v169, ceq_r(v182, splat(4294967295u32 as u32)), v167);
									v187 = v184;
									break 'b24;
								} else {
									v187 = v167;
									break 'b24;
								}
							}
							'b32: {
								v188 = v187;
								v189 = bic_r(v14, v188);
								v191 = i1cdab0de58b05550(cx, fp.wrapping_add(38400), v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
								if ((v191 < v156)) {
									v196 = v191;
									break 'b32;
								} else {
									v196 = v156;
									break 'b32;
								}
							}
							if v157 {
								v198 = v155.wrapping_add(a31);
								(v155, v156) = (v198, v196);
								continue 'l14;
							} else {
								v159 = v196;
								break 'b19;
							}
						} else {
							v159 = v156;
							break 'b19;
						}
					} else {
						v159 = v156;
						break 'b19;
					}
				}
				'b27: {
					if ((v159 != 4294967295u32)) {
						v202 = cne_r(a30, splat(0u32 as u32));
						v203 = and_r(v14, v202);
						v204 = bic_r(v14, v203);
						v205 = any(&v204);
						if v205 {
							v212 = fla((fp as u64).wrapping_add(32256), 4);
							stj_u32(v204, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(32256)).wrapping_add(j as u64 * 4)) as *mut u8);
							v214 = fla((fp as u64).wrapping_add(22528), 296);
							v215 = fla((fp as u64).wrapping_add(32000), 4);
							v216 = (l64(v214)[first(&v204) & 7] as u64);
							v217 = (l64(v215)[first(&v204) & 7] as u64);
							v218 = i60ad6b58f9b64398(cx, fp.wrapping_add(38400), v204, v66, v80, v83, v159, v216, v217);
							v219 = fla((fp as u64).wrapping_add(32768), 152);
							zrob((fp as u64).wrapping_add(32768), &v204, 152);
							zro(at((fp as u64).wrapping_add(32768), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(j as u64 * 152)) as *mut u8);
							v223 = fla((fp as u64).wrapping_add(32804), 152);
							zro(at((fp as u64).wrapping_add(32804), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32804)).wrapping_add(j as u64 * 152)) as *mut u8);
							v226 = fla((fp as u64).wrapping_add(32840), 152);
							zro(at((fp as u64).wrapping_add(32840), iota(0), 152), &v204, 72);
							stj_u64(v204, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(32840)).wrapping_add(j as u64 * 152)) as *mut u8);
							v229 = fla((fp as u64).wrapping_add(32912), 152);
							stj_u8(v204, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(32912)).wrapping_add(j as u64 * 152)) as *mut u8);
							v231 = fla((fp as u64).wrapping_add(32916), 152);
							stj_u32(v204, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(32916)).wrapping_add(j as u64 * 152)) as *mut u8);
							v233 = v137.wrapping_add(328u64);
							v234 = (l64(v219)[first(&v204) & 7] as u64);
							v235 = (l64(v212)[first(&v204) & 7] as u64);
							v236 = i6089edb2daebdff1(cx, fp.wrapping_add(38400), v204, v216, v234, v218, v235);
							v237 = (words2(v236)[first(&v204) & 7] as u32);
							(((v233 as u64)) as *mut u32).write_unaligned(v237);
							v239 = v137.wrapping_add(320u64);
							v240 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32256)) as *const u32).add(4 * r))));
							v241 = (((fp as u64).wrapping_add(32256).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v239 as u64)) as *mut u64).write_unaligned(((v241 as u64)));
							v244 = v137.wrapping_add(332u64);
							v245 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32000)) as *const u32).add(4 * r))));
							v246 = (((fp as u64).wrapping_add(32000).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v244 as u64)) as *mut u32).write_unaligned(v246);
							v248 = v137.wrapping_add(344u64);
							v249 = fla((fp as u64).wrapping_add(22704), 296);
							v250 = ld_u64(((fp as u64).wrapping_add(22704)) as *const u8, iota(0), 296);
							v251 = (((fp as u64).wrapping_add(22704).wrapping_add(first(&v204) as u64 * 296)) as *const i64).read_unaligned();
							(((v248 as u64)) as *mut i64).write_unaligned(v251);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v255 = orr_r(v203, v204);
							(v208, v209) = (v48, v255);
							break 'b27;
						} else {
							(v208, v209) = (v204, v203);
							break 'b27;
						}
					} else {
						(v208, v209) = (v14, v48);
						break 'b27;
					}
				}
				v210 = any(&v208);
				if v210 {
					'b38: {
						if v210 {
							(v260, v261) = (v208, 0u32);
							'l37: loop {
								v262 = fla((fp as u64).wrapping_add(22528), 36);
								v264 = ((v261 as u64)).wrapping_mul(4u64);
								stj_u32(v260, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v264 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
								v267 = bic_r(v260, v209);
								v268 = any(&v267);
								if v268 {
									v274 = v261.wrapping_add(1u32);
									if v268 {
										if ((v274 < 9u32)) {
											(v260, v261) = (v267, v274);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v270 = bic_r(v208, v209);
					v282 = 0u32;
					'l41: loop {
						'b50: {
							v283 = any(&v270);
							if v283 {
								v289 = ((v282 < v153));
								if v289 {
									'b56: {
										v292 = add_r(splat(v282 as u32), a30);
										if v283 {
											v295 = 0u32;
											'l55: loop {
												'b67: {
													v297 = clt_r(v292, splat(v153 as u32));
													v298 = and_r(v270, v297);
													v299 = bic_r(v270, v297);
													v300 = any(&v298);
													if v300 {
														v307 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v311 = add_r(splat(v307 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v292), splat(v295 as u32))));
														v314 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v298, v311), 1);
														v317 = v314;
														break 'b67;
													} else {
														v317 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v318 = bsl_r(v299, splat(0u32 as u32), v317);
													v319 = fla((fp as u64).wrapping_add(24832), 8);
													v320 = fla((fp as u64).wrapping_add(25088), 8);
													ib9044d1bbeaeff39(cx, fp.wrapping_add(38400), v270, v318, a30, a31, a27);
													v322 = fla((fp as u64).wrapping_add(41472), 8);
													cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(41472), &v270, 8);
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(41472), &v270, 8);
													if v300 {
														v328 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v332 = add_r(splat(v328 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v292), splat(v295 as u32))));
														v334 = add64(splat64(v137 as u64), cat_w(v332, R([vdupq_n_u32(0); 2])));
														v335 = fla((fp as u64).wrapping_add(22528), 36);
														v337 = ((v295 as u64)).wrapping_mul(4u64);
														v339 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v337 as u64))) as *const u8, iota(0), 36);
														v340 = ld_u32(((fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words2(v332); stj_u32(v298, add_r(v339, v340), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v345 = fla((fp as u64).wrapping_add(22528), 36);
												v347 = ((v295 as u64)).wrapping_mul(4u64);
												v348 = add64(v345, splat64(v347 as u64));
												v349 = fla((fp as u64).wrapping_add(24836), 8);
												v350 = ld_u32(((fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v351 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v347 as u64))) as *const u8, iota(0), 36);
												stj_u32(v270, add_r(v351, v350), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v347 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
												if v283 {
													v355 = v295.wrapping_add(1u32);
													if v283 {
														if ((v355 < 9u32)) {
															v295 = v355;
															continue 'l55;
														} else {
															break 'b56;
														}
													} else {
														break 'b56;
													}
												} else {
													break 'b56;
												}
											}
										} else {
											break 'b56;
										}
									}
									if v283 {
										v363 = v282.wrapping_add(a31);
										v282 = v363;
										continue 'l41;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						'b59: {
							v285 = and_r(v270, v94);
							v286 = any(&v285);
							if v286 {
								'b65: {
									if v286 {
										(v370, v371, v372) = (v285, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v373 = fla((fp as u64).wrapping_add(22528), 36);
												v375 = ((v371 as u64)).wrapping_mul(4u64);
												v376 = add64(v373, splat64(v375 as u64));
												v377 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
												v378 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v370) as u64 * 36)) as *const u32).read_unaligned();
												if ((v378 == 0u32)) {
													v400 = 0u32;
													break 'b74;
												} else {
													v394 = (((base_on(&v370, (v80.wrapping_add((((4u32.wrapping_add(v371) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v395 = if4efe24dd03617c6(cx, fp.wrapping_add(38400), v370, v66, v394);
													v396 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
													v397 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v370) as u64 * 36)) as *const u32).read_unaligned();
													v398 = i03f1f8cd0ca41f1c(cx, fp.wrapping_add(38400), v370, v395, v397);
													v400 = v398;
													break 'b74;
												}
											}
											if any(&v370) { (((a28.wrapping_add(v375) as u64)) as *mut u32).write_unaligned(v400); }
											v406 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v371)) as u64)));
											v408 = splat(if ((v400 == 4294967295u32)) { u32::MAX } else { 0 });
											v409 = bic_r(v370, v408);
											v410 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
											v411 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v409) as u64 * 36)) as *const u32).read_unaligned();
											v414 = (words2(bsl_r(v409, splat(v400.wrapping_add(v411) as u32), splat(4294967295u32 as u32)))[first(&v370) & 7] as u32);
											if any(&v370) { (((v406 as u64)) as *mut u32).write_unaligned(v414); }
											v416 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
											v417 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v409) as u64 * 36)) as *const u32).read_unaligned();
											v419 = (words2(bsl_r(v409, splat(v417 as u32), splat(0u32 as u32)))[first(&v370) & 7] as u32);
											v421 = bsl_r(v370, add_r(v372, splat(v419 as u32)), v372);
											v422 = bic_r(v370, v209);
											v423 = any(&v422);
											if v423 {
												v425 = v371.wrapping_add(1u32);
												if v423 {
													if ((v425 < 9u32)) {
														(v370, v371, v372) = (v422, v425, v421);
														continue 'l64;
													} else {
														v381 = v421;
														break 'b65;
													}
												} else {
													v381 = v421;
													break 'b65;
												}
											} else {
												v381 = v421;
												break 'b65;
											}
										}
									} else {
										v381 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v382 = bic_r(v285, v209);
								v383 = v137.wrapping_add(336u64);
								if any(&v382) { (((v383 as u64)) as *mut u64).write_unaligned((l64(cat_w(v381, R([vdupq_n_u32(0); 2])))[last(&v382)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v433, v434) = (v270, a30);
						'l66: loop {
							v435 = any(&v433);
							if v435 {
								v438 = clt_r(v434, splat(v153 as u32));
								v439 = and_r(v433, v438);
								v440 = any(&v439);
								if v440 {
									'b87: {
										if v440 {
											(v445, v446) = (v439, 0u32);
											'l86: loop {
												'b98: {
													v449 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v453 = add_r(splat(v449 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v434), splat(v446 as u32))));
													v455 = add64(splat64(v137 as u64), cat_w(v453, R([vdupq_n_u32(0); 2])));
													v458 = a28.wrapping_add((((v446 as u64)).wrapping_mul(4u64)));
													v459 = (((base_on(&v445, (v458 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v459 == 4294967295u32)) {
														v472 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v468 = (((base_on(&v445, (v458 as u64)) as u64)) as *const u32).read_unaligned();
														v469 = ld_u32(base_on(&v445, 0u64.wrapping_add((v137 as u64))), ix_on(v445, v453), 1);
														v470 = add_r(splat(v468 as u32), v469);
														v472 = v470;
														break 'b98;
													}
												}
												{ let i = words2(v453); stj_u32(v445, v472, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v474 = bic_r(v445, v209);
												v475 = any(&v474);
												if v475 {
													v477 = v446.wrapping_add(1u32);
													if v475 {
														if ((v477 < 9u32)) {
															(v445, v446) = (v474, v477);
															continue 'l86;
														} else {
															break 'b87;
														}
													} else {
														break 'b87;
													}
												} else {
													break 'b87;
												}
											}
										} else {
											break 'b87;
										}
									}
									v462 = bic_r(v439, v209);
									v463 = any(&v462);
									if v463 {
										v485 = add_r(v434, splat(a31 as u32));
										(v433, v434) = (v462, v485);
										continue 'l66;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b83bc3b5aa22771(cx: Cx) {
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
	i6e89896cb2aa4e9e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ba6d47a3251887b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = if4efe24dd03617c6(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `atom_is`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c1d5ccfad9a7ae6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v53: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v78: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v82: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = false;
		v17 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
		v18 = add_r(v17, splat(88u32 as u32));
		v21 = and_r(v18, splat(((!0u32)) as u32));
		v22 = lda_u64(a0, v2);
		v25 = lda_u32_o(add64(v22, cat_w(v18, R([vdupq_n_u32(0); 2]))), v2);
		v28 = add_r(v21, mul_r(v25, splat((1i64 as i32) as u32)));
		v30 = ceq_r(a1, splat(0u32 as u32));
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			v35 = ie2deaf1bc9894104(cx, fp.wrapping_add(4096), v31, a0, sub_r(a1, splat(1u32 as u32)));
			v36 = bsl_r(v31, v35, splat(0u32 as u32));
			v39 = v36;
			break 'b3;
		} else {
			v39 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v40 = ie2deaf1bc9894104(cx, fp.wrapping_add(4096), v2, a0, a1);
	v41 = fla((fp as u64).wrapping_add(2304), 4);
	v43 = lda_u32_o(add64(a2, splat64(8u64 as u64)), v2);
	stj_u32(v2, v43, |j| (((fp as u64).wrapping_add(2304)).wrapping_add(j as u64 * 4)) as *mut u8);
	(v46, v47, v48, v49, v50) = (v2, splat(v11 as u32), v39, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla((fp as u64).wrapping_add(2560), 4);
				v61 = i64ffb809ae7228db(cx, fp.wrapping_add(4096), v46, a2, v41, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, 0u32, v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(splat(v74 as u32), v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v40);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = lda_u64(a0, v92);
									v97 = lda_u8(add64(v93, cat_w(add_r(v28, v75), R([vdupq_n_u32(0); 2]))), v92);
									v98 = v97;
									v99 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2560)) as *const u32).add(4 * r))));
									v100 = 8u32.wrapping_mul(v74);
									v105 = orr_r(v90, cne_r(v98, and_r(R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-(((v100 as u32) % 32) as i32))))), splat(255u32 as u32))));
									v106 = and_r(v86, v105);
									v107 = bsl_r(v106, splat(if false { u32::MAX } else { 0 }), v76);
									v108 = orr_r(v77, v106);
									v109 = bic_r(v86, v108);
									v110 = any(&v109);
									if v110 {
										v113 = v74.wrapping_add(1u32);
										v115 = bsl_r(v109, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v109, v113, v115, v107, v108);
										continue 'l10;
									} else {
										(v80, v81) = (v108, v107);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v40)), v49);
	}
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c1f1057a634b6d8(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i22c2058c8aefda54(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c35b9523cbd1a7a(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c3dd251f2903593(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v1 = k;
	v8 = i20b59d901d3af00d(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = ib06379f3ebe98f8d(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, (lo::<2, 4>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2cfce73796ff2b35(cx: Cx) {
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
	idb46a6b92716c557(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2d33d8dee4f2e9cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		id1fcb8c70fb8b08e(cx, fp.wrapping_add(26112), v3, a0, a1, a2, true);
		v14 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(26112), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v40.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2d3ae9af07841198(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	v1 = k;
	v10 = i29481d0693e6c576(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = if9e5aedbe9f67625(cx, fp.wrapping_add(3072), v1, a0, v12, 0u32, 4u32);
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = ic94c49c072f15747(cx, fp.wrapping_add(3072), v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
						continue 'l1;
					} else {
						v22 = v34;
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

/// `merge_stats_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2d4406acc3f41fb3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v7: R<2>;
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
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	id2cda19a67145539(cx, fp.wrapping_add(55808), v7);
	v56 = (fp as u64).wrapping_add(72704);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(55808), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(55808), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			i946554823556c9df(cx, fp.wrapping_add(55808), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(75776), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(75776), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(75776), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 4);
			i509e0dfa102905f4(cx, fp.wrapping_add(55808), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(58880), 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(58880), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v7, v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v7, v53, v143);
			v145 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 4);
			ie1fb11b462a98650(cx, fp.wrapping_add(55808), v7, splat64(v144 as u64), v122, v149);
			v152 = fla((fp as u64).wrapping_add(81920), 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(81920), &v7, 104);
			v155 = fla((fp as u64).wrapping_add(45824), 288);
			i2f1fc05c96019033(cx, fp.wrapping_add(55808), v7, v122, splat64(v140 as u64));
			v157 = fla((fp as u64).wrapping_add(80896), 288);
			cpyb((fp as u64).wrapping_add(45824), (fp as u64).wrapping_add(80896), &v7, 288);
			i6ae5501703ced35c(cx, fp.wrapping_add(55808), v7, splat64(v140 as u64), v141, v155, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2d56fe76ad8ebc49(cx: Cx) {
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
	icd89b1b8ecf0ce0e(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

