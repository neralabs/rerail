//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `rr_string`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1f54933bd693d56c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b3: {
		v2 = k;
		v14 = fla((fp as u64).wrapping_add(1536), 24);
		v15 = (fp as u64).wrapping_add(1536);
		v16 = (fp as u64).wrapping_add(5120);
		i1a727ddf59fd42ee(cx, fp.wrapping_add(3584), v2, a0, a1, v15.wrapping_sub(v16));
		v20 = ld_u64(((fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
		v22 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
		v24 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
		v25 = i16be3bd6569fe594(cx, fp.wrapping_add(4608), v2, a0, a1);
		v27 = cne_r(and_r(v25, splat(65535u32 as u32)), splat(46u32 as u32));
		v30 = orr_r(v27, clt_r(sub_r(v24, v22), splat(2u32 as u32)));
		v31 = v30;
		v32 = bic_r(v2, v31);
		v35 = lda_u8_o(add64(v20, cat_w(v22, R([vdupq_n_u32(0); 2]))), v32);
		v38 = orr_r(v30, cne_r(v35, splat((34i64 as i32) as u32)));
		v39 = v38;
		v40 = bic_r(v2, v39);
		v41 = sub_r(v24, splat(1u32 as u32));
		v44 = lda_u8_o(add64(v20, cat_w(v41, R([vdupq_n_u32(0); 2]))), v40);
		v48 = orr_r(v38, cne_r(v44, splat((34i64 as i32) as u32)));
		v49 = and_r(v2, v48);
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			v53 = fla((fp as u64).wrapping_add(2304), 24);
			zrob((fp as u64).wrapping_add(2304), &v50, 24);
			stj_u64(v50, v20, |j| (((fp as u64).wrapping_add(2304)).wrapping_add(j as u64 * 24)) as *mut u8);
			v56 = fla((fp as u64).wrapping_add(2312), 24);
			stj_u32(v50, add_r(v22, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(2312)).wrapping_add(j as u64 * 24)) as *mut u8);
			v59 = fla((fp as u64).wrapping_add(2316), 24);
			stj_u32(v50, v41, |j| (((fp as u64).wrapping_add(2316)).wrapping_add(j as u64 * 24)) as *mut u8);
			v61 = fla((fp as u64).wrapping_add(2320), 24);
			stj_u8(v50, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(2320)).wrapping_add(j as u64 * 24)) as *mut u8);
			{ let f = at((fp as u64).wrapping_add(2304), iota(0), 24); core::ptr::copy(f[first(&v50) & 7] as *const u8, (a2 as u64) as *mut u8, 24); }
			v64 = i57bfd5fc7e788f6f(cx, fp.wrapping_add(3584), v50, v53);
			v65 = bsl_r(v50, v64, splat(if false { u32::MAX } else { 0 }));
			v68 = v65;
			break 'b3;
		} else {
			v68 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v68;
}

/// `row_is`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1f8bddc460262150(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v26: R<2>;
	let mut v46: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v14 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32_o(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(splat(v19 as u32), v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i0e3adb03cd4f352b(cx, fp.wrapping_add(11264), v31, a1, a2, splat(v19 as u32));
					v36 = icfa6e4b132185e57(cx, fp.wrapping_add(11264), v31, a0, a3, splat(v19 as u32));
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v19.wrapping_add(1u32);
						(v18, v19, v20, v21) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1fe86809b7d07bf1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v50: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v50 = 1u32;
			break 'b3;
		} else {
			v25 = (a2.wrapping_shr(32u64 as u32) as u32);
			v28 = (v25 & v17.wrapping_add(((18446744073709551615u64 as u32))));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v43 = (((a0.wrapping_add(((v38.wrapping_add(v28.wrapping_shl(3u32 as u32)) as u64))) as u64)) as *const u64).read_unaligned();
			v44 = ieb22fd9d8f90b681(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			if ((((((((v43 & v44)) == v44)) as i32)) != (0i64 as i32))) {
				v50 = 1u32;
				break 'b3;
			} else {
				v50 = 0u32;
				break 'b3;
			}
		}
	}
	return v50;
}

/// `ch_reads_none`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2062e4fffd7e9367(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	'b5: {
		v2 = k;
		v5 = (l64(a0)[first(&v2) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v2, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u32(add64(a0, splat64(436u64 as u64)), v2);
			v14 = eq64(a1, cat_w(v12, R([vdupq_n_u32(0); 2])));
			v15 = v14;
			v16 = bic_r(v2, v15);
			v17 = any(&v16);
			if v17 {
				v24 = lda_u32(add64(a0, splat64(440u64 as u64)), v16);
				v27 = bsl_r(v16, eq64(a1, cat_w(v24, R([vdupq_n_u32(0); 2]))), v14);
				v21 = v27;
				break 'b5;
			} else {
				v21 = v14;
				break 'b5;
			}
		} else {
			v19 = idff7c0156381402a(cx, fp.wrapping_add(0), v2, v5, a1);
			v21 = v19;
			break 'b5;
		}
	}
	return v21;
}

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i20653ffa4592df72(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32, a4: u64) {
	let mut v2: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v46 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
		v47 = bic_r(v43, v46);
		v49 = bsl_r(v43, bsl_r(v47, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v50 = any(&v43);
		if v50 {
			v52 = sub_r(a1, splat(v30 as u32));
			v55 = bsl_r(v43, bsl_r(v47, sub_r(v52, splat(v32 as u32)), v52), splat(0u32 as u32));
			v58 = v55;
			break 'b3;
		} else {
			v58 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v59 = (v34 == 2u32);
		if v59 {
			v61 = a3.wrapping_shl(12u32 as u32);
			v64 = v61;
			break 'b6;
		} else {
			v64 = 0u32;
			break 'b6;
		}
	}
	'b11: {
		if v59 {
			v66 = v36.wrapping_sub(v64);
			if ((4096u32 < v66)) {
				v70 = 4096u32;
				break 'b11;
			} else {
				v70 = v66;
				break 'b11;
			}
		} else {
			v70 = v36;
			break 'b11;
		}
	}
	v71 = v64.checked_div(128u32).unwrap_or(0);
	v77 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), splat(v71 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v78 = fla((fp as u64).wrapping_add(5120), 32);
	v79 = add64(splat64(a4 as u64), v78);
	stj_u32(v2, v49, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v58, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v64 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v70 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v77, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i207d10ade60158e1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v40: R<2>;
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
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(a2)[first(&v36) & 7] as u32);
			v38 = ic07582859f682a39(cx, fp.wrapping_add(3072), v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `clif_f17_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i20b59d901d3af00d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v58: R<4>;
	'b3: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v34 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v38 = lo::<2, 4>(shr64(mul64(v29, cat_w(v34, R([vdupq_n_u32(0); 2]))), (35u64 as u32) % 64));
			v43 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v47 = shl64(cat_w(add_r(v43, mul_r(v38, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v52 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v56 = orr_r(v47, cat_w(sub_r(a3, mul_r(v38, v52)), R([vdupq_n_u32(0); 2])));
			v60 = v56;
			break 'b3;
		} else {
			v58 = i29481d0693e6c576(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i20ba999b8d12da08(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (fp as u64).wrapping_add(12032);
		v10 = (fp as u64).wrapping_add(31744);
		icd566750d73a3ea2(cx, fp.wrapping_add(17408), v0, a0, a1, a2, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = if4efe24dd03617c6(cx, fp.wrapping_add(17408), v0, a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i20cb4b03ab2a1831(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: R<2>, a4: u32, a5: u64) {
	let mut v7: R<2>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: u32;
	let mut v62: i64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v77: u64;
	let mut v78: i64;
	let mut v79: R<4>;
	let mut v80: i64;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v75: R<2>;
	let mut v105: u32;
	let mut v95: R<2>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v117: R<4>;
	let mut v120: u32;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v167: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v182: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v175: R<4>;
	let mut v179: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = ia16a2e87b04ca48e(cx, fp.wrapping_add(12800), v7, a1);
	(v26, v27) = (v7, 0u32);
	'l1: loop {
		v28 = any(&v26);
		if v28 {
			v31 = clt_r(splat(v27 as u32), v24);
			v32 = and_r(v26, v31);
			v33 = any(&v32);
			if v33 {
				'b8: {
					v36 = add_r(splat(v27 as u32), a3);
					v38 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v39 = (v38 as u32);
					v41 = clt_r(v36, v24);
					v42 = and_r(v32, v41);
					v43 = bic_r(v32, v41);
					v44 = any(&v42);
					if v44 {
						v47 = ia30c66715808f4d8(cx, fp.wrapping_add(12800), v42, a1, v36, splat(a2 as u32));
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat64(v16 as u64);
						break 'b8;
					}
				}
				'b11: {
					v51 = bsl_w(v43, splat64((0i64 as i64) as u64), v50);
					v52 = (v39 == 3u32);
					if v52 {
						v57 = splat(if v52 { u32::MAX } else { 0 });
						break 'b11;
					} else {
						'b18: {
							v55 = (v39 == 1u32);
							if v55 {
								'b20: {
									v68 = cge_r(v36, v24);
									v69 = v68;
									v70 = bic_r(v32, v69);
									v71 = any(&v70);
									if v71 {
										v77 = a0.wrapping_add(24u64);
										v78 = (((v77 as u64)) as *const i64).read_unaligned();
										v79 = sub64(v51, splat64(v78 as u64));
										v80 = (((v77 as u64)) as *const i64).read_unaligned();
										v81 = ge64s(v51, splat64(v80 as u64));
										v83 = and_r(v81, ge64s(v79, splat64((0i64 as i64) as u64)));
										v86 = and_r(v83, lt64s(v79, splat64((4096i64 as i64) as u64)));
										v87 = bic_r(v70, v86);
										v91 = bsl_r(v70, cne_r(bsl_r(v87, splat(4294967295u32 as u32), (lo::<2, 4>(v79))), splat(4294967295u32 as u32)), v68);
										v94 = v91;
										break 'b20;
									} else {
										v94 = v68;
										break 'b20;
									}
								}
								v95 = bsl_r(v32, v94, splat(if v55 { u32::MAX } else { 0 }));
								v74 = v95;
								break 'b18;
							} else {
								v74 = splat(if v55 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						v75 = bsl_r(v32, v74, splat(if v52 { u32::MAX } else { 0 }));
						v57 = v75;
						break 'b11;
					}
				}
				'b19: {
					v58 = v57;
					v59 = bic_r(v32, v58);
					v61 = i1cdab0de58b05550(cx, fp.wrapping_add(12800), v32, bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					v62 = (a5 as i64);
					v64 = ceq_r(a3, splat(0u32 as u32));
					v65 = and_r(v32, v64);
					v66 = any(&v65);
					if v66 {
						((((((v62 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v61);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b29: {
					v105 = ((((((v62 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
					if ((v105 != 0u32)) {
						'b27: {
							if v44 {
								v113 = ib4d9e257f60f4a69(cx, fp.wrapping_add(12800), v42, a0, v51);
								v116 = v113;
								break 'b27;
							} else {
								v116 = splat64(v21 as u64);
								break 'b27;
							}
						}
						v117 = bsl_w(v43, splat64(0u64 as u64), v116);
						v120 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(12800), v32, (lo::<2, 4>(and_r(v117, splat64(65535u64 as u64)))), a3, a4, a5);
						v123 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(12800), v32, (lo::<2, 4>(shr64(v117, (16u64 as u32) % 64))), a3, a4, a5);
						v125 = eq64(v117, splat64(1u64 as u64));
						v126 = bic_r(v32, v125);
						v128 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(12800), v32, bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						if v66 {
							v130 = sub_r(v24, splat(v27 as u32));
							v132 = clt_r(v130, splat(a4 as u32));
							v133 = bic_r(v65, v132);
							v135 = cat_w(bsl_r(v133, splat(a4 as u32), v130), R([vdupq_n_u32(0); 2]));
							v136 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v136 as u64), v135))[last(&v65)] as u64));
							if ((v39 == 1u32)) {
								v142 = a0.wrapping_add(40u64);
								v143 = (v120 as u64);
								v146 = v143.wrapping_add((((v123 as u64)).wrapping_shl(16u64 as u32)));
								v147 = (((v142 as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v147.wrapping_add(v146));
								v150 = a0.wrapping_add(32u64);
								v151 = (v128 as u64);
								v152 = (((v150 as u64)) as *const u64).read_unaligned();
								(((v150 as u64)) as *mut u64).write_unaligned(v152.wrapping_add(v151));
								break 'b29;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					} else {
						if v66 {
							v159 = clt_r(sub_r(v24, splat(v27 as u32)), splat(a4 as u32));
							v160 = bic_r(v65, v159);
							v162 = bsl_r(v160, splat(v27.wrapping_add(a4) as u32), v24);
							(v165, v166) = (v65, v27);
							'l28: loop {
								v167 = any(&v165);
								if v167 {
									v170 = clt_r(splat(v166 as u32), v162);
									v171 = and_r(v165, v170);
									v172 = any(&v171);
									if v172 {
										v175 = ia30c66715808f4d8(cx, fp.wrapping_add(22528), v171, a1, splat(v166 as u32), splat(a2 as u32));
										ie7dca987b0db485d(cx, fp.wrapping_add(22528), v171, a0, v175, 1u64);
										if v172 {
											v179 = v166.wrapping_add(1u32);
											(v165, v166) = (v171, v179);
											continue 'l28;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					}
				}
				if v33 {
					v182 = v27.wrapping_add(a4);
					(v26, v27) = (v32, v182);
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

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i20dca0bc54e6f52c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i17b65c16279d88c6(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = ia5ee5be4c39949ac(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i20fba189e473f9b1(cx: Cx) {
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
	iff56f6ebddc6ce16(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `row_before`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2130a8cbc8a118c0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v24: u8;
	let mut v25: u32;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		if ((0u32 < v13)) {
			(v18, v19, v20, v21) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				v24 = (((base_on(&v18, (v15.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v25 = (v24 as u32);
				v26 = i43a38651d2516e75(cx, fp.wrapping_add(7168), v18, a0, a1, v25);
				v27 = i43a38651d2516e75(cx, fp.wrapping_add(7168), v18, a2, a3, v25);
				v29 = ne64(v26, v27);
				v30 = and_r(v18, v29);
				v32 = bsl_r(v30, lt64s(v26, v27), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v19.wrapping_add(1u32);
					if v35 {
						if ((v44 < v13)) {
							(v18, v19, v20, v21) = (v34, v44, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v7, splat(if v11 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v1, v37);
	return bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v38);
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i218208c1d502d38c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v35: R<2>;
	let mut v39: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v42: R<2>;
	'b3: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v18 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
		v20 = ceq_r(v18, splat(17u32 as u32));
		v21 = and_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ie097921b244d554d(cx, fp.wrapping_add(1536), v21, a0, a1, a2, a3);
			(v27, v28) = (v21, v24);
			break 'b3;
		} else {
			(v27, v28) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b7: {
		v29 = bic_r(v3, v27);
		v30 = any(&v29);
		if v30 {
			v32 = i269291baf04b69a6(cx, fp.wrapping_add(3584), v29, a0, a1, a2, a3);
			(v37, v38) = (v29, v32);
			'l6: loop {
				'b12: {
					v39 = any(&v37);
					if v39 {
						v47 = ne64(and_r(v38, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v48 = and_r(v37, v47);
						v49 = any(&v48);
						if v49 {
							v53 = i269291baf04b69a6(cx, fp.wrapping_add(3584), v48, a0, a1, a2, (lo::<2, 4>(v38)));
							v54 = bsl_w(v48, v53, v38);
							(v37, v38) = (v48, v54);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_r(v29, (lo::<2, 4>(v38)), v28);
				v35 = v42;
				break 'b7;
			}
		} else {
			v35 = v28;
			break 'b7;
		}
	}
	return v35;
}

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2194e14716ccf839(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i5057326aec86a72b(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `sk_label_slot`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i21ecbe912dbc3c6c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v24: bool;
	let mut v33: i64;
	let mut v34: bool;
	let mut v37: bool;
	let mut v26: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: bool;
	let mut v49: i64;
	let mut v50: bool;
	let mut v53: bool;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v13 = ((v11 as u32)).wrapping_sub(1u32);
		v15 = ic284b7d0f97dad70(cx, fp.wrapping_add(2560), v1, 0u64, 0u32, ((a1 as u64)));
		v17 = (((v15 as u32)) & v13);
		v18 = a0.wrapping_add(18768u64);
		v22 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
		v23 = (((v22 as u64)) as *const i64).read_unaligned();
		v24 = (v23 != (-1i64 as i64));
		if v24 {
			v33 = (((v22 as u64)) as *const i64).read_unaligned();
			v34 = (v33 != a1);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v24;
			break 'b3;
		}
	}
	'b7: {
		if v37 {
			v26 = v17;
			'l6: loop {
				v28 = (v26.wrapping_add(1u32) & v13);
				v29 = any(&v1);
				if v29 {
					'b12: {
						v44 = v18.wrapping_add((((v28 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						v46 = (v45 != (-1i64 as i64));
						if v46 {
							v49 = (((v44 as u64)) as *const i64).read_unaligned();
							v50 = (v49 != a1);
							v53 = v50;
							break 'b12;
						} else {
							v53 = v46;
							break 'b12;
						}
					}
					if v53 {
						v26 = v28;
						continue 'l6;
					} else {
						v31 = v28;
						break 'b7;
					}
				} else {
					v31 = v28;
					break 'b7;
				}
			}
		} else {
			v31 = v17;
			break 'b7;
		}
	}
	return v31;
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i21f7746d93b2557d(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v110: u64;
	let mut v111: u64;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v167: u64;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v187: u64;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v208: R<4>;
	let mut v209: u64;
	let mut v210: u64;
	let mut v216: R<4>;
	let mut v217: u64;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v222: u64;
	let mut v223: u64;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: R<4>;
	let mut v236: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(144896);
	ifda0216f638d56dc(cx, fp.wrapping_add(128000), v6, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v6) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = ic2c17aa8155b9af3(cx, fp.wrapping_add(128000), v6, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = ib9bd12cf59c960a7(cx, fp.wrapping_add(128000), v6, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = fla((fp as u64).wrapping_add(19968), 216);
					v110 = (fp as u64).wrapping_add(19968);
					v111 = (fp as u64).wrapping_add(147968);
					i611b8821592718e6(cx, fp.wrapping_add(128000), v106, v56, v71, v74, true, v110.wrapping_sub(v111));
					v115 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = v71.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = if4efe24dd03617c6(cx, fp.wrapping_add(128000), v106, v56, v119);
					v121 = fla((fp as u64).wrapping_add(33792), 64);
					v122 = (fp as u64).wrapping_add(33792);
					v123 = (fp as u64).wrapping_add(131072);
					i4f9879bb9be50fdf(cx, fp.wrapping_add(128000), v106, v120, v117, v122.wrapping_sub(v123));
					v127 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v128 = (((v118 as u64)) as *const u32).read_unaligned();
					v129 = if4efe24dd03617c6(cx, fp.wrapping_add(128000), v106, v56, v128);
					v131 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v132 = if4efe24dd03617c6(cx, fp.wrapping_add(128000), v106, v56, v131);
					v133 = fla((fp as u64).wrapping_add(128000), 64);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v106, 64);
					v135 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v137 = lda_u32_o(add64(v135, splat64(4u64 as u64)), v106);
					v138 = fla((fp as u64).wrapping_add(38144), 104);
					v139 = (fp as u64).wrapping_add(38144);
					v140 = (fp as u64).wrapping_add(154112);
					i8a87e6dde98c91d8(cx, fp.wrapping_add(128000), v106, splat64(v132 as u64), v109, v137, v139.wrapping_sub(v140));
					v144 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v146 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v148 = lda_u32_o(add64(v127, splat64(36u64 as u64)), v106);
					v150 = cne_r(v148, splat(0u32 as u32));
					v151 = bic_r(v106, v150);
					v152 = bsl_r(v151, v144, v146);
					v153 = iab4a93066d678170(cx, fp.wrapping_add(128000), v106, v115);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v106, 64);
					v155 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v157 = lda_u32_o(add64(v155, splat64(4u64 as u64)), v106);
					v160 = clt_r(v97, mul_r(v153, v157));
					v161 = and_r(v106, v160);
					v162 = any(&v161);
					if v162 {
						v165 = fla((fp as u64).wrapping_add(45056), 480);
						v166 = (fp as u64).wrapping_add(45056);
						v167 = (fp as u64).wrapping_add(165376);
						i52e5fc766ded875a(cx, fp.wrapping_add(128000), v161, v109, splat64(v129 as u64), v166.wrapping_sub(v167));
						i57452d6763f8195b(cx, fp.wrapping_add(128000), v161, v109, splat64(v129 as u64), v165, v97);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v106, 64);
					v174 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v176 = lda_u32_o(add64(v174, splat64(0u64 as u64)), v106);
					v178 = clt_r(v97, v176);
					v179 = and_r(v106, v178);
					v180 = any(&v179);
					if v180 {
						i1587315778fbd8e4(cx, fp.wrapping_add(128000), v179, v109, v121, splat64(v129 as u64), v97);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v185 = fla((fp as u64).wrapping_add(60416), 216);
					v186 = (fp as u64).wrapping_add(60416);
					v187 = (fp as u64).wrapping_add(143872);
					i058ed2e033d09dab(cx, fp.wrapping_add(128000), v106, v109, v186.wrapping_sub(v187));
					v190 = ld_u32(((fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
					v191 = fla((fp as u64).wrapping_add(67328), 216);
					v192 = (fp as u64).wrapping_add(67328);
					i058ed2e033d09dab(cx, fp.wrapping_add(128000), v106, v109, v192.wrapping_sub(v187));
					v196 = ld_u32(((fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v197 = add_r(v190, v196);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v106, 64);
					v199 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v201 = lda_u32_o(add64(v199, splat64(4u64 as u64)), v106);
					v204 = clt_r(v97, mul_r(v197, v201));
					v205 = and_r(v106, v204);
					v206 = any(&v205);
					if v206 {
						v208 = fla((fp as u64).wrapping_add(74240), 480);
						v209 = (fp as u64).wrapping_add(74240);
						v210 = (fp as u64).wrapping_add(165376);
						i52e5fc766ded875a(cx, fp.wrapping_add(128000), v205, v109, splat64(v129 as u64), v209.wrapping_sub(v210));
						i6c99cff0cdf90e06(cx, fp.wrapping_add(128000), v205, splat64(v129 as u64), v138, v208, v152, v97);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v216 = fla((fp as u64).wrapping_add(89600), 216);
				v217 = (fp as u64).wrapping_add(89600);
				i058ed2e033d09dab(cx, fp.wrapping_add(128000), v106, v109, v217.wrapping_sub(v187));
				v220 = ld_u32(((fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
				v221 = fla((fp as u64).wrapping_add(96512), 480);
				v222 = (fp as u64).wrapping_add(96512);
				v223 = (fp as u64).wrapping_add(165376);
				i52e5fc766ded875a(cx, fp.wrapping_add(128000), v106, v109, splat64(v129 as u64), v222.wrapping_sub(v223));
				v227 = ld_u32(((fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v231 = clt_r(v97, mul_r(v220, add_r(v227, splat(1u32 as u32))));
				v232 = and_r(v106, v231);
				v233 = any(&v232);
				if v233 {
					v235 = fla((fp as u64).wrapping_add(111872), 480);
					v236 = (fp as u64).wrapping_add(111872);
					i52e5fc766ded875a(cx, fp.wrapping_add(128000), v232, v109, splat64(v129 as u64), v236.wrapping_sub(v223));
					icf5fc4b285031289(cx, fp.wrapping_add(128000), v232, splat64(v129 as u64), v138, v235, v152, v97);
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

/// `wv_proposed`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i226d508d189ca9c2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v88: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v157: R<4>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v155: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v182: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v184: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v185: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: u64;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: u64;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: u64;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v266: u64;
	let mut v267: u64;
	let mut v271: u64;
	let mut v272: u64;
	let mut v281: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a4)[first(&v2) & 7] as u64);
		v30 = eq64(a4, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v2);
				v37 = add64(a0, splat64(176u64 as u64));
				v38 = lda_u64(v37, v2);
				v42 = lda_u32_o(add64(v38, cat_w(add_r(a3, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v43 = i8096fd2ab1584026(cx, fp.wrapping_add(63488), v2, v36, v42);
				v44 = lda_u64(v37, v2);
				v48 = lda_u32_o(add64(v44, cat_w(add_r(a3, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v50 = and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v51 = lda_u64(v37, v2);
				v52 = lda_u64(v35, v2);
				v53 = add64(a0, splat64(192u64 as u64));
				v54 = lda_u64(v53, v2);
				v55 = add64(a0, splat64(200u64 as u64));
				v56 = lda_u64(v37, v2);
				v58 = cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]));
				v60 = lda_u32_o(add64(v56, v58), v2);
				v61 = (l64(v51)[first(&v2) & 7] as u64);
				v63 = eq64(v51, splat64(v61 as u64));
				v64 = bic_r(v2, v63);
				v65 = orr_r(v27, v64);
				v66 = (l64(v52)[first(&v2) & 7] as u64);
				v68 = eq64(v52, splat64(v66 as u64));
				v69 = bic_r(v2, v68);
				v70 = orr_r(v65, v69);
				v71 = (l64(v54)[first(&v2) & 7] as u64);
				v73 = eq64(v54, splat64(v71 as u64));
				v74 = bic_r(v2, v73);
				v75 = orr_r(v70, v74);
				v76 = (l64(v55)[first(&v2) & 7] as u64);
				v78 = eq64(v55, splat64(v76 as u64));
				v79 = bic_r(v2, v78);
				v80 = orr_r(v75, v79);
				v81 = any(&v80);
				if v81 {
					v87 = (fp as u64).wrapping_add(11008);
					v88 = (fp as u64).wrapping_add(82432);
					id9593beec4cf73cf(cx, fp.wrapping_add(63488), v2, a0, v51, v52, v54, v55, v60, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32), v87.wrapping_sub(v88));
					break 'b6;
				} else {
					v92 = (fp as u64).wrapping_add(11008);
					v93 = (fp as u64).wrapping_add(82432);
					i8193ff3ad7856932(cx, fp.wrapping_add(63488), v2, v24, v61, v66, v71, v76, v60, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v92.wrapping_sub(v93));
					break 'b6;
				}
			}
			v97 = fla((fp as u64).wrapping_add(11008), 280);
			v98 = lda_u64(v53, v2);
			v99 = lda_u64(v53, v2);
			v101 = lda_u32_o(add64(v99, splat64(324u64 as u64)), v2);
			v108 = lda_u32_o(add64(v98, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v101, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v110 = i63b3479e9d4ebe54(cx, fp.wrapping_add(63488), v2, v97, a1, v43, v50, v108);
			v112 = ceq_r(v110, splat(4294967295u32 as u32));
			v113 = and_r(v2, v112);
			v114 = bic_r(v2, v113);
			v115 = any(&v114);
			if v115 {
				v117 = ceq_r(v50, splat(4u32 as u32));
				v118 = lda_u64(v35, v114);
				v125 = lda_u32_o(add64(v118, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v114);
				v126 = ceq_r(v125, splat(4294967295u32 as u32));
				v128 = and_r(v117, v126);
				v129 = and_r(v114, v128);
				v130 = orr_r(v113, v129);
				v131 = bic_r(v114, v130);
				v132 = any(&v131);
				if v132 {
					'b15: {
						v135 = v117;
						v136 = and_r(v131, v135);
						v137 = bic_r(v131, v135);
						v138 = any(&v136);
						if v138 {
							v141 = v126;
							v142 = bic_r(v136, v141);
							v143 = any(&v142);
							if v143 {
								'b19: {
									v157 = fla((fp as u64).wrapping_add(69376), 80);
									v158 = (l64(a0)[first(&v142) & 7] as u64);
									v160 = eq64(a0, splat64(v158 as u64));
									v161 = bic_r(v142, v160);
									v162 = any(&v161);
									if v162 {
										v165 = (fp as u64).wrapping_add(69376);
										v166 = (fp as u64).wrapping_add(81408);
										i2e24687f1d87f898(cx, fp.wrapping_add(72704), v142, a0, v125, v165.wrapping_sub(v166));
										break 'b19;
									} else {
										v170 = (fp as u64).wrapping_add(69376);
										v171 = (fp as u64).wrapping_add(81408);
										i561c043f70141061(cx, fp.wrapping_add(72704), v142, v158, v125, v170.wrapping_sub(v171));
										break 'b19;
									}
								}
								v176 = ld_u32(((fp as u64).wrapping_add(69376).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v177 = bsl_r(v142, v176, splat(0u32 as u32));
								v146 = v177;
								break 'b15;
							} else {
								v146 = splat(0u32 as u32);
								break 'b15;
							}
						} else {
							v146 = splat(v22 as u32);
							break 'b15;
						}
					}
					v147 = bsl_r(v137, splat(0u32 as u32), v146);
					v148 = fla((fp as u64).wrapping_add(29952), 368);
					v149 = fla((fp as u64).wrapping_add(41728), 368);
					v150 = (fp as u64).wrapping_add(41728);
					v151 = (fp as u64).wrapping_add(98304);
					iab8beb94512bc74b(cx, fp.wrapping_add(63488), v131, v97, a1, a3, v43, v110, v150.wrapping_sub(v151));
					cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(41728), &v131, 368);
					v155 = i2e1b802965550f52(cx, fp.wrapping_add(63488), v131, v148);
					(v179, v180, v181) = (v131, v155, splat(0u32 as u32));
					'l18: loop {
						'b24: {
							v182 = any(&v179);
							if v182 {
								v188 = cne_r(v180, splat(4294967295u32 as u32));
								v189 = and_r(v179, v188);
								v190 = any(&v189);
								if v190 {
									'b29: {
										v193 = and_r(v189, v135);
										v194 = any(&v193);
										if v194 {
											'b30: {
												v197 = cge_r(v180, v147);
												v198 = v197;
												v199 = bic_r(v193, v198);
												v200 = any(&v199);
												if v200 {
													v210 = if8d7f35e6233eace(cx, fp.wrapping_add(63488), v199, a0, v125, v180);
													v212 = bsl_r(v199, ceq_r(v210, R([vdupq_n_u32(0); 2])), v197);
													v215 = v212;
													break 'b30;
												} else {
													v215 = v197;
													break 'b30;
												}
											}
											v216 = bsl_r(v193, v215, v117);
											v203 = v216;
											break 'b29;
										} else {
											v203 = v117;
											break 'b29;
										}
									}
									'b35: {
										v204 = v203;
										v205 = and_r(v189, v204);
										v206 = bic_r(v189, v205);
										v207 = bic_r(v206, v130);
										v208 = any(&v207);
										if v208 {
											v218 = i9f81ce86b799d00d(cx, fp.wrapping_add(63488), v207, v97, a1, a3, v43, v110, v180);
											v220 = ceq_r(v218, R([vdupq_n_u32(0); 2]));
											v221 = and_r(v207, v220);
											v222 = orr_r(v205, v221);
											v223 = bic_r(v207, v222);
											v224 = bic_r(v223, v130);
											v225 = any(&v224);
											if v225 {
												'b40: {
													v232 = lda_u64(v37, v224);
													v233 = lda_u64(v35, v224);
													v234 = lda_u64(v53, v224);
													v235 = lda_u64(v37, v224);
													v237 = lda_u32(add64(v235, v58), v224);
													v238 = fla((fp as u64).wrapping_add(53760), 280);
													v239 = (l64(a0)[first(&v224) & 7] as u64);
													v241 = eq64(a0, splat64(v239 as u64));
													v242 = bic_r(v224, v241);
													v243 = (l64(v232)[first(&v224) & 7] as u64);
													v245 = eq64(v232, splat64(v243 as u64));
													v246 = bic_r(v224, v245);
													v247 = orr_r(v242, v246);
													v248 = (l64(v233)[first(&v224) & 7] as u64);
													v250 = eq64(v233, splat64(v248 as u64));
													v251 = bic_r(v224, v250);
													v252 = orr_r(v247, v251);
													v253 = (l64(v234)[first(&v224) & 7] as u64);
													v255 = eq64(v234, splat64(v253 as u64));
													v256 = bic_r(v224, v255);
													v257 = orr_r(v252, v256);
													v258 = (l64(v55)[first(&v224) & 7] as u64);
													v260 = eq64(v55, splat64(v258 as u64));
													v261 = bic_r(v224, v260);
													v262 = orr_r(v257, v261);
													v263 = any(&v262);
													if v263 {
														v266 = (fp as u64).wrapping_add(53760);
														v267 = (fp as u64).wrapping_add(82432);
														id9593beec4cf73cf(cx, fp.wrapping_add(63488), v224, a0, v232, v233, v234, v55, splat(4294967295u32 as u32), a3, v43, v110, v180, v237, v266.wrapping_sub(v267));
														break 'b40;
													} else {
														v271 = (fp as u64).wrapping_add(53760);
														v272 = (fp as u64).wrapping_add(82432);
														i0b3d774cd2500f71(cx, fp.wrapping_add(63488), v224, v239, v243, v248, v253, v258, splat(4294967295u32 as u32), a3, v43, v110, v180, v237, v271.wrapping_sub(v272));
														break 'b40;
													}
												}
												v277 = i718198b75e89bb63(cx, fp.wrapping_add(63488), v224, v238, a1, a2, false, a4, add_r(a5, v181));
												v279 = bsl_r(v224, add_r(v181, v277), v181);
												v228 = v279;
												break 'b35;
											} else {
												v228 = v181;
												break 'b35;
											}
										} else {
											v228 = v181;
											break 'b35;
										}
									}
									v229 = bic_r(v189, v130);
									v230 = any(&v229);
									if v230 {
										v281 = i2e1b802965550f52(cx, fp.wrapping_add(63488), v229, v148);
										(v179, v180, v181) = (v229, v281, v228);
										continue 'l18;
									} else {
										v184 = v228;
										break 'b24;
									}
								} else {
									v184 = v181;
									break 'b24;
								}
							} else {
								v184 = v181;
								break 'b24;
							}
						}
						v185 = bsl_r(v131, v184, splat(0u32 as u32));
						v85 = v185;
						break 'b5;
					}
				} else {
					v85 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v85 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v83 = i546b5aa081d29fbf(cx, fp.wrapping_add(0), v2, v24, a1, a2, a3, v28, a5);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i226f8af13f8b63de(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = i20b59d901d3af00d(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v19 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<2, 4>(v17);
		v25 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v28 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v25)), v20);
		v29 = ib8073c7da1c39060(cx, fp.wrapping_add(5632), v2, a0, v19, v28, 1u32);
		v30 = lo::<2, 4>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = ib8073c7da1c39060(cx, fp.wrapping_add(5632), v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<2, 4>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words2(v63)[first(&v58) & 7] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (l64(a0)[first(&v67) & 7] as u64);
					v69 = (l64(a1)[first(&v67) & 7] as u64);
					v70 = (l64(a2)[first(&v67) & 7] as u64);
					v71 = (words2(v38)[first(&v67) & 7] as u32);
					v72 = i26812921695202d3(cx, fp.wrapping_add(3584), v67, v68, v69, v70, 4u32, v71);
					v73 = bsl_r(v67, splat(v72 as u32), v60);
					v74 = bic_r(v58, v67);
					(v58, v59, v60) = (v74, v67, v73);
					continue 'l3;
				} else {
					v76 = bsl_r(v44, v60, v41);
					v49 = v76;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `kill_place_pass`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i22aac3d85aa46232(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v42: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v39 = fla((fp as u64).wrapping_add(0), 4);
	v40 = (fp as u64).wrapping_add(0);
	v42 = add64(v39, splat64(a0.wrapping_sub(v40) as u64));
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i95d1ea1176580226(cx, fp.wrapping_add(3584), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i22c2058c8aefda54(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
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
		v9 = if4efe24dd03617c6(cx, fp.wrapping_add(14848), v3, a0, v8);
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

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i22fe2ebf2afb7f05(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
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
			v17 = iaaac7a2370d6f20d(cx, fp.wrapping_add(4096), v4, a0, a1, a2, 0u32, v16);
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

