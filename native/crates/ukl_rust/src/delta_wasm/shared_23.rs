//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a1883b172ee9adb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: u32;
	'b4: {
		v3 = k;
		v14 = (l64(a0)[first(&v3) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i550c6dceea6ee77c(cx, fp.wrapping_add(8704), v3, a0, a1, a2, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v26, v27, v28) = (v3, 0u32, v20);
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = clt_r(splat(v27 as u32), a3);
					v34 = and_r(v31, cne_r(v28, splat(4294967295u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						v39 = add64(a0, splat64(180u64 as u64));
						v40 = lda_u32(v39, v35);
						v41 = i22882db191c11df5(cx, fp.wrapping_add(16384), v35, a0, v40, v28, splat(2u32 as u32));
						v42 = lda_u32(v39, v35);
						v43 = i22882db191c11df5(cx, fp.wrapping_add(16384), v35, a0, v42, v28, splat(3u32 as u32));
						v44 = i550c6dceea6ee77c(cx, fp.wrapping_add(8704), v35, a0, a1, a2, splat(if false { u32::MAX } else { 0 }), v41, v43);
						v45 = bsl_r(v35, v44, v28);
						if v36 {
							v48 = v27.wrapping_add(1u32);
							(v26, v27, v28) = (v35, v48, v45);
							continue 'l3;
						} else {
							v24 = v45;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = i573e865209649fbd(cx, fp.wrapping_add(0), v3, v14, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `cache_index_room`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a5cae6aac8159c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `desc_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a7cf7fd2e8ea61a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3ac0807ab4fe4ab1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = i81bbcc5bd6a96492(cx, fp.wrapping_add(2048), v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
			v26 = lda_u64_o(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lo::<2, 4>(v26);
			v30 = cat_w(and_r(v27, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v33 = lda_u32_o(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v2);
			v37 = lo::<2, 4>(add64(v30, mul64(sx64(v33), splat64((8i64 as i64) as u64))));
			v40 = add_r(v37, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]))));
			v44 = v40;
			break 'b3;
		} else {
			v42 = i14fc3b6342ba45d1(cx, fp.wrapping_add(0), v2, v9, v13, a2, a3);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `own_print`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3b15720b82108086(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = i6291f46191e326d2(cx, fp.wrapping_add(9728), v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3b52e701fa9abcb0(cx: Cx) {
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
	i7fb8cbb8b4d23ec4(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_dscan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3b9828225e0a0008(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: u64) {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v43: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v88: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v107: R<4>;
	let mut v94: R<4>;
	let mut v96: u32;
	v2 = k;
	v13 = 0u64;
	v16 = (l64(a0)[first(&v2) & 7] as u64);
	v18 = eq64(a0, splat64(v16 as u64));
	v19 = bic_r(v2, v18);
	v20 = (l64(a1)[first(&v2) & 7] as u64);
	v22 = eq64(a1, splat64(v20 as u64));
	v23 = bic_r(v2, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v27 = lda_u64(a0, v2);
		v29 = lda_u32_o(add64(v27, splat64(0u64 as u64)), v2);
		v32 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v29, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
		(v36, v37, v38, v39, v40) = (v2, 0u32, splat64(v13 as u64), splat64(v13 as u64), splat64(0u64 as u64));
		'l3: loop {
			'b8: {
				v41 = any(&v36);
				if v41 {
					v51 = clt_r(splat(v37 as u32), v32);
					v52 = and_r(v36, v51);
					v53 = any(&v52);
					if v53 {
						'b13: {
							v56 = add_r(splat(v37 as u32), a2);
							v58 = clt_r(v56, v32);
							v59 = and_r(v52, v58);
							v60 = bic_r(v52, v58);
							v61 = lda_u64(a1, v59);
							v62 = add64(a1, splat64(12u64 as u64));
							v63 = lda_u32(v62, v59);
							v64 = mul_r(splat(8u32 as u32), v56);
							v68 = lda_u64(add64(v61, cat_w(add_r(v63, v64), R([vdupq_n_u32(0); 2]))), v59);
							v69 = bsl_w(v60, splat64(0u64 as u64), v68);
							v70 = fla((fp as u64).wrapping_add(7936), 16);
							v71 = (fp as u64).wrapping_add(7936);
							v72 = (fp as u64).wrapping_add(12288);
							i6bd758050b78704e(cx, fp.wrapping_add(9216), v52, v69, a2, a3, a4, v71.wrapping_sub(v72));
							v76 = ld_u64(((fp as u64).wrapping_add(7936).wrapping_add(0u64)) as *const u8, iota(0), 16);
							v78 = ld_u64(((fp as u64).wrapping_add(7936).wrapping_add(8u64)) as *const u8, iota(0), 16);
							v79 = bsl_w(v52, v76, v38);
							v80 = bsl_w(v52, v78, v39);
							v81 = any(&v59);
							if v81 {
								v84 = lda_u64(a1, v59);
								v85 = lda_u32(v62, v59);
								v88 = add64(v84, cat_w(add_r(v85, v64), R([vdupq_n_u32(0); 2])));
								sta_u64(v88, v59, add64(v40, v79));
								break 'b13;
							} else {
								break 'b13;
							}
						}
						v94 = bsl_w(v52, add64(v40, v80), v40);
						if v53 {
							v96 = v37.wrapping_add(a3);
							(v36, v37, v38, v39, v40) = (v52, v96, v79, v80, v94);
							continue 'l3;
						} else {
							v43 = v94;
							break 'b8;
						}
					} else {
						v43 = v40;
						break 'b8;
					}
				} else {
					v43 = v40;
					break 'b8;
				}
			}
			v45 = cne_r(a2, splat(0u32 as u32));
			v46 = and_r(v2, v45);
			v47 = bic_r(v2, v46);
			v48 = any(&v47);
			if v48 {
				v99 = lda_u64(a1, v47);
				v101 = lda_u32(add64(a1, splat64(12u64 as u64)), v47);
				sta_u64_o(add64(v99, cat_w(add_r(v101, mul_r(splat(8u32 as u32), v32)), R([vdupq_n_u32(0); 2]))), v47, v43);
				v107 = lda_u64(a0, v47);
				sta_u64_o(add64(v107, splat64(40u64 as u64)), v47, v43);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i2e40f3e480134587(cx, fp.wrapping_add(0), v2, v16, v20, a2, a3, a4);
		return ;
	}
}

/// `consolidate_digests_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3bb0a21cfdd63a72(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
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
	let mut v123: u64;
	let mut v124: u64;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v148: u64;
	let mut v151: R<4>;
	let mut v119: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(63488);
	ifda0216f638d56dc(cx, fp.wrapping_add(46592), v6, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v6) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(46592), v6, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(46592), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v50) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v6, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
			v123 = (fp as u64).wrapping_add(20992);
			v124 = (fp as u64).wrapping_add(66560);
			ibee455cb5e74e79b(cx, fp.wrapping_add(46592), v6, v52, v67, v70, true, v123.wrapping_sub(v124));
			v128 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = v67.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v6, v52, v130);
			v132 = (fp as u64).wrapping_add(34816);
			v133 = (fp as u64).wrapping_add(49664);
			i7c01ab7a53887ba9(cx, fp.wrapping_add(46592), v6, v131, v128, v132.wrapping_sub(v133));
			v136 = (((v129 as u64)) as *const u32).read_unaligned();
			v137 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v6, v52, v136);
			v139 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v140 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v6, v52, v139);
			v141 = fla((fp as u64).wrapping_add(34816), 64);
			v142 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v6, 64);
			v144 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v146 = lda_u32_o(add64(v144, splat64(4u64 as u64)), v6);
			v147 = (fp as u64).wrapping_add(39168);
			v148 = (fp as u64).wrapping_add(72704);
			i88605c1a09bf3e5a(cx, fp.wrapping_add(46592), v6, splat64(v140 as u64), v122, v146, v147.wrapping_sub(v148));
			v151 = fla((fp as u64).wrapping_add(39168), 104);
			i61a790fb15946d31(cx, fp.wrapping_add(46592), v6, v122, v141, v151, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3c1decf99773ebc6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3c3c92f9247b3529(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v25: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<4>;
	let mut v92: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v191: R<2>;
	let mut v207: u32;
	let mut v208: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v211: bool;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v230: u64;
	let mut v231: bool;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v223: u32;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: bool;
	let mut v251: u32;
	let mut v252: bool;
	let mut v255: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: u32;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v271: u32;
	let mut v273: u32;
	let mut v279: u32;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v295: R<2>;
	let mut v300: u32;
	let mut v301: u64;
	let mut v303: u32;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v328: R<2>;
	let mut v329: u32;
	let mut v330: R<2>;
	let mut v777: u32;
	let mut v778: R<4>;
	let mut v780: R<4>;
	let mut v313: u32;
	let mut v315: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v331: bool;
	let mut v784: R<2>;
	let mut v785: u32;
	let mut v786: R<2>;
	let mut v318: u32;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v333: R<2>;
	let mut v787: bool;
	let mut v938: R<2>;
	let mut v939: u32;
	let mut v940: R<2>;
	let mut v346: u32;
	let mut v352: u32;
	let mut v353: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v789: R<2>;
	let mut v941: bool;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v803: u32;
	let mut v804: bool;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: bool;
	let mut v943: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v421: bool;
	let mut v807: u32;
	let mut v814: u32;
	let mut v817: R<2>;
	let mut v820: R<2>;
	let mut v841: u32;
	let mut v842: u64;
	let mut v843: u32;
	let mut v844: u32;
	let mut v848: R<4>;
	let mut v951: u32;
	let mut v952: bool;
	let mut v367: u32;
	let mut v373: u32;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v852: R<2>;
	let mut v853: u32;
	let mut v854: R<2>;
	let mut v855: R<4>;
	let mut v960: R<2>;
	let mut v956: bool;
	let mut v958: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v429: u32;
	let mut v431: u32;
	let mut v432: u32;
	let mut v446: R<2>;
	let mut v447: u32;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v825: u32;
	let mut v827: R<2>;
	let mut v830: R<2>;
	let mut v856: bool;
	let mut v928: u32;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v992: u32;
	let mut v993: R<4>;
	let mut v995: R<4>;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v397: R<2>;
	let mut v450: bool;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v968: u32;
	let mut v974: u64;
	let mut v978: R<2>;
	let mut v981: R<2>;
	let mut v999: R<2>;
	let mut v1000: u32;
	let mut v1001: R<2>;
	let mut v401: u64;
	let mut v402: u64;
	let mut v406: u32;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v834: u32;
	let mut v864: u32;
	let mut v865: bool;
	let mut v982: R<2>;
	let mut v983: bool;
	let mut v1002: bool;
	let mut v1115: u64;
	let mut v1116: u64;
	let mut v412: R<2>;
	let mut v414: u32;
	let mut v462: u32;
	let mut v464: u32;
	let mut v469: u32;
	let mut v473: u32;
	let mut v476: R<2>;
	let mut v477: u32;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v454: bool;
	let mut v881: R<2>;
	let mut v869: u32;
	let mut v876: u32;
	let mut v879: R<2>;
	let mut v985: u32;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v1004: R<2>;
	let mut v480: bool;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v1018: u32;
	let mut v1019: bool;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v564: R<2>;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v886: u32;
	let mut v888: R<2>;
	let mut v891: R<2>;
	let mut v1022: bool;
	let mut v1024: R<2>;
	let mut v1027: R<2>;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1044: u32;
	let mut v1045: u32;
	let mut v1049: R<4>;
	let mut v493: u32;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: bool;
	let mut v1053: R<2>;
	let mut v1054: u32;
	let mut v1055: R<2>;
	let mut v1056: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v498: bool;
	let mut v554: u32;
	let mut v575: u64;
	let mut v576: bool;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v911: R<2>;
	let mut v912: R<4>;
	let mut v1035: u32;
	let mut v1057: bool;
	let mut v1107: u32;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v580: R<2>;
	let mut v916: u32;
	let mut v918: R<2>;
	let mut v919: u32;
	let mut v922: R<4>;
	let mut v913: R<2>;
	let mut v914: bool;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: bool;
	let mut v551: u32;
	let mut v514: u32;
	let mut v515: u64;
	let mut v517: u32;
	let mut v583: u32;
	let mut v584: u64;
	let mut v587: R<2>;
	let mut v588: u32;
	let mut v925: u32;
	let mut v1065: u32;
	let mut v1066: bool;
	let mut v522: u32;
	let mut v525: u32;
	let mut v589: bool;
	let mut v1073: R<2>;
	let mut v1070: bool;
	let mut v1071: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: bool;
	let mut v529: bool;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v615: R<2>;
	let mut v616: u32;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v1081: u32;
	let mut v1087: u64;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1094: R<2>;
	let mut v1096: R<4>;
	let mut v1099: R<2>;
	let mut v1100: R<4>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v612: u32;
	let mut v619: bool;
	let mut v1101: R<2>;
	let mut v1102: bool;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v537: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v1104: u32;
	let mut v628: u32;
	let mut v630: u32;
	let mut v635: u32;
	let mut v639: u32;
	let mut v642: R<2>;
	let mut v643: u32;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v659: u32;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v664: bool;
	let mut v768: u32;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v765: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v677: R<2>;
	let mut v682: u32;
	let mut v683: u64;
	let mut v685: u32;
	let mut v690: u32;
	let mut v693: u32;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v704: R<2>;
	let mut v706: R<4>;
	let mut v709: R<2>;
	let mut v713: R<2>;
	let mut v717: R<2>;
	let mut v719: R<4>;
	let mut v736: R<2>;
	let mut v737: u32;
	let mut v738: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v753: u32;
	let mut v754: R<2>;
	let mut v758: R<2>;
	let mut v759: bool;
	let mut v743: R<2>;
	let mut v745: R<2>;
	let mut v762: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(49152);
	ifda0216f638d56dc(cx, fp.wrapping_add(32256), v25, v87.wrapping_sub(v88));
	v91 = fla((fp as u64).wrapping_add(7936), 176);
	v92 = (l64(v91)[first(&v25) & 7] as u64);
	core::ptr::copy((v92 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = ic2c17aa8155b9af3(cx, fp.wrapping_add(32256), v25, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = ib9bd12cf59c960a7(cx, fp.wrapping_add(32256), v25, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v85) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v114 = v113.wrapping_add(360u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v25, v135);
			v137 = bic_r(v25, v136);
			v138 = any(&v137);
			if v138 {
				v141 = cne_r(v128, splat(0u32 as u32));
				v142 = and_r(v137, v141);
				v143 = orr_r(v136, v142);
				v144 = bic_r(v137, v143);
				v145 = any(&v144);
				if v145 {
					v149 = (((v102.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v150 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v149);
					v152 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v152);
					v155 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v155);
					v158 = (((v102.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v159 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v158);
					v161 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v162 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v161);
					v164 = (((v102.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v165 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v164);
					v166 = (((v105 as u64)) as *const u32).read_unaligned();
					v168 = (((v105.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v171 = v102.wrapping_add(56u64);
					v172 = (((v171 as u64)) as *const u32).read_unaligned();
					v173 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v172);
					v174 = v102.wrapping_add(60u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v175);
					v178 = (((v102.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v179 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v178);
					v180 = (fp as u64).wrapping_add(22528);
					v181 = (fp as u64).wrapping_add(35840);
					ide45e8533183d9fb(cx, fp.wrapping_add(32256), v144, v102, v173, v176, 5u32, v168, 2u32, v179, v180.wrapping_sub(v181));
					(v186, v187, v188) = (v144, 0u32, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v189 = any(&v186);
							if v189 {
								v202 = splat(if ((v187 < v170)) { u32::MAX } else { 0 });
								v203 = and_r(v186, v202);
								v204 = any(&v203);
								if v204 {
									'b22: {
										v207 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v203, v150, v159, v162, v187, v166, v168);
										v208 = (v207 != 4294967295u32);
										if v208 {
											v211 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v203, v150, v159, v162, v187, v166);
											v212 = bsl_r(v203, splat(if v211 { u32::MAX } else { 0 }), splat(if v208 { u32::MAX } else { 0 }));
											v215 = v212;
											break 'b22;
										} else {
											v215 = splat(if v208 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									v216 = v215;
									v217 = and_r(v203, v216);
									v219 = bsl_r(v217, add_r(v188, splat(1u32 as u32)), v188);
									v220 = bic_r(v203, v143);
									v221 = any(&v220);
									if v221 {
										v223 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v220, v223, v219);
										continue 'l12;
									} else {
										v191 = v219;
										break 'b17;
									}
								} else {
									v191 = v188;
									break 'b17;
								}
							} else {
								v191 = v188;
								break 'b17;
							}
						}
						'b23: {
							v192 = (((v171 as u64)) as *const u32).read_unaligned();
							v193 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v87, v192);
							v195 = (((v193.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v196 = cgt_r(v191, splat(0u32 as u32));
							v197 = v196;
							v198 = and_r(v144, v197);
							v199 = any(&v198);
							if v199 {
								v230 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v195 as u32), v191))), R([vdupq_n_u32(0); 2])))[first(&v198) & 7] as u64);
								v231 = ide5e70a0c2d208a8(cx, fp.wrapping_add(32256), v198, v113, 14u32, v230);
								v233 = bsl_r(v198, splat(if ((!v231)) { u32::MAX } else { 0 }), v196);
								v236 = v233;
								break 'b23;
							} else {
								v236 = v196;
								break 'b23;
							}
						}
						v237 = v236;
						v238 = and_r(v144, v237);
						v239 = orr_r(v143, v238);
						v240 = bic_r(v144, v239);
						v241 = any(&v240);
						if v241 {
							'b30: {
								v243 = (((v171 as u64)) as *const u32).read_unaligned();
								v244 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v240, v87, v243);
								v246 = (((v244.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v247 = (v246 != 0u32);
								if v247 {
									v251 = (((v244.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v252 = (v251 == 0u32);
									v255 = v252;
									break 'b30;
								} else {
									v255 = v247;
									break 'b30;
								}
							}
							'b35: {
								v256 = splat(if v255 { u32::MAX } else { 0 });
								v257 = and_r(v240, v256);
								v258 = any(&v257);
								if v258 {
									'b37: {
										if v258 {
											(v266, v267, v268, v269) = (v257, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l36: loop {
												'b48: {
													v271 = v168.wrapping_mul(8u32).wrapping_add(v267);
													v273 = (((base_on(&v266, (v159.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v279 = (((base_on(&v266, (v159.wrapping_add(((v273.wrapping_add(128u32.wrapping_mul(v271)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v282 = splat(if ((!((v279 != 0u32)))) { u32::MAX } else { 0 });
													v283 = and_r(v266, v282);
													v284 = bic_r(v266, v283);
													v285 = bic_r(v284, v239);
													v286 = any(&v285);
													if v286 {
														v295 = bsl_r(v285, splat(if true { u32::MAX } else { 0 }), v268);
														v300 = (((v102.wrapping_add((((5u32.wrapping_add(v267) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v301 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v285, v87, v300);
														v303 = (((v301.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														if ((v303 == 810440018u32)) {
															v313 = (((v301.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v315 = bsl_r(v285, add_r(v269, splat(v313 as u32)), v269);
															(v307, v308) = (v295, v315);
															break 'b48;
														} else {
															(v307, v308) = (v295, v269);
															break 'b48;
														}
													} else {
														(v307, v308) = (v268, v269);
														break 'b48;
													}
												}
												v309 = bic_r(v266, v239);
												v310 = any(&v309);
												if v310 {
													v318 = v267.wrapping_add(1u32);
													if v310 {
														if ((v318 < 8u32)) {
															(v266, v267, v268, v269) = (v309, v318, v307, v308);
															continue 'l36;
														} else {
															(v288, v289) = (v308, v307);
															break 'b37;
														}
													} else {
														(v288, v289) = (v308, v307);
														break 'b37;
													}
												} else {
													(v288, v289) = (v308, v307);
													break 'b37;
												}
											}
										} else {
											(v288, v289) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b37;
										}
									}
									v290 = bic_r(v257, v239);
									v291 = any(&v290);
									if v291 {
										(v328, v329, v330) = (v290, 0u32, v288);
										'l49: loop {
											'b63: {
												v331 = any(&v328);
												if v331 {
													v339 = (((v159.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v341 = splat(if ((v329 < v339)) { u32::MAX } else { 0 });
													v342 = and_r(v328, v341);
													v343 = any(&v342);
													if v343 {
														'b78: {
															v346 = 8u32.wrapping_mul(v329);
															v352 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v346.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v353 = (v352 != 4294967295u32);
															if v353 {
																v358 = bsl_r(v342, splat(if ((v352.checked_div(8u32).unwrap_or(0) == v168)) { u32::MAX } else { 0 }), splat(if v353 { u32::MAX } else { 0 }));
																v361 = v358;
																break 'b78;
															} else {
																v361 = splat(if v353 { u32::MAX } else { 0 });
																break 'b78;
															}
														}
														'b99: {
															v362 = v361;
															v363 = and_r(v342, v362);
															v364 = any(&v363);
															if v364 {
																v367 = (((v159.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v373 = (((v159.wrapping_add(((v367.wrapping_add(128u32.wrapping_mul(v352)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v375 = bsl_r(v363, splat(if ((v373 != 0u32)) { u32::MAX } else { 0 }), v361);
																v378 = v375;
																break 'b99;
															} else {
																v378 = v361;
																break 'b99;
															}
														}
														'b125: {
															v379 = v378;
															v380 = and_r(v342, v379);
															v381 = any(&v380);
															if v381 {
																'b138: {
																	v388 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v346.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v389 = (fp as u64).wrapping_add(32256);
																	core::ptr::copy((v87 as u64) as *const u8, (v389 as u64) as *mut u8, 176);
																	v392 = splat(if ((v388 == 4294967295u32)) { u32::MAX } else { 0 });
																	v393 = bic_r(v380, v392);
																	v394 = any(&v393);
																	if v394 {
																		v401 = (fp as u64).wrapping_add(38144);
																		v402 = (fp as u64).wrapping_add(50176);
																		ie8321b0922d21666(cx, fp.wrapping_add(41472), v393, v389, v388, v401.wrapping_sub(v402));
																		v406 = (((v401.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v407 = bsl_r(v393, splat(v406 as u32), splat(0u32 as u32));
																		v410 = v407;
																		break 'b138;
																	} else {
																		v410 = splat(0u32 as u32);
																		break 'b138;
																	}
																}
																v412 = bsl_r(v380, add_r(v330, v410), v330);
																v397 = v412;
																break 'b125;
															} else {
																v397 = v330;
																break 'b125;
															}
														}
														v398 = bic_r(v342, v239);
														v399 = any(&v398);
														if v399 {
															v414 = v329.wrapping_add(1u32);
															(v328, v329, v330) = (v398, v414, v397);
															continue 'l49;
														} else {
															v333 = v397;
															break 'b63;
														}
													} else {
														v333 = v330;
														break 'b63;
													}
												} else {
													v333 = v330;
													break 'b63;
												}
											}
											v334 = v289;
											v335 = and_r(v290, v334);
											v336 = any(&v335);
											if v336 {
												(v419, v420) = (v335, splat(16u32 as u32));
												'l79: loop {
													'b102: {
														v421 = any(&v419);
														if v421 {
															v436 = clt_r(v420, mul_r(splat(2u32 as u32), v333));
															v437 = and_r(v419, v436);
															v438 = any(&v437);
															if v438 {
																v442 = bsl_r(v437, mul_r(v420, splat(2u32 as u32)), v420);
																v443 = bic_r(v437, v239);
																(v419, v420) = (v443, v442);
																continue 'l79;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v423 = bic_r(v335, v239);
													v425 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v420));
													v426 = add_r(v425, splat(4u32 as u32));
													v427 = add_r(v426, splat(160u32 as u32));
													v429 = (((base_on(&v423, (v150.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v431 = (((base_on(&v423, (v150.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
													v432 = v429.wrapping_add(v431);
													(v446, v447, v448, v449) = (v423, 0u32, splat(0u32 as u32), v427);
													'l113: loop {
														'b143: {
															v450 = any(&v446);
															if v450 {
																v457 = splat(if ((v447 < v432)) { u32::MAX } else { 0 });
																v458 = and_r(v446, v457);
																v459 = any(&v458);
																if v459 {
																	v462 = ibc459ec72006b28a(cx, fp.wrapping_add(32256), v458, v150, v447);
																	v464 = (((v150.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v469 = (((v150.wrapping_add(((v464.wrapping_add(4u32.wrapping_mul(v462)) as u64))) as u64)) as *const u32).read_unaligned();
																	v473 = (((v150.wrapping_add(((v469.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v476, v477, v478, v479) = (v458, 1u32, v448, v449);
																	'l150: loop {
																		'b169: {
																			v480 = any(&v476);
																			if v480 {
																				v488 = splat(if ((v477 < v473)) { u32::MAX } else { 0 });
																				v489 = and_r(v476, v488);
																				v490 = any(&v489);
																				if v490 {
																					'b189: {
																						v493 = i24ba5c77d6424ea6(cx, fp.wrapping_add(32256), v489, v150, v159, v168, v447, v477);
																						if ((v493 == 0u32)) {
																							(v503, v504) = (v478, v479);
																							break 'b189;
																						} else {
																							v498 = i8fe09affda309c4b(cx, fp.wrapping_add(32256), v489, v150, v159, v168, v447, v477, v493);
																							if ((!v498)) {
																								(v503, v504) = (v478, v479);
																								break 'b189;
																							} else {
																								if v490 {
																									'b218: {
																										v514 = (((v102.wrapping_add((((5u32.wrapping_add(((v493.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v515 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v489, v87, v514);
																										v517 = (((v515.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v517 == 810440018u32)) {
																											v522 = (((v515.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v525 = v522;
																											break 'b218;
																										} else {
																											v525 = 0u32;
																											break 'b218;
																										}
																									}
																									(v527, v528) = (v489, splat(16u32 as u32));
																									'l222: loop {
																										'b236: {
																											v529 = any(&v527);
																											if v529 {
																												v541 = clt_r(v528, splat(2u32.wrapping_mul(v525) as u32));
																												v542 = and_r(v527, v541);
																												v543 = any(&v542);
																												if v543 {
																													v547 = bsl_r(v542, mul_r(v528, splat(2u32 as u32)), v528);
																													v548 = bic_r(v542, v239);
																													(v527, v528) = (v548, v547);
																													continue 'l222;
																												} else {
																													break 'b236;
																												}
																											} else {
																												break 'b236;
																											}
																										}
																										v531 = bic_r(v489, v239);
																										v533 = bsl_r(v531, add_r(v478, splat(1u32 as u32)), v478);
																										v537 = bsl_r(v531, add_r(v479, mul_r(splat(4u32 as u32), add_r(v528, splat(v525 as u32)))), v479);
																										(v503, v504) = (v533, v537);
																										break 'b189;
																									}
																								} else {
																									(v503, v504) = (v478, v479);
																									break 'b189;
																								}
																							}
																						}
																					}
																					v505 = bic_r(v489, v239);
																					v506 = any(&v505);
																					if v506 {
																						v551 = v477.wrapping_add(1u32);
																						(v476, v477, v478, v479) = (v505, v551, v503, v504);
																						continue 'l150;
																					} else {
																						(v482, v483) = (v503, v504);
																						break 'b169;
																					}
																				} else {
																					(v482, v483) = (v478, v479);
																					break 'b169;
																				}
																			} else {
																				(v482, v483) = (v478, v479);
																				break 'b169;
																			}
																		}
																		v484 = bic_r(v458, v239);
																		v485 = any(&v484);
																		if v485 {
																			v554 = v447.wrapping_add(1u32);
																			(v446, v447, v448, v449) = (v484, v554, v482, v483);
																			continue 'l113;
																		} else {
																			(v452, v453) = (v482, v483);
																			break 'b143;
																		}
																	}
																} else {
																	(v452, v453) = (v448, v449);
																	break 'b143;
																}
															} else {
																(v452, v453) = (v448, v449);
																break 'b143;
															}
														}
														v454 = any(&v423);
														if v454 {
															'b170: {
																v558 = cgt_r(v452, splat(8u32 as u32));
																v559 = and_r(v423, v558);
																v560 = any(&v559);
																if v560 {
																	{ let mut b = bits(&v559); if b != 0 { let a = [(v244.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																	(((v114 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v567 = orr_r(v239, v559);
																	v570 = v567;
																	break 'b170;
																} else {
																	v570 = v239;
																	break 'b170;
																}
															}
															v571 = bic_r(v423, v570);
															v572 = any(&v571);
															if v572 {
																v575 = (l64(cat_w(v453, R([vdupq_n_u32(0); 2])))[first(&v571) & 7] as u64);
																v576 = ide5e70a0c2d208a8(cx, fp.wrapping_add(32256), v571, v113, 15u32, v575);
																if ((!v576)) {
																	v580 = orr_r(v570, v571);
																	v262 = v580;
																	break 'b35;
																} else {
																	if v572 {
																		v583 = (((v174 as u64)) as *const u32).read_unaligned();
																		v584 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v571, v87, v583);
																		(v587, v588) = (v571, 0u32);
																		'l215: loop {
																			'b225: {
																				v589 = any(&v587);
																				if v589 {
																					v598 = clt_r(splat(v588 as u32), v420);
																					v599 = and_r(v587, v598);
																					v600 = any(&v599);
																					if v600 {
																						(((v584.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v588)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						v608 = bic_r(v599, v570);
																						v609 = any(&v608);
																						if v609 {
																							v612 = v588.wrapping_add(1u32);
																							(v587, v588) = (v608, v612);
																							continue 'l215;
																						} else {
																							break 'b225;
																						}
																					} else {
																						break 'b225;
																					}
																				} else {
																					break 'b225;
																				}
																			}
																			(((v584.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v571)] as u32));
																			stg_u32_o((0u64.wrapping_add((v584 as u64))) as *mut u8, v425, 1, v571, v452);
																			(v615, v616, v617, v618) = (v571, 0u32, splat(0u32 as u32), v427);
																			'l232: loop {
																				'b243: {
																					v619 = any(&v615);
																					if v619 {
																						v623 = splat(if ((v616 < v432)) { u32::MAX } else { 0 });
																						v624 = and_r(v615, v623);
																						v625 = any(&v624);
																						if v625 {
																							v628 = ibc459ec72006b28a(cx, fp.wrapping_add(32256), v624, v150, v616);
																							v630 = (((v150.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v635 = (((v150.wrapping_add(((v630.wrapping_add(4u32.wrapping_mul(v628)) as u64))) as u64)) as *const u32).read_unaligned();
																							v639 = (((v150.wrapping_add(((v635.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v642, v643, v644, v645) = (v624, 1u32, v617, v618);
																							'l244: loop {
																								'b251: {
																									v646 = any(&v642);
																									if v646 {
																										v654 = splat(if ((v643 < v639)) { u32::MAX } else { 0 });
																										v655 = and_r(v642, v654);
																										v656 = any(&v655);
																										if v656 {
																											'b256: {
																												v659 = i24ba5c77d6424ea6(cx, fp.wrapping_add(32256), v655, v150, v159, v168, v616, v643);
																												if ((v659 == 0u32)) {
																													(v669, v670) = (v644, v645);
																													break 'b256;
																												} else {
																													v664 = i8fe09affda309c4b(cx, fp.wrapping_add(32256), v655, v150, v159, v168, v616, v643, v659);
																													if ((!v664)) {
																														(v669, v670) = (v644, v645);
																														break 'b256;
																													} else {
																														if v656 {
																															'b265: {
																																v674 = v659.wrapping_sub(1u32);
																																v675 = (v674 & 255u32);
																																v677 = add_r(v426, mul_r(splat(20u32 as u32), v644));
																																v682 = (((v102.wrapping_add((((5u32.wrapping_add(v675) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v683 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v655, v87, v682);
																																v685 = (((v683.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v685 == 810440018u32)) {
																																	v690 = (((v683.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v693 = v690;
																																	break 'b265;
																																} else {
																																	v693 = 0u32;
																																	break 'b265;
																																}
																															}
																															(v695, v696) = (v655, splat(16u32 as u32));
																															'l266: loop {
																																'b271: {
																																	v697 = any(&v695);
																																	if v697 {
																																		v726 = clt_r(v696, splat(2u32.wrapping_mul(v693) as u32));
																																		v727 = and_r(v695, v726);
																																		v728 = any(&v727);
																																		if v728 {
																																			v732 = bsl_r(v727, mul_r(v696, splat(2u32 as u32)), v696);
																																			v733 = bic_r(v727, v570);
																																			(v695, v696) = (v733, v732);
																																			continue 'l266;
																																		} else {
																																			break 'b271;
																																		}
																																	} else {
																																		break 'b271;
																																	}
																																}
																																v699 = bic_r(v655, v570);
																																v700 = add_r(v677, splat(0u32 as u32));
																																{ let i = words2(v700); stj_u32(v699, splat(v675 as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v704 = add_r(v677, splat(4u32 as u32));
																																v706 = add64(splat64(v584 as u64), cat_w(v704, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v704); stj_u32(v699, splat(v674.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v709 = add_r(v677, splat(8u32 as u32));
																																{ let i = words2(v709); stj_u32(v699, v696, |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v713 = add_r(v677, splat(12u32 as u32));
																																{ let i = words2(v713); stj_u32(v699, v645, |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v717 = add_r(v677, splat(16u32 as u32));
																																v719 = add64(splat64(v584 as u64), cat_w(v717, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v717); stj_u32(v699, add_r(v645, mul_r(splat(4u32 as u32), v696)), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v736, v737) = (v699, 0u32);
																																'l272: loop {
																																	'b277: {
																																		v738 = any(&v736);
																																		if v738 {
																																			v748 = clt_r(splat(v737 as u32), v696);
																																			v749 = and_r(v736, v748);
																																			v750 = any(&v749);
																																			if v750 {
																																				v753 = 4u32.wrapping_mul(v737);
																																				v754 = add_r(v645, splat(v753 as u32));
																																				{ let i = words2(v754); stj_u32(v749, splat(0u32 as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v758 = bic_r(v749, v570);
																																				v759 = any(&v758);
																																				if v759 {
																																					v762 = v737.wrapping_add(1u32);
																																					(v736, v737) = (v758, v762);
																																					continue 'l272;
																																				} else {
																																					break 'b277;
																																				}
																																			} else {
																																				break 'b277;
																																			}
																																		} else {
																																			break 'b277;
																																		}
																																	}
																																	v743 = bsl_r(v699, add_r(v645, mul_r(splat(4u32 as u32), add_r(v696, splat(v693 as u32)))), v645);
																																	v745 = bsl_r(v699, add_r(v644, splat(1u32 as u32)), v644);
																																	(v669, v670) = (v745, v743);
																																	break 'b256;
																																}
																															}
																														} else {
																															(v669, v670) = (v644, v645);
																															break 'b256;
																														}
																													}
																												}
																											}
																											v671 = bic_r(v655, v570);
																											v672 = any(&v671);
																											if v672 {
																												v765 = v643.wrapping_add(1u32);
																												(v642, v643, v644, v645) = (v671, v765, v669, v670);
																												continue 'l244;
																											} else {
																												(v648, v649) = (v669, v670);
																												break 'b251;
																											}
																										} else {
																											(v648, v649) = (v644, v645);
																											break 'b251;
																										}
																									} else {
																										(v648, v649) = (v644, v645);
																										break 'b251;
																									}
																								}
																								v650 = bic_r(v624, v570);
																								v651 = any(&v650);
																								if v651 {
																									v768 = v616.wrapping_add(1u32);
																									(v615, v616, v617, v618) = (v650, v768, v648, v649);
																									continue 'l232;
																								} else {
																									break 'b243;
																								}
																							}
																						} else {
																							break 'b243;
																						}
																					} else {
																						break 'b243;
																					}
																				}
																				if v572 {
																					(((v244.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v571)] as u32));
																					v262 = v570;
																					break 'b35;
																				} else {
																					v262 = v570;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v262 = v570;
																		break 'b35;
																	}
																}
															} else {
																v262 = v570;
																break 'b35;
															}
														} else {
															v262 = v239;
															break 'b35;
														}
													}
												}
											} else {
												v262 = v239;
												break 'b35;
											}
										}
									} else {
										v262 = v239;
										break 'b35;
									}
								} else {
									v262 = v239;
									break 'b35;
								}
							}
							v263 = bic_r(v240, v262);
							v264 = any(&v263);
							if v264 {
								'b51: {
									if v264 {
										(v777, v778) = (0u32, splat64(0u64 as u64));
										'l50: loop {
											(v784, v785, v786) = (v263, 0u32, splat(0u32 as u32));
											'l56: loop {
												'b75: {
													v787 = any(&v784);
													if v787 {
														v798 = splat(if ((v785 < v170)) { u32::MAX } else { 0 });
														v799 = and_r(v784, v798);
														v800 = any(&v799);
														if v800 {
															'b91: {
																v803 = i8ac593b36f655e30(cx, fp.wrapping_add(32256), v799, v87, v150, v153, v156, v159, v180, v162, v165, v785, v166, v168);
																v804 = (v803 != 4294967295u32);
																if v804 {
																	v807 = i4baba3bf9fe63f83(cx, fp.wrapping_add(34304), v799, v150, v159, v162, v785, v166);
																	v814 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v807).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v817 = bsl_r(v799, splat(if ((v814.checked_rem(8u32).unwrap_or(0) == v777)) { u32::MAX } else { 0 }), splat(if v804 { u32::MAX } else { 0 }));
																	v820 = v817;
																	break 'b91;
																} else {
																	v820 = splat(if v804 { u32::MAX } else { 0 });
																	break 'b91;
																}
															}
															'b114: {
																v821 = v820;
																v822 = and_r(v799, v821);
																v823 = any(&v822);
																if v823 {
																	v825 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v822, v165, v803);
																	v827 = bsl_r(v822, add_r(v786, splat(v825 as u32)), v786);
																	v830 = v827;
																	break 'b114;
																} else {
																	v830 = v786;
																	break 'b114;
																}
															}
															v831 = bic_r(v799, v262);
															v832 = any(&v831);
															if v832 {
																v834 = v785.wrapping_add(1u32);
																(v784, v785, v786) = (v831, v834, v830);
																continue 'l56;
															} else {
																v789 = v830;
																break 'b75;
															}
														} else {
															v789 = v786;
															break 'b75;
														}
													} else {
														v789 = v786;
														break 'b75;
													}
												}
												'b94: {
													v791 = ceq_r(v789, splat(0u32 as u32));
													v792 = and_r(v263, v791);
													v793 = bic_r(v263, v792);
													v794 = bic_r(v793, v262);
													v795 = any(&v794);
													if v795 {
														'b105: {
															v841 = (((v102.wrapping_add((((5u32.wrapping_add(v777) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v842 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v794, v87, v841);
															v843 = (words2(v789)[first(&v794) & 7] as u32);
															v844 = i2e1f70c4a9369532(cx, fp.wrapping_add(32256), v794, v842, v843);
															if ((v844 == 4294967295u32)) {
																(v852, v853, v854, v855) = (v794, 0u32, splat(268435455u32 as u32), v778);
																break 'b105;
															} else {
																(v852, v853, v854, v855) = (v794, 0u32, splat(v844 as u32), v778);
																break 'b105;
															}
														}
														'l105: loop {
															v856 = any(&v852);
															if v856 {
																v859 = splat(if ((v853 < v170)) { u32::MAX } else { 0 });
																v860 = and_r(v852, v859);
																v861 = any(&v860);
																if v861 {
																	'b153: {
																		v864 = i8ac593b36f655e30(cx, fp.wrapping_add(32256), v860, v87, v150, v153, v156, v159, v180, v162, v165, v853, v166, v168);
																		v865 = (v864 == 4294967295u32);
																		if v865 {
																			v881 = splat(if v865 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v869 = i4baba3bf9fe63f83(cx, fp.wrapping_add(34304), v860, v150, v159, v162, v853, v166);
																			v876 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v869).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v879 = bsl_r(v860, splat(if ((v876.checked_rem(8u32).unwrap_or(0) != v777)) { u32::MAX } else { 0 }), splat(if v865 { u32::MAX } else { 0 }));
																			v881 = v879;
																			break 'b153;
																		}
																	}
																	'b171: {
																		v882 = v881;
																		v883 = bic_r(v860, v882);
																		v884 = any(&v883);
																		if v884 {
																			v886 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v883, v165, v864);
																			v888 = bsl_r(v883, splat(if ((v886 == 0u32)) { u32::MAX } else { 0 }), v881);
																			v891 = v888;
																			break 'b171;
																		} else {
																			v891 = v881;
																			break 'b171;
																		}
																	}
																	'b196: {
																		v892 = v891;
																		v893 = and_r(v860, v892);
																		v894 = bic_r(v860, v893);
																		v895 = bic_r(v894, v262);
																		v896 = any(&v895);
																		if v896 {
																			(((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v864).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v854)[last(&v895)] as u32));
																			v906 = cne_r(v854, splat(268435455u32 as u32));
																			v907 = and_r(v895, v906);
																			v908 = any(&v907);
																			if v908 {
																				v916 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v907, v165, v864);
																				v918 = bsl_r(v907, add_r(v854, splat(v916 as u32)), v854);
																				v919 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v907, v165, v864);
																				v922 = bsl_w(v907, add64(v855, splat64(((v919 as u64)) as u64)), v855);
																				(v911, v912) = (v918, v922);
																				break 'b196;
																			} else {
																				(v911, v912) = (v854, v855);
																				break 'b196;
																			}
																		} else {
																			(v911, v912) = (v854, v855);
																			break 'b196;
																		}
																	}
																	v913 = bic_r(v860, v262);
																	v914 = any(&v913);
																	if v914 {
																		v925 = v853.wrapping_add(1u32);
																		(v852, v853, v854, v855) = (v913, v925, v911, v912);
																		continue 'l105;
																	} else {
																		v848 = v912;
																		break 'b94;
																	}
																} else {
																	v848 = v855;
																	break 'b94;
																}
															} else {
																v848 = v855;
																break 'b94;
															}
														}
													} else {
														v848 = v778;
														break 'b94;
													}
												}
												if v264 {
													v928 = v777.wrapping_add(1u32);
													if v264 {
														if ((v928 < 8u32)) {
															(v777, v778) = (v928, v848);
															continue 'l50;
														} else {
															v780 = v848;
															break 'b51;
														}
													} else {
														v780 = v848;
														break 'b51;
													}
												} else {
													v780 = v848;
													break 'b51;
												}
											}
										}
									} else {
										v780 = splat64(0u64 as u64);
										break 'b51;
									}
								}
								if v264 {
									(v938, v939, v940) = (v263, 0u32, splat(v195 as u32));
									'l66: loop {
										'b86: {
											v941 = any(&v938);
											if v941 {
												v946 = splat(if ((v939 < v170)) { u32::MAX } else { 0 });
												v947 = and_r(v938, v946);
												v948 = any(&v947);
												if v948 {
													'b108: {
														v951 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v947, v150, v159, v162, v939, v166, v168);
														v952 = (v951 == 4294967295u32);
														if v952 {
															v960 = splat(if v952 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v956 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v947, v150, v159, v162, v939, v166);
															v958 = bsl_r(v947, splat(if ((!v956)) { u32::MAX } else { 0 }), splat(if v952 { u32::MAX } else { 0 }));
															v960 = v958;
															break 'b108;
														}
													}
													'b134: {
														v961 = v960;
														v962 = and_r(v947, v961);
														v963 = bic_r(v947, v962);
														v964 = bic_r(v963, v262);
														v965 = any(&v964);
														if v965 {
															v968 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v974 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v968.wrapping_mul(v939).wrapping_add(3u32))) as u64)));
															(((v974 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v940))[last(&v964)] as u32));
															v978 = bsl_r(v964, add_r(v940, splat(1u32 as u32)), v940);
															v981 = v978;
															break 'b134;
														} else {
															v981 = v940;
															break 'b134;
														}
													}
													v982 = bic_r(v947, v262);
													v983 = any(&v982);
													if v983 {
														v985 = v939.wrapping_add(1u32);
														(v938, v939, v940) = (v982, v985, v981);
														continue 'l66;
													} else {
														v943 = v981;
														break 'b86;
													}
												} else {
													v943 = v940;
													break 'b86;
												}
											} else {
												v943 = v940;
												break 'b86;
											}
										}
										if v264 {
											'b122: {
												(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v943)[last(&v263)] as u32));
												if v264 {
													(v992, v993) = (0u32, v780);
													'l121: loop {
														(v999, v1000, v1001) = (v263, 0u32, splat(0u32 as u32));
														'l135: loop {
															'b156: {
																v1002 = any(&v999);
																if v1002 {
																	v1013 = splat(if ((v1000 < v170)) { u32::MAX } else { 0 });
																	v1014 = and_r(v999, v1013);
																	v1015 = any(&v1014);
																	if v1015 {
																		'b172: {
																			v1018 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v1014, v150, v159, v162, v1000, v166, v168);
																			v1019 = (v1018 == v992);
																			if v1019 {
																				v1022 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v1014, v150, v159, v162, v1000, v166);
																				v1024 = bsl_r(v1014, splat(if ((!v1022)) { u32::MAX } else { 0 }), splat(if v1019 { u32::MAX } else { 0 }));
																				v1027 = v1024;
																				break 'b172;
																			} else {
																				v1027 = splat(if v1019 { u32::MAX } else { 0 });
																				break 'b172;
																			}
																		}
																		v1028 = v1027;
																		v1029 = and_r(v1014, v1028);
																		v1031 = bsl_r(v1029, add_r(v1001, splat(1u32 as u32)), v1001);
																		v1032 = bic_r(v1014, v262);
																		v1033 = any(&v1032);
																		if v1033 {
																			v1035 = v1000.wrapping_add(1u32);
																			(v999, v1000, v1001) = (v1032, v1035, v1031);
																			continue 'l135;
																		} else {
																			v1004 = v1031;
																			break 'b156;
																		}
																	} else {
																		v1004 = v1001;
																		break 'b156;
																	}
																} else {
																	v1004 = v1001;
																	break 'b156;
																}
															}
															'b175: {
																v1006 = ceq_r(v1004, splat(0u32 as u32));
																v1007 = and_r(v263, v1006);
																v1008 = bic_r(v263, v1007);
																v1009 = bic_r(v1008, v262);
																v1010 = any(&v1009);
																if v1010 {
																	'b186: {
																		v1042 = (((v102.wrapping_add((((5u32.wrapping_add(v992) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v1043 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v1009, v87, v1042);
																		v1044 = (words2(v1004)[first(&v1009) & 7] as u32);
																		v1045 = i2e1f70c4a9369532(cx, fp.wrapping_add(32256), v1009, v1043, v1044);
																		if ((v1045 == 4294967295u32)) {
																			(v1053, v1054, v1055, v1056) = (v1009, 0u32, splat(268435455u32 as u32), v993);
																			break 'b186;
																		} else {
																			(v1053, v1054, v1055, v1056) = (v1009, 0u32, splat(v1045 as u32), v993);
																			break 'b186;
																		}
																	}
																	'l186: loop {
																		v1057 = any(&v1053);
																		if v1057 {
																			v1060 = splat(if ((v1054 < v170)) { u32::MAX } else { 0 });
																			v1061 = and_r(v1053, v1060);
																			v1062 = any(&v1061);
																			if v1062 {
																				'b221: {
																					v1065 = i4683bb6a7e0ee2c0(cx, fp.wrapping_add(32256), v1061, v150, v159, v162, v1054, v166, v168);
																					v1066 = (v1065 != v992);
																					if v1066 {
																						v1073 = splat(if v1066 { u32::MAX } else { 0 });
																						break 'b221;
																					} else {
																						v1070 = if87e4265005cd32e(cx, fp.wrapping_add(32256), v1061, v150, v159, v162, v1054, v166);
																						v1071 = bsl_r(v1061, splat(if v1070 { u32::MAX } else { 0 }), splat(if v1066 { u32::MAX } else { 0 }));
																						v1073 = v1071;
																						break 'b221;
																					}
																				}
																				'b233: {
																					v1074 = v1073;
																					v1075 = and_r(v1061, v1074);
																					v1076 = bic_r(v1061, v1075);
																					v1077 = bic_r(v1076, v262);
																					v1078 = any(&v1077);
																					if v1078 {
																						v1081 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1087 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1081.wrapping_mul(v1054).wrapping_add(3u32))) as u64)));
																						(((v1087 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1055))[last(&v1077)] as u32));
																						v1091 = cne_r(v1055, splat(268435455u32 as u32));
																						v1092 = and_r(v1077, v1091);
																						v1094 = bsl_r(v1092, add_r(v1055, splat(1u32 as u32)), v1055);
																						v1096 = bsl_w(v1092, add64(v1056, splat64(1u64 as u64)), v1056);
																						(v1099, v1100) = (v1094, v1096);
																						break 'b233;
																					} else {
																						(v1099, v1100) = (v1055, v1056);
																						break 'b233;
																					}
																				}
																				v1101 = bic_r(v1061, v262);
																				v1102 = any(&v1101);
																				if v1102 {
																					v1104 = v1054.wrapping_add(1u32);
																					(v1053, v1054, v1055, v1056) = (v1101, v1104, v1099, v1100);
																					continue 'l186;
																				} else {
																					v1049 = v1100;
																					break 'b175;
																				}
																			} else {
																				v1049 = v1056;
																				break 'b175;
																			}
																		} else {
																			v1049 = v1056;
																			break 'b175;
																		}
																	}
																} else {
																	v1049 = v993;
																	break 'b175;
																}
															}
															if v264 {
																v1107 = v992.wrapping_add(1u32);
																if v264 {
																	if ((v1107 < 8u32)) {
																		(v992, v993) = (v1107, v1049);
																		continue 'l121;
																	} else {
																		v995 = v1049;
																		break 'b122;
																	}
																} else {
																	v995 = v1049;
																	break 'b122;
																}
															} else {
																v995 = v1049;
																break 'b122;
															}
														}
													}
												} else {
													v995 = v780;
													break 'b122;
												}
											}
											if v264 {
												v1115 = v244.wrapping_add(344u64);
												v1116 = (((v1115 as u64)) as *const u64).read_unaligned();
												(((v1115 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1116 as u64), v995))[last(&v263)] as u64));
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
		}
	}
}

/// `atoms_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3c541a2bf1e53117(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `po_entry`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3cc590668fc936b7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u64, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v46: R<2>;
	let mut v51: bool;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v53: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v89: u32;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v101: R<4>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	'b4: {
		v1 = k;
		v112 = fla((fp as u64).wrapping_add(0), 4);
		v113 = (fp as u64).wrapping_add(0);
		v114 = a3.wrapping_sub(v113);
		v115 = add64(v112, splat64(v114 as u64));
		v116 = fla((fp as u64).wrapping_add(0), 4);
		v117 = (fp as u64).wrapping_add(0);
		v118 = a4.wrapping_sub(v117);
		v119 = add64(v116, splat64(v118 as u64));
		v21 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
		v23 = lda_u64(add64(a1, splat64(24u64 as u64)), v1);
		v25 = lda_u64(add64(a1, splat64(32u64 as u64)), v1);
		v26 = i3a1883b172ee9adb(cx, fp.wrapping_add(21504), v1, a0, v23, v25, a2);
		v27 = i22882db191c11df5(cx, fp.wrapping_add(21504), v1, a0, v21, v26, splat(5u32 as u32));
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v30 = lda_u64(a1, v1);
		v31 = iaf39666cc1d63068(cx, fp.wrapping_add(11776), v1, a0, a1, a2);
		v32 = i667364f0b6790664(cx, fp.wrapping_add(11776), v1, v30, v27, v31);
		v34 = cne_r(v32, splat(4294967295u32 as u32));
		v35 = and_r(v1, v34);
		v36 = bic_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			v39 = lo::<2, 4>(v27);
			v40 = add64(a1, splat64(8u64 as u64));
			v41 = lda_u64(v40, v36);
			v43 = lda_u32_o(add64(v41, splat64(320u64 as u64)), v36);
			(v48, v49, v50) = (v36, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v51 = any(&v48);
					if v51 {
						v61 = clt_r(splat(v49 as u32), v43);
						v64 = and_r(v61, ceq_r(v50, splat(4294967295u32 as u32)));
						v65 = and_r(v48, v64);
						v66 = any(&v65);
						if v66 {
							v69 = cne_r(v39, splat(0u32 as u32));
							v70 = v69;
							v71 = and_r(v65, v70);
							v72 = lda_u64(v40, v71);
							v79 = lda_u32(add64(v72, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v49).wrapping_add(0u32))) as u64)) as u64)), v71);
							v82 = and_r(v69, ceq_r(v79, v39));
							v83 = and_r(v65, v82);
							v84 = bsl_r(v83, splat(v49 as u32), v50);
							v85 = bic_r(v65, v35);
							v86 = any(&v85);
							if v86 {
								v89 = v49.wrapping_add(1u32);
								(v48, v49, v50) = (v85, v89, v84);
								continue 'l3;
							} else {
								v53 = v84;
								break 'b9;
							}
						} else {
							v53 = v50;
							break 'b9;
						}
					} else {
						v53 = v50;
						break 'b9;
					}
				}
				v55 = ceq_r(v53, splat(4294967295u32 as u32));
				v56 = and_r(v36, v55);
				v57 = orr_r(v35, v56);
				v58 = bic_r(v36, v57);
				v59 = any(&v58);
				if v59 {
					v92 = lda_u64(v40, v58);
					v93 = mul_r(splat(8u32 as u32), v53);
					v99 = lda_u32_o(add64(v92, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v93, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v58);
					{ let v = v99; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v58, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v101 = lda_u64(v40, v58);
					v107 = lda_u32_o(add64(v101, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v93, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v58);
					{ let v = v107; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v58, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v109 = bsl_r(v58, v53, splat(4294967295u32 as u32));
					v46 = v109;
					break 'b4;
				} else {
					v46 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v46 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v46;
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3cd417632e3d0ee4(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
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
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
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
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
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

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3ce4f7b67dbf6965(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v143 = iae5209cdf4b927cb(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `clif_f17_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3cfe27887cfd7385(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = ia75d4123cbbbee01(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v9 = icd3f22fc0af0eba4(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3d1ed76f31dddc60(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: u32;
	let mut v125: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(38912);
	ifda0216f638d56dc(cx, fp.wrapping_add(22016), v10, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v10) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ic2c17aa8155b9af3(cx, fp.wrapping_add(22016), v10, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = ib9bd12cf59c960a7(cx, fp.wrapping_add(22016), v10, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v74 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v10, v98);
			v100 = bic_r(v10, v99);
			v101 = any(&v100);
			if v101 {
				'b14: {
					v104 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v105 = if4efe24dd03617c6(cx, fp.wrapping_add(22016), v100, v53, v104);
					v107 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v108 = if4efe24dd03617c6(cx, fp.wrapping_add(22016), v100, v53, v107);
					v110 = (((v105.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
					v112 = 336u32.wrapping_add(1704u32.wrapping_mul(v110));
					if v101 {
						if ((0u32 < v110)) {
							(v115, v116) = (0u32, 0u32);
							'l15: loop {
								'b18: {
									v122 = (((v108.wrapping_add(((336u32.wrapping_add(1704u32.wrapping_mul(v115)).wrapping_add(416u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v122 != 0u32)) {
										(((v108.wrapping_add(((v112.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *mut u32).write_unaligned(v115);
										v143 = v116.wrapping_add(1u32);
										v146 = v143;
										break 'b18;
									} else {
										v146 = v116;
										break 'b18;
									}
								}
								if v101 {
									v148 = v115.wrapping_add(1u32);
									if v101 {
										if ((v148 < v110)) {
											(v115, v116) = (v148, v146);
											continue 'l15;
										} else {
											v125 = v146;
											break 'b14;
										}
									} else {
										v125 = v146;
										break 'b14;
									}
								} else {
									v125 = v146;
									break 'b14;
								}
							}
						} else {
							v125 = 0u32;
							break 'b14;
						}
					} else {
						v125 = 0u32;
						break 'b14;
					}
				}
				(((v108.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v125);
				(((v108.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v108.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v110);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `span_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3d278b8333390b19(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v25: R<2>;
	let mut v20: R<4>;
	let mut v21: i64;
	let mut v23: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v21 = (a4 as i64);
			v23 = lo::<2, 4>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
			v25 = v23;
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v25);
	v27 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v27, 1, v0, splat(a3 as u32));
	return ;
}

