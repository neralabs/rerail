//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `po_added`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a6637f7e87d92cc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: R<4>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v2 = k;
		v54 = fla((fp as u64).wrapping_add(0), 4);
		v55 = (fp as u64).wrapping_add(0);
		v56 = a0.wrapping_sub(v55);
		v57 = add64(v54, splat64(v56 as u64));
		v10 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		v11 = ia7cd0f33a5fc0408(cx, fp.wrapping_add(2560), v2, v10, 65536u64);
		v13 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(512u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		v14 = add64(v11, v13);
		v16 = lt64(v14, v11);
		v17 = bic_r(v2, v16);
		v18 = bsl_w(v17, v14, splat64(18446744073709551615u64 as u64));
		v19 = ge64(splat64(4294967295u64 as u64), a2);
		v22 = and_r(v19, ge64(splat64(4294967295u64 as u64), v18));
		v23 = and_r(v2, v22);
		v25 = shr64(mul64(a2, v18), (16u64 as u32) % 64);
		v26 = bic_r(v2, v23);
		v27 = any(&v26);
		if v27 {
			v30 = ge64(a2, v18);
			v31 = bic_r(v26, v30);
			v32 = bsl_w(v31, v18, a2);
			v33 = bsl_w(v31, a2, v18);
			v35 = ia535c5f3056ad31d(cx, fp.wrapping_add(4096), v26, shr64(v32, (16u64 as u32) % 64), v33);
			v36 = bsl_w(v26, v35, v25);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v25;
			break 'b3;
		}
	}
	v40 = add64(a1, v39);
	v42 = lt64(v40, a1);
	v43 = bic_r(v2, v42);
	v44 = bsl_w(v43, v40, splat64(18446744073709551615u64 as u64));
	v46 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(1024u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(1024u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
	v47 = ia7cd0f33a5fc0408(cx, fp.wrapping_add(2560), v2, v46, 65536u64);
	v48 = add64(v44, v47);
	v50 = lt64(v48, v44);
	v51 = bic_r(v2, v50);
	return bsl_w(v51, v48, splat64(18446744073709551615u64 as u64));
}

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

/// `ch_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2acbbb40d5721891(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 368);
			v19 = (fp as u64).wrapping_add(39680);
			v20 = (fp as u64).wrapping_add(51456);
			ib1916604668286e1(cx, fp.wrapping_add(75264), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(93184);
			core::ptr::copy((v22 as u64) as *const u8, (v19 as u64) as *mut u8, 368);
			v25 = (fp as u64).wrapping_add(39984);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(39960);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(39944);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(39952);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(63488);
			v35 = (fp as u64).wrapping_add(19968);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 368), [(v19 as u64); 8], &v1, 368);
			v38 = i6c660abe4da8ea3d(cx, fp.wrapping_add(32768), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = ia4308b50906eeef5(cx, fp.wrapping_add(32768), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, splat64(a3 as u64));
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = ia4308b50906eeef5(cx, fp.wrapping_add(32768), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, splat64(a4 as u64)), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = i6c660abe4da8ea3d(cx, fp.wrapping_add(32768), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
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

/// `sk_reading`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c8aa14664b32f7d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v24: R<4>;
	let mut v434: u64;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v71: u32;
	let mut v79: R<4>;
	let mut v80: u32;
	let mut v103: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v197: R<4>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<4>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v212: bool;
	let mut v204: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v180: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v426: u64;
	let mut v431: R<2>;
	let mut v231: R<4>;
	let mut v233: R<4>;
	let mut v234: bool;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v277: R<2>;
	let mut v278: u64;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v283: bool;
	let mut v275: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v251: R<4>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v320: R<4>;
	let mut v323: R<4>;
	let mut v324: bool;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v346: R<2>;
	let mut v347: u64;
	let mut v348: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v327: u64;
	let mut v351: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v259: u64;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v368: R<4>;
	let mut v370: R<4>;
	let mut v371: bool;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v395: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v388: R<4>;
	let mut v392: u64;
	'b5: {
		v8 = k;
		v24 = fla((fp as u64).wrapping_add(1024), 4);
		v434 = (fp as u64).wrapping_add(1024);
		{ let v: R<4> = splat64(a0 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(1280), 4);
		{ let v = a1; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v28 = fla((fp as u64).wrapping_add(1408), 4);
		{ let v = a2; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v30 = fla((fp as u64).wrapping_add(1536), 4);
		{ let v = and_r(splat(if true { u32::MAX } else { 0 }), splat(1)); stj_u8(v8, v, |j| (((fp as u64).wrapping_add(1536)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		v32 = i00cf22a75ff60c72(cx, fp.wrapping_add(5632), v8, v434);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = i00cf22a75ff60c72(cx, fp.wrapping_add(5632), v37, v434);
				v41 = v40;
				v42 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v37, v434);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = i00cf22a75ff60c72(cx, fp.wrapping_add(5632), v37, v434);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v37, v434);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<2, 4>(eor_r(v83, sub64(R([vdupq_n_u32(0); 4]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 4]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v37, v434);
			v105 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 2]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(splat64(v146 as u64), v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v157, v434);
										v162 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v157, v434);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v180 = v146.wrapping_add(1u64);
											(v145, v146, v147, v148) = (v176, v180, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v184 = ceq_r(v41, splat(1u32 as u32));
							v185 = and_r(v126, v184);
							v186 = bic_r(v126, v184);
							v187 = any(&v185);
							if v187 {
								v197 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v185, v434);
								(v206, v207, v208, v209, v210, v211) = (v185, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v212 = any(&v206);
										if v212 {
											v221 = lt64(splat64(v207 as u64), v104);
											v222 = v221;
											v223 = and_r(v206, v222);
											v224 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
											v226 = and_r(v221, v224);
											v227 = and_r(v206, v226);
											v228 = any(&v227);
											if v228 {
												'b62: {
													v231 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v227, v434);
													v233 = bsl_w(v227, add64(v208, v231), v208);
													v234 = (v207 > 0u64);
													if v234 {
														v238 = bsl_r(v227, eq64(v231, splat64(0u64 as u64)), splat(if v234 { u32::MAX } else { 0 }));
														v241 = v238;
														break 'b62;
													} else {
														v241 = splat(if v234 { u32::MAX } else { 0 });
														break 'b62;
													}
												}
												'b74: {
													v244 = orr_r(v241, ge64(v233, splat64(4096u64 as u64)));
													v245 = and_r(v227, v244);
													v246 = bsl_r(v245, splat(if false { u32::MAX } else { 0 }), v209);
													v247 = orr_r(v210, v245);
													v248 = bic_r(v227, v247);
													v249 = any(&v248);
													if v249 {
														v251 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v248, v434);
														v254 = bsl_w(v248, add64(v211, mul64(v251, v251)), v211);
														v257 = v254;
														break 'b74;
													} else {
														v257 = v211;
														break 'b74;
													}
												}
												if v249 {
													v259 = v207.wrapping_add(1u64);
													(v206, v207, v208, v209, v210, v211) = (v248, v259, v233, v246, v247, v257);
													continue 'l41;
												} else {
													(v214, v215, v216) = (v247, v246, v257);
													break 'b55;
												}
											} else {
												(v214, v215, v216) = (v210, v209, v211);
												break 'b55;
											}
										} else {
											(v214, v215, v216) = (v210, v209, v211);
											break 'b55;
										}
									}
									v217 = bic_r(v185, v214);
									v219 = bsl_w(v217, v104, v140);
									(v200, v201, v202, v203) = (v215, v214, v219, v216);
									break 'b42;
								}
							} else {
								(v200, v201, v202, v203) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v204 = any(&v186);
						if v204 {
							'b61: {
								v263 = ceq_r(v41, splat(2u32 as u32));
								v264 = and_r(v186, v263);
								v265 = bic_r(v186, v263);
								v266 = any(&v264);
								if v266 {
									(v277, v278, v279, v280, v281, v282) = (v264, 0u64, v200, v201, v202, v203);
									'l60: loop {
										'b71: {
											v283 = any(&v277);
											if v283 {
												v296 = lt64(splat64(v278 as u64), v104);
												v297 = v296;
												v298 = and_r(v277, v297);
												v299 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
												v301 = and_r(v296, v299);
												v302 = and_r(v277, v301);
												v303 = any(&v302);
												if v303 {
													v306 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v302, v434);
													v307 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v302, v434);
													v309 = ge64(v306, splat64(4294967296u64 as u64));
													v310 = and_r(v302, v309);
													v311 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), v279);
													v312 = orr_r(v280, v310);
													v313 = bic_r(v302, v312);
													v315 = lt64(splat64(0u64 as u64), v307);
													v316 = and_r(v313, v315);
													v320 = bsl_w(v316, add64(v281, splat64(1u64 as u64)), v281);
													v323 = bsl_w(v316, add64(v282, mul64(v307, v307)), v282);
													v324 = any(&v313);
													if v324 {
														v327 = v278.wrapping_add(1u64);
														(v277, v278, v279, v280, v281, v282) = (v313, v327, v311, v312, v320, v323);
														continue 'l60;
													} else {
														(v285, v286, v287, v288) = (v312, v311, v320, v323);
														break 'b71;
													}
												} else {
													(v285, v286, v287, v288) = (v280, v279, v281, v282);
													break 'b71;
												}
											} else {
												(v285, v286, v287, v288) = (v280, v279, v281, v282);
												break 'b71;
											}
										}
										v289 = bic_r(v264, v285);
										v291 = lt64(splat64(1024u64 as u64), v104);
										v292 = and_r(v289, v291);
										v293 = bsl_r(v292, splat(if false { u32::MAX } else { 0 }), v286);
										v294 = orr_r(v285, v292);
										(v271, v272, v273, v274) = (v293, v294, v287, v288);
										break 'b61;
									}
								} else {
									(v271, v272, v273, v274) = (v200, v201, v202, v203);
									break 'b61;
								}
							}
							v275 = any(&v265);
							if v275 {
								'b78: {
									v331 = ceq_r(v41, splat(3u32 as u32));
									v332 = and_r(v265, v331);
									v333 = bic_r(v265, v331);
									v334 = any(&v332);
									if v334 {
										(v346, v347, v348, v349, v350) = (v332, 0u64, splat64(0u64 as u64), v271, v272);
										'l77: loop {
											'b85: {
												v351 = any(&v346);
												if v351 {
													v358 = lt64(splat64(v347 as u64), v104);
													v359 = v358;
													v360 = and_r(v346, v359);
													v361 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
													v363 = and_r(v358, v361);
													v364 = and_r(v346, v363);
													v365 = any(&v364);
													if v365 {
														'b90: {
															v368 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v364, v434);
															v370 = bsl_w(v364, add64(v348, v368), v348);
															v371 = (v347 > 0u64);
															if v371 {
																v375 = bsl_r(v364, eq64(v368, splat64(0u64 as u64)), splat(if v371 { u32::MAX } else { 0 }));
																v378 = v375;
																break 'b90;
															} else {
																v378 = splat(if v371 { u32::MAX } else { 0 });
																break 'b90;
															}
														}
														'b93: {
															v381 = orr_r(v378, ge64(v370, splat64(8192u64 as u64)));
															v382 = and_r(v364, v381);
															v383 = bsl_r(v382, splat(if false { u32::MAX } else { 0 }), v349);
															v384 = orr_r(v350, v382);
															v385 = bic_r(v364, v384);
															v386 = any(&v385);
															if v386 {
																v388 = id6997f66b9a6ad28(cx, fp.wrapping_add(5632), v385, v434);
																break 'b93;
															} else {
																break 'b93;
															}
														}
														if v386 {
															v392 = v347.wrapping_add(1u64);
															(v346, v347, v348, v349, v350) = (v385, v392, v370, v383, v384);
															continue 'l77;
														} else {
															(v353, v354) = (v384, v383);
															break 'b85;
														}
													} else {
														(v353, v354) = (v350, v349);
														break 'b85;
													}
												} else {
													(v353, v354) = (v350, v349);
													break 'b85;
												}
											}
											v355 = bic_r(v332, v353);
											v356 = any(&v355);
											if v356 {
												v395 = i33c50e56afec1527(cx, fp.wrapping_add(5632), v355, v66, v67, v42);
												v397 = bsl_w(v355, v395, v273);
												v398 = ia535c5f3056ad31d(cx, fp.wrapping_add(5632), v355, v42, v42);
												v400 = lt64(v103, v42);
												v401 = bic_r(v355, v400);
												v403 = lt64(v398, v103);
												v404 = bic_r(v401, v403);
												v407 = bsl_w(v355, bsl_w(v401, bsl_w(v404, v103, v398), v42), v274);
												(v339, v340, v341, v342) = (v354, v353, v397, v407);
												break 'b78;
											} else {
												(v339, v340, v341, v342) = (v354, v353, v273, v274);
												break 'b78;
											}
										}
									} else {
										(v339, v340, v341, v342) = (v271, v272, v273, v274);
										break 'b78;
									}
								}
								v343 = bsl_r(v333, splat(if false { u32::MAX } else { 0 }), v339);
								v344 = orr_r(v340, v333);
								(v190, v191, v192, v193) = (v344, v343, v341, v342);
								break 'b38;
							} else {
								(v190, v191, v192, v193) = (v272, v271, v273, v274);
								break 'b38;
							}
						} else {
							(v190, v191, v192, v193) = (v201, v200, v202, v203);
							break 'b38;
						}
					} else {
						(v190, v191, v192, v193) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v194 = bic_r(v110, v190);
				v195 = any(&v194);
				if v195 {
					v410 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
					v411 = ceq_r(v410, R([vdupq_n_u32(0); 2]));
					v412 = v411;
					v413 = bic_r(v194, v412);
					v414 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r))));
					v417 = orr_r(v411, cne_r(v414, a2));
					v418 = and_r(v194, v417);
					v419 = bsl_r(v418, splat(if false { u32::MAX } else { 0 }), v191);
					v420 = orr_r(v190, v418);
					v421 = bic_r(v194, v420);
					v422 = any(&v421);
					if v422 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v42)[last(&v421)] as u64));
						v426 = a3.wrapping_add(8u64);
						(((v426 as u64)) as *mut u64).write_unaligned((l64(v192)[last(&v421)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v193)[last(&v421)] as u64));
						v431 = bsl_r(v421, splat(if true { u32::MAX } else { 0 }), v419);
						v45 = v431;
						break 'b5;
					} else {
						v45 = v419;
						break 'b5;
					}
				} else {
					v45 = v191;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2cca43446748a9a1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: bool, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v337: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v366: R<2>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v380: bool;
	let mut v439: R<4>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v174: R<4>;
	let mut v178: R<4>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v395: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v480: R<4>;
	let mut v481: u64;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v488: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: u64;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v403: R<2>;
	let mut v510: R<4>;
	let mut v514: R<4>;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v211: R<4>;
	let mut v215: R<4>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v415: R<4>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v537: R<4>;
	let mut v538: R<4>;
	let mut v539: u64;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v227: bool;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v547: R<4>;
	let mut v551: R<4>;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v436: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v624: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v562: bool;
	let mut v627: R<4>;
	let mut v628: u64;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v625: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v636: R<4>;
	let mut v640: R<4>;
	let mut v652: bool;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v589: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: bool;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v673: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v310: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v687: R<2>;
	let mut v735: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v610: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v742: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v750: R<4>;
	let mut v751: u64;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: bool;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: bool;
	let mut v759: R<4>;
	let mut v763: R<4>;
	let mut v771: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v786: bool;
	let mut v777: R<2>;
	let mut v778: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v909: R<2>;
	let mut v910: u32;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v718: R<2>;
	let mut v798: R<4>;
	let mut v799: R<4>;
	let mut v800: u64;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v914: bool;
	let mut v808: R<4>;
	let mut v812: R<4>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v821: R<2>;
	let mut v822: u32;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: bool;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v826: bool;
	let mut v935: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: bool;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: bool;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v948: R<2>;
	let mut v847: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: bool;
	let mut v953: R<2>;
	let mut v955: R<2>;
	let mut v958: R<2>;
	let mut v858: R<2>;
	let mut v860: R<2>;
	let mut v863: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: bool;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v968: R<2>;
	let mut v868: R<2>;
	let mut v870: R<2>;
	let mut v873: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v878: R<2>;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v982: R<2>;
	let mut v983: bool;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v989: u32;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v904: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v32 = add64(a0, splat64(184u64 as u64));
		v33 = lda_u64(v32, v3);
		v34 = add64(a0, splat64(176u64 as u64));
		v35 = lda_u64(v34, v3);
		v39 = lda_u32_o(add64(v35, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v40 = i8096fd2ab1584026(cx, fp.wrapping_add(37376), v3, v33, v39);
		v42 = ceq_r(v40, splat(4294967295u32 as u32));
		v43 = and_r(v3, v42);
		v44 = bic_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v47 = lda_u64(v34, v44);
				v49 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v51 = lda_u32_o(add64(v47, v49), v44);
				v55 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = lda_u64(v34, v56);
						v64 = lda_u32_o(add64(v62, v49), v56);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = add64(a0, splat64(192u64 as u64));
						v68 = lda_u64(v67, v56);
						v69 = lda_u64(v67, v56);
						v71 = lda_u32_o(add64(v69, splat64(324u64 as u64)), v56);
						v78 = lda_u32_o(add64(v68, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v71, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v56);
						v80 = i63b3479e9d4ebe54(cx, fp.wrapping_add(37376), v56, a0, a1, v40, v66, v78);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = i53aba5986cd7a8ce(cx, fp.wrapping_add(37376), v56, v81, v82, v40);
						v85 = ceq_r(v80, splat(4294967295u32 as u32));
						v86 = and_r(v56, v85);
						v87 = any(&v86);
						if v87 {
							'b14: {
								v97 = cne_r(v83, splat(4294967295u32 as u32));
								v98 = and_r(v86, v97);
								v99 = bic_r(v86, v97);
								v100 = any(&v98);
								if v100 {
									v108 = ic901b326ea08cee1(cx, fp.wrapping_add(37376), v98, a0, a1, a2, v83, a3, a4, a5, splat(0u32 as u32));
									v111 = v108;
									break 'b14;
								} else {
									v111 = splat(v15 as u32);
									break 'b14;
								}
							}
							v113 = bsl_r(v86, bsl_r(v99, splat(0u32 as u32), v111), splat(0u32 as u32));
							v114 = orr_r(v43, v86);
							(v103, v104) = (v114, v113);
							break 'b11;
						} else {
							(v103, v104) = (v43, splat(0u32 as u32));
							break 'b11;
						}
					}
					v105 = bic_r(v56, v103);
					v106 = any(&v105);
					if v106 {
						v116 = lda_u64(v34, v105);
						v118 = lda_u32_o(add64(v116, v49), v105);
						v121 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v122 = lda_u64(v32, v105);
						v129 = lda_u32_o(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v105);
						v130 = ceq_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v121, v130);
						v133 = and_r(v105, v132);
						v134 = bsl_r(v133, splat(0u32 as u32), v104);
						v135 = orr_r(v103, v133);
						v136 = bic_r(v105, v135);
						v137 = any(&v136);
						if v137 {
							'b31: {
								v140 = v121;
								v141 = and_r(v136, v140);
								v142 = bic_r(v136, v140);
								v143 = any(&v141);
								if v143 {
									v146 = v130;
									v147 = bic_r(v141, v146);
									v148 = any(&v147);
									if v148 {
										'b45: {
											v165 = fla((fp as u64).wrapping_add(43264), 80);
											v166 = (l64(a0)[first(&v147) & 7] as u64);
											v168 = eq64(a0, splat64(v166 as u64));
											v169 = bic_r(v147, v168);
											v170 = any(&v169);
											if v170 {
												i6c2bb3ea4d06efc4(cx, fp.wrapping_add(46592), v147, a0, v129);
												v174 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v147, 80);
												break 'b45;
											} else {
												i7f2369e7e182d623(cx, fp.wrapping_add(46592), v147, v166, v129);
												v178 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v147, 80);
												break 'b45;
											}
										}
										v182 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v183 = bsl_r(v147, v182, splat(0u32 as u32));
										v151 = v183;
										break 'b31;
									} else {
										v151 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v151 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b46: {
								v152 = bsl_r(v142, splat(0u32 as u32), v151);
								v153 = lda_u64(v32, v136);
								v154 = i53aba5986cd7a8ce(cx, fp.wrapping_add(37376), v136, v153, v82, v40);
								v155 = lda_u64(v34, v136);
								v157 = lda_u32_o(add64(v155, v49), v136);
								v160 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v136, v161);
								v163 = any(&v162);
								if v163 {
									v185 = lda_u64(v67, v162);
									v186 = lda_u64(v67, v162);
									v188 = lda_u32_o(add64(v186, splat64(324u64 as u64)), v162);
									v195 = lda_u32_o(add64(v185, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v188, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v162);
									v198 = bsl_r(v162, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v195.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v160);
									v201 = v198;
									break 'b46;
								} else {
									v201 = v160;
									break 'b46;
								}
							}
							'b58: {
								v202 = fla((fp as u64).wrapping_add(12544), 368);
								v203 = fla((fp as u64).wrapping_add(24320), 368);
								v204 = (l64(a0)[first(&v136) & 7] as u64);
								v206 = eq64(a0, splat64(v204 as u64));
								v207 = bic_r(v136, v206);
								v208 = any(&v207);
								if v208 {
									i6ebcf97d244c4b95(cx, fp.wrapping_add(37376), v136, a0, a1, a2, v40, v80);
									v211 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								} else {
									i55cd230cfd291fa1(cx, fp.wrapping_add(37376), v136, v204, a1, a2, v40, v80);
									v215 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							id2e2e50250340105(cx, fp.wrapping_add(37376), v136, a0, a1, v202, v40, v154);
							v220 = i6c660abe4da8ea3d(cx, fp.wrapping_add(37376), v136, v202);
							(v222, v223, v224, v225, v226) = (v136, v220, v135, splat(0u32 as u32), v134);
							'l64: loop {
								'b81: {
									v227 = any(&v222);
									if v227 {
										v236 = cne_r(v223, splat(4294967295u32 as u32));
										v237 = and_r(v222, v236);
										v238 = any(&v237);
										if v238 {
											'b97: {
												v241 = and_r(v237, v140);
												v242 = any(&v241);
												if v242 {
													'b106: {
														v245 = cge_r(v223, v152);
														v246 = v245;
														v247 = bic_r(v241, v246);
														v248 = any(&v247);
														if v248 {
															v258 = i60f2fe4cbb05ff56(cx, fp.wrapping_add(37376), v247, a0, v129, v223);
															v260 = bsl_r(v247, ceq_r(v258, R([vdupq_n_u32(0); 2])), v245);
															v263 = v260;
															break 'b106;
														} else {
															v263 = v245;
															break 'b106;
														}
													}
													v264 = bsl_r(v241, v263, v121);
													v251 = v264;
													break 'b97;
												} else {
													v251 = v121;
													break 'b97;
												}
											}
											'b117: {
												v252 = v251;
												v253 = and_r(v237, v252);
												v254 = bic_r(v237, v253);
												v255 = bic_r(v254, v224);
												v256 = any(&v255);
												if v256 {
													v266 = i406f8b141bcbad15(cx, fp.wrapping_add(37376), v255, a0, a1, a2, v40, v80, v223);
													v268 = ceq_r(v266, R([vdupq_n_u32(0); 2]));
													v269 = and_r(v255, v268);
													v270 = orr_r(v253, v269);
													v271 = bic_r(v255, v270);
													v272 = bic_r(v271, v224);
													v273 = any(&v272);
													if v273 {
														'b132: {
															v282 = cne_r(v154, splat(4294967295u32 as u32));
															v283 = v282;
															v284 = and_r(v272, v283);
															v285 = any(&v284);
															if v285 {
																v288 = lda_u64(v32, v284);
																v289 = i4cf046df126f76e5(cx, fp.wrapping_add(37376), v284, a0, v288, v82, v40, v154, v80, v223, v201);
																v291 = bsl_r(v284, ceq_r(v289, R([vdupq_n_u32(0); 2])), v282);
																v294 = v291;
																break 'b132;
															} else {
																v294 = v282;
																break 'b132;
															}
														}
														v295 = v294;
														v296 = and_r(v272, v295);
														v297 = orr_r(v270, v296);
														v298 = bic_r(v272, v297);
														v299 = bic_r(v298, v224);
														v300 = any(&v299);
														if v300 {
															v302 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v299, a0, a1, a2, v223, splat((1i64 as i32) as u32), a4, a5, v225);
															v303 = bsl_r(v299, v302, v225);
															if a3 {
																v306 = bsl_r(v299, v302, v226);
																v307 = orr_r(v224, v299);
																(v276, v277, v278) = (v307, v303, v306);
																break 'b117;
															} else {
																(v276, v277, v278) = (v224, v303, v226);
																break 'b117;
															}
														} else {
															(v276, v277, v278) = (v224, v225, v226);
															break 'b117;
														}
													} else {
														(v276, v277, v278) = (v224, v225, v226);
														break 'b117;
													}
												} else {
													(v276, v277, v278) = (v224, v225, v226);
													break 'b117;
												}
											}
											v279 = bic_r(v237, v276);
											v280 = any(&v279);
											if v280 {
												v310 = i6c660abe4da8ea3d(cx, fp.wrapping_add(37376), v279, v202);
												(v222, v223, v224, v225, v226) = (v279, v310, v276, v277, v278);
												continue 'l64;
											} else {
												(v229, v230, v231) = (v276, v277, v278);
												break 'b81;
											}
										} else {
											(v229, v230, v231) = (v224, v225, v226);
											break 'b81;
										}
									} else {
										(v229, v230, v231) = (v224, v225, v226);
										break 'b81;
									}
								}
								v232 = bic_r(v136, v229);
								v233 = any(&v232);
								if v233 {
									'b109: {
										v314 = cne_r(v154, splat(4294967295u32 as u32));
										v315 = and_r(v232, v314);
										v316 = bic_r(v232, v314);
										v317 = any(&v315);
										if v317 {
											v320 = ic901b326ea08cee1(cx, fp.wrapping_add(37376), v315, a0, a1, a2, v154, a3, a4, a5, v230);
											v323 = v320;
											break 'b109;
										} else {
											v323 = splat(v15 as u32);
											break 'b109;
										}
									}
									v325 = bsl_r(v232, bsl_r(v316, v230, v323), v231);
									v326 = orr_r(v229, v232);
									(v90, v91, v92) = (v326, v325, v230);
									break 'b8;
								} else {
									(v90, v91, v92) = (v229, v231, v230);
									break 'b8;
								}
							}
						} else {
							(v90, v91, v92) = (v135, v134, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v90, v91, v92) = (v103, v104, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v90, v91, v92) = (v43, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v93 = bic_r(v44, v90);
			v94 = any(&v93);
			if v94 {
				'b23: {
					v328 = lda_u64(v32, v93);
					v329 = add64(a0, splat64(200u64 as u64));
					v330 = ib9efb548a77ec18c(cx, fp.wrapping_add(37376), v93, v328, v329, v40);
					v332 = cne_r(v330, splat(4294967295u32 as u32));
					v333 = and_r(v93, v332);
					v334 = any(&v333);
					if v334 {
						v337 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v329), &v333, 56);
						v339 = fla((fp as u64).wrapping_add(37384), 56);
						v340 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v345 = lda_u32_o(add64(v340, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v330)), R([vdupq_n_u32(0); 2]))), v333);
						v346 = ibf9e1b598925b944(cx, fp.wrapping_add(37376), v333, v329, v330);
						v348 = cge_r(v345, v346);
						v349 = and_r(v333, v348);
						v350 = bsl_r(v349, splat(0u32 as u32), v91);
						v351 = orr_r(v90, v349);
						v352 = bic_r(v333, v351);
						v353 = any(&v352);
						if v353 {
							v362 = fla((fp as u64).wrapping_add(43008), 56);
							cpy(at((fp as u64).wrapping_add(43008), iota(0), 56), l64(v329), &v352, 56);
							v364 = ld_u64(((fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v365 = fla((fp as u64).wrapping_add(43040), 56);
							v366 = ld_u32(((fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v371 = lda_u32_o(add64(v364, mul64(cat_w(add_r(v366, v330), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v352);
							v372 = i68faf86f9c46b729(cx, fp.wrapping_add(45568), v352, a0, v371);
							(v375, v376, v377, v378, v379) = (v352, v345, v351, v92, v350);
							'l26: loop {
								'b42: {
									v380 = any(&v375);
									if v380 {
										v390 = clt_r(v376, v346);
										v391 = and_r(v375, v390);
										v392 = any(&v391);
										if v392 {
											'b54: {
												v395 = i28bff93f3d188b52(cx, fp.wrapping_add(37376), v391, a0);
												v397 = ne64(v395, splat64(0u64 as u64));
												v398 = and_r(v391, v397);
												v399 = any(&v398);
												if v399 {
													{ let a = l64(add64(v395, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v398); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
													break 'b54;
												} else {
													break 'b54;
												}
											}
											'b67: {
												v406 = ibfcb40d450e14582(cx, fp.wrapping_add(37376), v391, a0, a1, a2, v372, v376);
												v408 = ceq_r(v406, R([vdupq_n_u32(0); 2]));
												v409 = and_r(v391, v408);
												v410 = bic_r(v391, v409);
												v411 = bic_r(v410, v377);
												v412 = any(&v411);
												if v412 {
													v415 = lda_u64(add64(v372, splat64(600u64 as u64)), v411);
													v421 = lda_u32(add64(v372, add64(v415, cat_w(mul_r(splat(4u32 as u32), v376), R([vdupq_n_u32(0); 2])))), v411);
													v422 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v411, a0, a1, a2, v376, v421, a4, a5, v378);
													v423 = bsl_r(v411, v422, v378);
													if a3 {
														v432 = bsl_r(v411, v422, v379);
														v433 = orr_r(v377, v411);
														(v426, v427, v428) = (v433, v423, v432);
														break 'b67;
													} else {
														(v426, v427, v428) = (v377, v423, v379);
														break 'b67;
													}
												} else {
													(v426, v427, v428) = (v377, v378, v379);
													break 'b67;
												}
											}
											v429 = bic_r(v391, v426);
											v430 = any(&v429);
											if v430 {
												v436 = add_r(v376, splat(1u32 as u32));
												(v375, v376, v377, v378, v379) = (v429, v436, v426, v427, v428);
												continue 'l26;
											} else {
												(v382, v383, v384) = (v426, v427, v428);
												break 'b42;
											}
										} else {
											(v382, v383, v384) = (v377, v378, v379);
											break 'b42;
										}
									} else {
										(v382, v383, v384) = (v377, v378, v379);
										break 'b42;
									}
								}
								v385 = bic_r(v352, v382);
								v386 = bsl_r(v385, v383, v384);
								v387 = orr_r(v382, v385);
								(v356, v357, v358) = (v387, v386, v383);
								break 'b23;
							}
						} else {
							(v356, v357, v358) = (v351, v350, v92);
							break 'b23;
						}
					} else {
						(v356, v357, v358) = (v90, v91, v92);
						break 'b23;
					}
				}
				v359 = bic_r(v93, v356);
				v360 = any(&v359);
				if v360 {
					v439 = fla((fp as u64).wrapping_add(37376), 56);
					cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v329), &v359, 56);
					v441 = fla((fp as u64).wrapping_add(37416), 56);
					v442 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v443 = cle_r(v442, splat(1u32 as u32));
					v444 = v443;
					v445 = bic_r(v359, v444);
					v446 = fla((fp as u64).wrapping_add(37420), 56);
					v447 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v451 = ceq_r(orr_r(v443, ceq_r(v447, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v452 = and_r(v359, v451);
					v453 = bsl_r(v452, splat(0u32 as u32), v357);
					v454 = orr_r(v356, v452);
					v455 = bic_r(v359, v454);
					v456 = any(&v455);
					if v456 {
						'b51: {
							v459 = lda_u64(v32, v455);
							v460 = mul_r(splat(8u32 as u32), v40);
							v466 = lda_u32_o(add64(v459, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v460, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v455);
							v467 = lda_u64(v32, v455);
							v473 = lda_u32_o(add64(v467, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v460, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v455);
							v474 = ceq_r(v466, splat(4294967295u32 as u32));
							v475 = v474;
							v476 = bic_r(v455, v475);
							v477 = any(&v476);
							if v477 {
								'b55: {
									v480 = fla((fp as u64).wrapping_add(43264), 80);
									v481 = (l64(a0)[first(&v476) & 7] as u64);
									v483 = eq64(a0, splat64(v481 as u64));
									v484 = bic_r(v476, v483);
									v485 = any(&v484);
									if v485 {
										i6c2bb3ea4d06efc4(cx, fp.wrapping_add(46592), v476, a0, v466);
										v510 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v476, 80);
										break 'b55;
									} else {
										i7f2369e7e182d623(cx, fp.wrapping_add(46592), v476, v481, v466);
										v514 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v476, 80);
										break 'b55;
									}
								}
								v518 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v519 = bsl_r(v476, v518, splat(0u32 as u32));
								v488 = v519;
								break 'b51;
							} else {
								v488 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b63: {
							v489 = lda_u64(v34, v455);
							v491 = lda_u32_o(add64(v489, v49), v455);
							v495 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v491.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v496 = bic_r(v455, v495);
							v498 = bsl_r(v496, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v499 = i31ce579125007323(cx, fp.wrapping_add(37376), v455, a0, a1);
							v500 = v498;
							v501 = icaa6d1f8dc175f41(cx, fp.wrapping_add(37376), v455, v329, v500, v499);
							v502 = sub_r(R([vdupq_n_u32(0); 2]), v500);
							v503 = icaa6d1f8dc175f41(cx, fp.wrapping_add(37376), v455, v329, v502, v499);
							v505 = ceq_r(v473, splat(4294967295u32 as u32));
							v506 = and_r(v455, v505);
							v507 = any(&v506);
							if v507 {
								v523 = orr_r(v474, ceq_r(v503, R([vdupq_n_u32(0); 2])));
								v524 = and_r(v506, v523);
								v525 = bsl_r(v524, splat(0u32 as u32), v453);
								v526 = orr_r(v454, v524);
								v527 = bic_r(v506, v526);
								v528 = any(&v527);
								if v528 {
									'b76: {
										v537 = fla((fp as u64).wrapping_add(12800), 368);
										v538 = fla((fp as u64).wrapping_add(24576), 368);
										v539 = (l64(a0)[first(&v527) & 7] as u64);
										v541 = eq64(a0, splat64(v539 as u64));
										v542 = bic_r(v527, v541);
										v543 = any(&v542);
										if v543 {
											i79349e94a97c2771(cx, fp.wrapping_add(37376), v527, a0, v466);
											v547 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										} else {
											ic7fee0b885b36bd7(cx, fp.wrapping_add(37376), v527, v539, v466);
											v551 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v527, 368);
									v555 = i6c660abe4da8ea3d(cx, fp.wrapping_add(37376), v527, v537);
									(v557, v558, v559, v560, v561) = (v527, v555, v526, v358, v525);
									'l82: loop {
										'b102: {
											v562 = any(&v557);
											if v562 {
												v572 = cne_r(v558, splat(4294967295u32 as u32));
												v573 = and_r(v557, v572);
												v574 = any(&v573);
												if v574 {
													'b118: {
														v577 = i406f8b141bcbad15(cx, fp.wrapping_add(37376), v573, a0, a1, a2, v40, v466, v558);
														v578 = ceq_r(v577, R([vdupq_n_u32(0); 2]));
														v579 = v578;
														v580 = bic_r(v573, v579);
														v581 = any(&v580);
														if v581 {
															v584 = i9a40601f2ddaaa29(cx, fp.wrapping_add(37376), v580, a0, a1, a2, v40, v558, (-1i64 as i32));
															v586 = bsl_r(v580, ceq_r(v584, R([vdupq_n_u32(0); 2])), v578);
															v589 = v586;
															break 'b118;
														} else {
															v589 = v578;
															break 'b118;
														}
													}
													'b135: {
														v590 = v589;
														v591 = and_r(v573, v590);
														v592 = bic_r(v573, v591);
														v593 = bic_r(v592, v559);
														v594 = any(&v593);
														if v594 {
															v596 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v593, a0, a1, a2, v558, v502, a4, a5, v560);
															v597 = bsl_r(v593, v596, v560);
															if a3 {
																v606 = bsl_r(v593, v596, v561);
																v607 = orr_r(v559, v593);
																(v600, v601, v602) = (v607, v597, v606);
																break 'b135;
															} else {
																(v600, v601, v602) = (v559, v597, v561);
																break 'b135;
															}
														} else {
															(v600, v601, v602) = (v559, v560, v561);
															break 'b135;
														}
													}
													v603 = bic_r(v573, v600);
													v604 = any(&v603);
													if v604 {
														v610 = i6c660abe4da8ea3d(cx, fp.wrapping_add(37376), v603, v537);
														(v557, v558, v559, v560, v561) = (v603, v610, v600, v601, v602);
														continue 'l82;
													} else {
														(v564, v565, v566) = (v600, v601, v602);
														break 'b102;
													}
												} else {
													(v564, v565, v566) = (v559, v560, v561);
													break 'b102;
												}
											} else {
												(v564, v565, v566) = (v559, v560, v561);
												break 'b102;
											}
										}
										v567 = bic_r(v527, v564);
										v568 = bsl_r(v567, v565, v566);
										v569 = orr_r(v564, v567);
										(v531, v532, v533) = (v569, v565, v568);
										break 'b63;
									}
								} else {
									(v531, v532, v533) = (v526, v358, v525);
									break 'b63;
								}
							} else {
								(v531, v532, v533) = (v454, v358, v453);
								break 'b63;
							}
						}
						v534 = bic_r(v455, v531);
						v535 = any(&v534);
						if v535 {
							'b85: {
								v613 = i28bff93f3d188b52(cx, fp.wrapping_add(37376), v534, a0);
								v614 = v501;
								v615 = and_r(v534, v614);
								v616 = bic_r(v534, v614);
								v617 = any(&v615);
								if v617 {
									v620 = bic_r(v615, v505);
									v621 = any(&v620);
									if v621 {
										'b103: {
											v627 = fla((fp as u64).wrapping_add(43264), 80);
											v628 = (l64(a0)[first(&v620) & 7] as u64);
											v630 = eq64(a0, splat64(v628 as u64));
											v631 = bic_r(v620, v630);
											v632 = any(&v631);
											if v632 {
												i6c2bb3ea4d06efc4(cx, fp.wrapping_add(46592), v620, a0, v473);
												v636 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v620, 80);
												break 'b103;
											} else {
												i7f2369e7e182d623(cx, fp.wrapping_add(46592), v620, v628, v473);
												v640 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v620, 80);
												break 'b103;
											}
										}
										v644 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v645 = bsl_r(v620, v644, splat(0u32 as u32));
										v624 = v645;
										break 'b85;
									} else {
										v624 = splat(0u32 as u32);
										break 'b85;
									}
								} else {
									v624 = splat(v15 as u32);
									break 'b85;
								}
							}
							v625 = bsl_r(v616, v488, v624);
							(v647, v648, v649, v650, v651) = (v534, v488, v531, v532, v533);
							'l94: loop {
								'b114: {
									v652 = any(&v647);
									if v652 {
										v661 = clt_r(v648, v625);
										v662 = and_r(v647, v661);
										v663 = any(&v662);
										if v663 {
											'b129: {
												v667 = ne64(v613, splat64(0u64 as u64));
												v668 = and_r(v662, v667);
												v669 = any(&v668);
												if v669 {
													{ let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v668); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
													break 'b129;
												} else {
													break 'b129;
												}
											}
											'b143: {
												v676 = i60f2fe4cbb05ff56(cx, fp.wrapping_add(37376), v662, a0, v473, v648);
												v677 = ceq_r(v676, R([vdupq_n_u32(0); 2]));
												v678 = v677;
												v679 = bic_r(v662, v678);
												v680 = any(&v679);
												if v680 {
													v682 = i406f8b141bcbad15(cx, fp.wrapping_add(37376), v679, a0, a1, a2, v40, v473, v648);
													v684 = bsl_r(v679, ceq_r(v682, R([vdupq_n_u32(0); 2])), v677);
													v687 = v684;
													break 'b143;
												} else {
													v687 = v677;
													break 'b143;
												}
											}
											'b153: {
												v688 = v687;
												v689 = bic_r(v662, v688);
												v690 = any(&v689);
												if v690 {
													v692 = i9a40601f2ddaaa29(cx, fp.wrapping_add(37376), v689, a0, a1, a2, v40, v648, (1i64 as i32));
													v694 = bsl_r(v689, ceq_r(v692, R([vdupq_n_u32(0); 2])), v687);
													v697 = v694;
													break 'b153;
												} else {
													v697 = v687;
													break 'b153;
												}
											}
											'b165: {
												v698 = v697;
												v699 = and_r(v662, v698);
												v700 = bic_r(v662, v699);
												v701 = bic_r(v700, v649);
												v702 = any(&v701);
												if v702 {
													v704 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v701, a0, a1, a2, v648, v500, a4, a5, v650);
													v705 = bsl_r(v701, v704, v650);
													if a3 {
														v714 = bsl_r(v701, v704, v651);
														v715 = orr_r(v649, v701);
														(v708, v709, v710) = (v715, v705, v714);
														break 'b165;
													} else {
														(v708, v709, v710) = (v649, v705, v651);
														break 'b165;
													}
												} else {
													(v708, v709, v710) = (v649, v650, v651);
													break 'b165;
												}
											}
											v711 = bic_r(v662, v708);
											v712 = any(&v711);
											if v712 {
												v718 = add_r(v648, splat(1u32 as u32));
												(v647, v648, v649, v650, v651) = (v711, v718, v708, v709, v710);
												continue 'l94;
											} else {
												(v654, v655, v656) = (v708, v709, v710);
												break 'b114;
											}
										} else {
											(v654, v655, v656) = (v649, v650, v651);
											break 'b114;
										}
									} else {
										(v654, v655, v656) = (v649, v650, v651);
										break 'b114;
									}
								}
								v657 = bic_r(v534, v654);
								v658 = any(&v657);
								if v658 {
									v723 = orr_r(v474, ceq_r(v503, R([vdupq_n_u32(0); 2])));
									v724 = and_r(v657, v723);
									v725 = bsl_r(v724, v655, v656);
									v726 = orr_r(v654, v724);
									v727 = bic_r(v657, v726);
									v728 = any(&v727);
									if v728 {
										(v733, v734) = (v727, v473);
										'l138: loop {
											'b152: {
												v735 = any(&v733);
												if v735 {
													v742 = cne_r(v734, splat(4294967295u32 as u32));
													v745 = and_r(v742, cne_r(v734, v466));
													v746 = and_r(v733, v745);
													v747 = any(&v746);
													if v747 {
														'b160: {
															v750 = fla((fp as u64).wrapping_add(13312), 80);
															v751 = (l64(a0)[first(&v746) & 7] as u64);
															v753 = eq64(a0, splat64(v751 as u64));
															v754 = bic_r(v746, v753);
															v755 = any(&v754);
															if v755 {
																i6c2bb3ea4d06efc4(cx, fp.wrapping_add(37376), v746, a0, v734);
																v759 = fla((fp as u64).wrapping_add(46080), 80);
																cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v746, 80);
																break 'b160;
															} else {
																i7f2369e7e182d623(cx, fp.wrapping_add(37376), v746, v751, v734);
																v763 = fla((fp as u64).wrapping_add(46080), 80);
																cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v746, 80);
																break 'b160;
															}
														}
														v767 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v768 = bsl_r(v746, v767, v734);
														v769 = bic_r(v746, v726);
														(v733, v734) = (v769, v768);
														continue 'l138;
													} else {
														break 'b152;
													}
												} else {
													break 'b152;
												}
											}
											'b162: {
												v738 = ceq_r(v734, v466);
												v739 = and_r(v727, v738);
												v740 = any(&v739);
												if v740 {
													v771 = bsl_r(v739, v473, v734);
													(v780, v781, v782, v783, v784, v785) = (v739, v771, splat(v15 as u32), v726, v655, v725);
													'l161: loop {
														'b174: {
															v786 = any(&v780);
															if v786 {
																v793 = cne_r(v781, v466);
																v794 = and_r(v780, v793);
																v795 = any(&v794);
																if v795 {
																	'b180: {
																		v798 = fla((fp as u64).wrapping_add(13312), 80);
																		v799 = fla((fp as u64).wrapping_add(15872), 80);
																		v800 = (l64(a0)[first(&v794) & 7] as u64);
																		v802 = eq64(a0, splat64(v800 as u64));
																		v803 = bic_r(v794, v802);
																		v804 = any(&v803);
																		if v804 {
																			i6c2bb3ea4d06efc4(cx, fp.wrapping_add(37376), v794, a0, v781);
																			v808 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		} else {
																			i7f2369e7e182d623(cx, fp.wrapping_add(37376), v794, v800, v781);
																			v812 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v794, 80);
																	v817 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v818 = bsl_r(v794, v817, v782);
																	v819 = i6d3c21a438f1aa19(cx, fp.wrapping_add(37376), v794, v798);
																	(v821, v822, v823, v824, v825) = (v794, 0u32, v783, v784, v785);
																	'l184: loop {
																		'b192: {
																			v826 = any(&v821);
																			if v826 {
																				v835 = clt_r(splat(v822 as u32), v819);
																				v836 = and_r(v821, v835);
																				v837 = any(&v836);
																				if v837 {
																					'b198: {
																						v841 = ne64(v613, splat64(0u64 as u64));
																						v842 = and_r(v836, v841);
																						v843 = any(&v842);
																						if v843 {
																							{ let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v842); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																							break 'b198;
																						} else {
																							break 'b198;
																						}
																					}
																					'b204: {
																						v850 = ieae7106f75742d92(cx, fp.wrapping_add(37376), v836, a0, v798, splat(v822 as u32));
																						v851 = ceq_r(v850, splat(4294967295u32 as u32));
																						v853 = orr_r(v851, cge_r(v850, v488));
																						v854 = v853;
																						v855 = bic_r(v836, v854);
																						v856 = any(&v855);
																						if v856 {
																							v858 = i60f2fe4cbb05ff56(cx, fp.wrapping_add(37376), v855, a0, v818, v850);
																							v860 = bsl_r(v855, ceq_r(v858, R([vdupq_n_u32(0); 2])), v853);
																							v863 = v860;
																							break 'b204;
																						} else {
																							v863 = v853;
																							break 'b204;
																						}
																					}
																					'b210: {
																						v864 = v863;
																						v865 = bic_r(v836, v864);
																						v866 = any(&v865);
																						if v866 {
																							v868 = i406f8b141bcbad15(cx, fp.wrapping_add(37376), v865, a0, a1, a2, v40, v466, v850);
																							v870 = bsl_r(v865, ceq_r(v868, R([vdupq_n_u32(0); 2])), v863);
																							v873 = v870;
																							break 'b210;
																						} else {
																							v873 = v863;
																							break 'b210;
																						}
																					}
																					'b218: {
																						v874 = v873;
																						v875 = bic_r(v836, v874);
																						v876 = any(&v875);
																						if v876 {
																							v878 = i9a40601f2ddaaa29(cx, fp.wrapping_add(37376), v875, a0, a1, a2, v40, v850, (-1i64 as i32));
																							v880 = bsl_r(v875, ceq_r(v878, R([vdupq_n_u32(0); 2])), v873);
																							v883 = v880;
																							break 'b218;
																						} else {
																							v883 = v873;
																							break 'b218;
																						}
																					}
																					'b225: {
																						v884 = v883;
																						v885 = and_r(v836, v884);
																						v886 = bic_r(v836, v885);
																						v887 = bic_r(v886, v823);
																						v888 = any(&v887);
																						if v888 {
																							v890 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v887, a0, a1, a2, v850, v502, a4, a5, v824);
																							v891 = bsl_r(v887, v890, v824);
																							if a3 {
																								v900 = bsl_r(v887, v890, v825);
																								v901 = orr_r(v823, v887);
																								(v894, v895, v896) = (v901, v891, v900);
																								break 'b225;
																							} else {
																								(v894, v895, v896) = (v823, v891, v825);
																								break 'b225;
																							}
																						} else {
																							(v894, v895, v896) = (v823, v824, v825);
																							break 'b225;
																						}
																					}
																					v897 = bic_r(v836, v894);
																					v898 = any(&v897);
																					if v898 {
																						v904 = v822.wrapping_add(1u32);
																						(v821, v822, v823, v824, v825) = (v897, v904, v894, v895, v896);
																						continue 'l184;
																					} else {
																						(v828, v829, v830) = (v894, v895, v896);
																						break 'b192;
																					}
																				} else {
																					(v828, v829, v830) = (v823, v824, v825);
																					break 'b192;
																				}
																			} else {
																				(v828, v829, v830) = (v823, v824, v825);
																				break 'b192;
																			}
																		}
																		v831 = bic_r(v794, v828);
																		v832 = bsl_r(v831, v818, v781);
																		(v780, v781, v782, v783, v784, v785) = (v831, v832, v818, v828, v829, v830);
																		continue 'l161;
																	}
																} else {
																	break 'b174;
																}
															} else {
																break 'b174;
															}
														}
														v788 = bic_r(v739, v783);
														v789 = bsl_r(v788, v784, v785);
														v790 = orr_r(v783, v788);
														(v774, v775, v776) = (v790, v784, v789);
														break 'b162;
													}
												} else {
													(v774, v775, v776) = (v726, v655, v725);
													break 'b162;
												}
											}
											v777 = bic_r(v727, v774);
											v778 = any(&v777);
											if v778 {
												(v909, v910, v911, v912, v913) = (v777, 0u32, v774, v775, v776);
												'l175: loop {
													'b183: {
														v914 = any(&v909);
														if v914 {
															v923 = clt_r(splat(v910 as u32), v488);
															v924 = and_r(v909, v923);
															v925 = any(&v924);
															if v925 {
																'b189: {
																	v929 = ne64(v613, splat64(0u64 as u64));
																	v930 = and_r(v924, v929);
																	v931 = any(&v930);
																	if v931 {
																		{ let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v930); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																		break 'b189;
																	} else {
																		break 'b189;
																	}
																}
																'b197: {
																	v938 = i60f2fe4cbb05ff56(cx, fp.wrapping_add(37376), v924, a0, v466, splat(v910 as u32));
																	v939 = ceq_r(v938, R([vdupq_n_u32(0); 2]));
																	v940 = v939;
																	v941 = bic_r(v924, v940);
																	v942 = any(&v941);
																	if v942 {
																		v944 = i60f2fe4cbb05ff56(cx, fp.wrapping_add(37376), v941, a0, v473, splat(v910 as u32));
																		v945 = bsl_r(v941, v944, v939);
																		v948 = v945;
																		break 'b197;
																	} else {
																		v948 = v939;
																		break 'b197;
																	}
																}
																'b203: {
																	v949 = v948;
																	v950 = bic_r(v924, v949);
																	v951 = any(&v950);
																	if v951 {
																		v953 = i406f8b141bcbad15(cx, fp.wrapping_add(37376), v950, a0, a1, a2, v40, v466, splat(v910 as u32));
																		v955 = bsl_r(v950, ceq_r(v953, R([vdupq_n_u32(0); 2])), v948);
																		v958 = v955;
																		break 'b203;
																	} else {
																		v958 = v948;
																		break 'b203;
																	}
																}
																'b209: {
																	v959 = v958;
																	v960 = bic_r(v924, v959);
																	v961 = any(&v960);
																	if v961 {
																		v963 = i9a40601f2ddaaa29(cx, fp.wrapping_add(37376), v960, a0, a1, a2, v40, splat(v910 as u32), (-1i64 as i32));
																		v965 = bsl_r(v960, ceq_r(v963, R([vdupq_n_u32(0); 2])), v958);
																		v968 = v965;
																		break 'b209;
																	} else {
																		v968 = v958;
																		break 'b209;
																	}
																}
																'b217: {
																	v969 = v968;
																	v970 = and_r(v924, v969);
																	v971 = bic_r(v924, v970);
																	v972 = bic_r(v971, v911);
																	v973 = any(&v972);
																	if v973 {
																		v975 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v972, a0, a1, a2, splat(v910 as u32), v502, a4, a5, v912);
																		v976 = bsl_r(v972, v975, v912);
																		if a3 {
																			v985 = bsl_r(v972, v975, v913);
																			v986 = orr_r(v911, v972);
																			(v979, v980, v981) = (v986, v976, v985);
																			break 'b217;
																		} else {
																			(v979, v980, v981) = (v911, v976, v913);
																			break 'b217;
																		}
																	} else {
																		(v979, v980, v981) = (v911, v912, v913);
																		break 'b217;
																	}
																}
																v982 = bic_r(v924, v979);
																v983 = any(&v982);
																if v983 {
																	v989 = v910.wrapping_add(1u32);
																	(v909, v910, v911, v912, v913) = (v982, v989, v979, v980, v981);
																	continue 'l175;
																} else {
																	(v916, v917, v918) = (v979, v980, v981);
																	break 'b183;
																}
															} else {
																(v916, v917, v918) = (v911, v912, v913);
																break 'b183;
															}
														} else {
															(v916, v917, v918) = (v911, v912, v913);
															break 'b183;
														}
													}
													v919 = bic_r(v777, v916);
													v920 = bsl_r(v919, v917, v918);
													v60 = v920;
													break 'b5;
												}
											} else {
												v60 = v776;
												break 'b5;
											}
										}
									} else {
										v60 = v725;
										break 'b5;
									}
								} else {
									v60 = v656;
									break 'b5;
								}
							}
						} else {
							v60 = v533;
							break 'b5;
						}
					} else {
						v60 = v453;
						break 'b5;
					}
				} else {
					v60 = v357;
					break 'b5;
				}
			} else {
				v60 = v91;
				break 'b5;
			}
		} else {
			v60 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v60;
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2cd734d70fdb7109(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(40u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = i837cb1af4a11ec0d(cx, fp.wrapping_add(1536), v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = i837cb1af4a11ec0d(cx, fp.wrapping_add(1536), v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i4cbbf40e2258fb44(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

