//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `clif_bloom_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0e42bce730e0ec8c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v53: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v43 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = i11722694dbd53e5b(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0e444dc46d6179cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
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
			v38 = i027c0fe64d458d59(cx, fp.wrapping_add(3072), v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0edadd52b1c73f77(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
}

/// `ch_step_arg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0ee2257415bb5b90(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: i64;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v16 = i99e1724416cc1857(cx, fp.wrapping_add(17408), v1, a0, v15, a4, 2u32);
		v17 = i99e1724416cc1857(cx, fp.wrapping_add(17408), v1, a0, v15, a4, 3u32);
		v18 = i99e1724416cc1857(cx, fp.wrapping_add(9728), v1, a0, v15, a4, 4u32);
		v20 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
		v22 = eq64(v18, splat64(((v20 as i64)) as u64));
		v23 = v22;
		v24 = and_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = add_r(a5, splat(1u32 as u32));
			v28 = idbaddcd4a3ed8193(cx, fp.wrapping_add(9728), v24, a0, a2, a3, v16, v17);
			v30 = bsl_r(v24, ceq_r(v27, v28), v22);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v22;
			break 'b3;
		}
	}
	v34 = v33;
	v35 = bic_r(v1, v34);
	v36 = ((-1i64 as i32) as i64);
	v39 = i5988e2cd0ce8dbfb(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v16, v17, bsl_w(v35, cat_w(a5, R([vdupq_n_u32(0); 2])), splat64(v36 as u64)));
	return v39;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0ee2e4efa75bd47e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i4a2f800bba0423f2(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
		v15 = i027e24201ff6a4ea(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v20 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v3, a0, v15, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v13)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return ((v20 & v30));
}

/// `blooms_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f34bd395a4e6d7f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `po_joins`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f43457ab5e46d45(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v7 = i8832db4e6447f9eb(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v8 = lda_u64(a1, v3);
		v10 = lda_u32_o(add64(v8, splat64(424u64 as u64)), v3);
		v12 = ne64(v7, cat_w(v10, R([vdupq_n_u32(0); 2])));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v14);
			v19 = lda_u32_o(add64(v17, splat64(420u64 as u64)), v14);
			v22 = bsl_r(v14, ne64(v7, cat_w(v19, R([vdupq_n_u32(0); 2]))), v12);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v12;
			break 'b3;
		}
	}
	'b6: {
		v26 = v25;
		v27 = and_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(a1, v27);
			v32 = lda_u32_o(add64(v30, splat64(428u64 as u64)), v27);
			v35 = bsl_r(v27, ne64(v7, cat_w(v32, R([vdupq_n_u32(0); 2]))), v25);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v25;
			break 'b6;
		}
	}
	return v38;
}

/// `semi_change_semi_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f54dd4c6ec8417f(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v7: R<2>;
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
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v119: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(38400);
	i9c8e94a77e689ade(cx, fp.wrapping_add(21504), v7, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v7) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(21504), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(21504), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v50) as u64)));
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
			v123 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v124 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v7, v52, v123);
			v126 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v127 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v7, v52, v126);
			v129 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v130 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v7, v52, v129);
			ie45a23f26ccac7c6(cx, fp.wrapping_add(21504), v7, v52, v70, true, v124, v127, v130, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f7f9e761d05541a(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `ch_mark_ranges`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0fc24d9ccec1a782(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: bool, a6: u64) {
	let mut v4: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v62: bool;
	let mut v58: u32;
	let mut v59: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v66: u32;
	let mut v127: R<2>;
	let mut v123: bool;
	let mut v69: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v141: R<2>;
	let mut v138: bool;
	let mut v139: i32;
	let mut v152: u32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v142: R<2>;
	let mut v85: bool;
	let mut v88: bool;
	let mut v100: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v90: u32;
	v4 = k;
	v27 = (((a0.wrapping_add(((a4.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = a4.wrapping_add(48u32);
	if ((0u32 < v27)) {
		(v31, v32) = (v28, 0u32);
		'l3: loop {
			'b8: {
				v36 = (((a0.wrapping_add(((v31.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v40 = v31.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))));
				v43 = a0.wrapping_add(((v31.wrapping_add(12u32) as u64)));
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v48 = (((a0.wrapping_add(((v31.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v50 = (v44 & ((!503316480u32)));
				v51 = ib6a95c2c99f09a6b(cx, fp.wrapping_add(5632), v4, a0, v31);
				if v51 {
					if ((v48 != 4294967295u32)) {
						v58 = v32.wrapping_add(1u32);
						v59 = any(&v4);
						if v59 {
							if ((v58 < v27)) {
								(v64, v65, v66) = (v40, false, v58);
								'l18: loop {
									'b33: {
										v69 = (((a0.wrapping_add(((v64 as u64))) as u64)) as *const u32).read_unaligned();
										if ((v69 == 5u32)) {
											'b36: {
												v80 = (((a0.wrapping_add(((v64.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v81 = (v80 & 255u32);
												v82 = (v81 >= 2u32);
												if v82 {
													v85 = (v81 <= 5u32);
													v88 = v85;
													break 'b36;
												} else {
													v88 = v82;
													break 'b36;
												}
											}
											if v88 {
												v90 = i36c279f0dc7aa54a(cx, fp.wrapping_add(5632), v4, a0, v64, v48, 0u32);
												if ((v90 != 0u32)) {
													v96 = true;
													break 'b33;
												} else {
													v96 = v65;
													break 'b33;
												}
											} else {
												v96 = v65;
												break 'b33;
											}
										} else {
											v96 = v65;
											break 'b33;
										}
									}
									v100 = (((a0.wrapping_add(((v64.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v104 = v64.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v100))));
									if v59 {
										v106 = v66.wrapping_add(1u32);
										if v59 {
											if ((v106 < v27)) {
												(v64, v65, v66) = (v104, v96, v106);
												continue 'l18;
											} else {
												v62 = v96;
												break 'b8;
											}
										} else {
											v62 = v96;
											break 'b8;
										}
									} else {
										v62 = v96;
										break 'b8;
									}
								}
							} else {
								v62 = false;
								break 'b8;
							}
						} else {
							v62 = false;
							break 'b8;
						}
					} else {
						v62 = false;
						break 'b8;
					}
				} else {
					v62 = false;
					break 'b8;
				}
			}
			'b17: {
				if v62 {
					'b19: {
						v117 = (((a0.wrapping_add(((v31.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v118 = (v117 == a3);
						if v118 {
							v127 = splat(if v118 { u32::MAX } else { 0 });
							break 'b19;
						} else {
							'b28: {
								if a5 {
									v135 = ib1a8ffb34c04d5eb(cx, fp.wrapping_add(5632), v4, a6, v117, a3, true);
									v136 = and_r(v135, splat(1));
									v141 = v136;
									break 'b28;
								} else {
									v138 = id38abab0b0796281(cx, fp.wrapping_add(5632), v4, a0, a1, a2, v117, a3);
									v139 = (v138 as i32);
									v141 = splat(v139 as u32);
									break 'b28;
								}
							}
							v142 = cne_r(v141, R([vdupq_n_u32(0); 2]));
							v127 = v142;
							break 'b19;
						}
					}
					v128 = v127;
					v129 = and_r(v4, v128);
					v130 = bic_r(v4, v128);
					v132 = bsl_r(v129, splat(((v50 | 268435456u32)) as u32), splat(v50 as u32));
					v133 = any(&v130);
					if v133 {
						v146 = i0d957a6850a9e10c(cx, fp.wrapping_add(5632), v130, a0, v31, v27.wrapping_sub(1u32).wrapping_sub(v32));
						v149 = bsl_r(v130, orr_r(v132, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v146.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))); r += 1; } R(_o) })), v132);
						v121 = v149;
						break 'b17;
					} else {
						v121 = v132;
						break 'b17;
					}
				} else {
					v121 = splat(v50 as u32);
					break 'b17;
				}
			}
			(((v43 as u64)) as *mut u32).write_unaligned((words2(v121)[last(&v4)] as u32));
			v123 = any(&v4);
			if v123 {
				v152 = v32.wrapping_add(1u32);
				if v123 {
					if ((v152 < v27)) {
						(v31, v32) = (v40, v152);
						continue 'l3;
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

/// `probe_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0fe57e9ecf0dca34(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<2>;
	let mut v33: u64;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	v2 = k;
	v33 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v33 as u64) as *mut u8, 176);
	v35 = fla((fp as u64).wrapping_add(18432), 384);
	v36 = add64(splat64(a2 as u64), v35);
	v37 = add64(v36, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 384), [(v33.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(320u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(324u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(328u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(332u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(336u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(340u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(65u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(344u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(360u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(368u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(376u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	return ;
}

/// `wave_semi_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i100d83ad96da7ae3(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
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
				v66 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v58, v64);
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
								v141 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v58, v86, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `blooms_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i10104a0b6152b040(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20) = (v1, 0u32, splat(0u32 as u32));
			'l3: loop {
				v21 = any(&v18);
				if v21 {
					v24 = lda_u32(add64(a0, splat64(24u64 as u64)), v18);
					v26 = clt_r(splat(v19 as u32), v24);
					v27 = and_r(v18, v26);
					v28 = any(&v27);
					if v28 {
						v35 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v19.wrapping_mul(16u32)) as u64)) as u64)), v27);
						v37 = ceq_r(v35, splat(16u32 as u32));
						v38 = bic_r(v27, v37);
						v41 = bsl_r(v27, add_r(v20, bsl_r(v38, splat(0u32 as u32), splat(1u32 as u32))), v20);
						if v28 {
							v44 = v19.wrapping_add(1u32);
							(v18, v19, v20) = (v27, v44, v41);
							continue 'l3;
						} else {
							v16 = v41;
							break 'b4;
						}
					} else {
						v16 = v20;
						break 'b4;
					}
				} else {
					v16 = v20;
					break 'b4;
				}
			}
		} else {
			v14 = i0f34bd395a4e6d7f(cx, fp.wrapping_add(0), v1, v7);
			v16 = splat(v14 as u32);
			break 'b4;
		}
	}
	return v16;
}

/// `wv_given`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i10108af0347c364d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v96: u32;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: u32;
	'b3: {
		v4 = k;
		v27 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v32 = add_r(a3, splat(4u32 as u32));
		v35 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v32), 1);
		v36 = i99181a855574700e(cx, fp.wrapping_add(12288), v4, v27, v35);
		v37 = ceq_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = bic_r(v4, v38);
		v40 = any(&v39);
		if v40 {
			v43 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v43 as u32), a1), splat(1u32 as u32))));
			v50 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v39, v47), 1);
			v54 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(0u32 as u32))));
			v57 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v39, v54), 1);
			v59 = bsl_r(v39, cne_r(v57, v36), v37);
			v62 = v59;
			break 'b3;
		} else {
			v62 = v37;
			break 'b3;
		}
	}
	'b6: {
		v63 = v62;
		v64 = bic_r(v4, v63);
		v65 = any(&v64);
		if v65 {
			v67 = a0.wrapping_add(200u64);
			v69 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v73 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v69 as u32), a1), splat(1u32 as u32))));
			v76 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v64, v73), 1);
			v77 = ic1ae545509000fb4(cx, fp.wrapping_add(12288), v64, v67, v76);
			v79 = bsl_r(v64, ceq_r(v77, R([vdupq_n_u32(0); 2])), v62);
			v82 = v79;
			break 'b6;
		} else {
			v82 = v62;
			break 'b6;
		}
	}
	'b11: {
		v83 = v82;
		v84 = and_r(v4, v83);
		v85 = bic_r(v4, v84);
		v86 = any(&v85);
		if v86 {
			v91 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v36), splat(2u32 as u32))));
			v94 = ldg_u32_o((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v85, v91), 1);
			v96 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v100 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v96 as u32), a1), splat(4u32 as u32))));
			v103 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v85, v100), 1);
			v105 = ceq_r(v94, splat(4294967295u32 as u32));
			v106 = and_r(v85, v105);
			v107 = orr_r(v84, v106);
			v108 = bic_r(v85, v107);
			v109 = any(&v108);
			if v109 {
				(v116, v117, v118, v119) = (v108, 0u32, splat(if false { u32::MAX } else { 0 }), v107);
				'l12: loop {
					'b17: {
						v120 = any(&v116);
						if v120 {
							v127 = add_r(a3, splat(8u32 as u32));
							v130 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v116, v127), 1);
							v132 = clt_r(splat(v117 as u32), v130);
							v133 = and_r(v116, v132);
							v134 = any(&v133);
							if v134 {
								'b20: {
									v139 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v117)));
									v140 = add_r(a3, splat(v139 as u32));
									v143 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v133, v140), 1);
									v144 = ceq_r(v143, splat(3u32 as u32));
									v145 = v144;
									v146 = and_r(v133, v145);
									v147 = any(&v146);
									if v147 {
										v150 = i16e5fbe44cdb2816(cx, fp.wrapping_add(12288), v146, a0, v27, v36, v94, v103, v117);
										v151 = add_r(v140, splat(4u32 as u32));
										v154 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v146, v151), 1);
										v157 = ie0ba4d27e637fb0c(cx, fp.wrapping_add(12288), v146, a0, v27, v36, v94, v103, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v154.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
										v159 = bsl_r(v146, ne64(v150, v157), v144);
										v162 = v159;
										break 'b20;
									} else {
										v162 = v144;
										break 'b20;
									}
								}
								'b25: {
									v163 = v162;
									v164 = and_r(v133, v163);
									v165 = bsl_r(v164, splat(if false { u32::MAX } else { 0 }), v118);
									v166 = orr_r(v119, v164);
									v167 = bic_r(v133, v166);
									v168 = any(&v167);
									if v168 {
										'b26: {
											v170 = ceq_r(v143, splat(4u32 as u32));
											v172 = orr_r(v170, ceq_r(v143, splat(5u32 as u32)));
											v173 = v172;
											v174 = and_r(v167, v173);
											v175 = any(&v174);
											if v175 {
												v183 = i16e5fbe44cdb2816(cx, fp.wrapping_add(12288), v174, a0, v27, v36, v94, v103, v117);
												v184 = add_r(v140, splat(8u32 as u32));
												v187 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v174, v184), 1);
												v188 = cat_w(v187, R([vdupq_n_u32(0); 2]));
												v189 = add_r(v140, splat(12u32 as u32));
												v192 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v174, v189), 1);
												v198 = bsl_r(v174, ne64(v183, orr_r(v188, shl64(cat_w(v192, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v172);
												v201 = v198;
												break 'b26;
											} else {
												v201 = v172;
												break 'b26;
											}
										}
										v202 = v201;
										v203 = and_r(v167, v202);
										v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v165);
										v205 = orr_r(v166, v203);
										(v178, v179) = (v205, v204);
										break 'b25;
									} else {
										(v178, v179) = (v166, v165);
										break 'b25;
									}
								}
								v180 = bic_r(v133, v178);
								v181 = any(&v180);
								if v181 {
									v207 = v117.wrapping_add(1u32);
									(v116, v117, v118, v119) = (v180, v207, v179, v178);
									continue 'l12;
								} else {
									(v122, v123) = (v178, v179);
									break 'b17;
								}
							} else {
								(v122, v123) = (v119, v118);
								break 'b17;
							}
						} else {
							(v122, v123) = (v119, v118);
							break 'b17;
						}
					}
					v124 = bic_r(v108, v122);
					v125 = bsl_r(v124, splat(if true { u32::MAX } else { 0 }), v123);
					v112 = v125;
					break 'b11;
				}
			} else {
				v112 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v112 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v112;
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i10612b21b5f7284d(cx: Cx) {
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
	i06b53da7edc06342(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `item_digest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1080e191d83fa81c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v17: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v19: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v20: R<4>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32_o(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = id21c91c52331dd0a(cx, fp.wrapping_add(8704), v24, a0, a1, splat(v15 as u32));
					v30 = if3a19ac111e31064(cx, fp.wrapping_add(8704), v24, 0u64, 0u32, v16, v28);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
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
		v20 = icb712607ec6cc54d(cx, fp.wrapping_add(8704), v2, 0u64, 0u32, v19, 24301u64);
		return v20;
	}
}

/// `key_len`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i10a0eb4c037b3f35(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v25: R<2>;
	let mut v17: R<4>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		if ((a1 == 4294967295u32)) {
			v12 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v14 = lda_u32_o(add64(v12, splat64(0u64 as u64)), v1);
			v25 = v14;
			break 'b3;
		} else {
			v17 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v23 = lda_u32_o(add64(v17, splat64(((64u32.wrapping_add(a1.wrapping_mul(16u32)).wrapping_add(4u32) as u64)) as u64)), v1);
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `chg_parts`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i10a4d9e6ceddf2fd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v0: R<2>;
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v56: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v76: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: bool;
	let mut v119: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: bool;
	let mut v128: bool;
	let mut v92: u32;
	let mut v100: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v141: bool;
	let mut v81: bool;
	let mut v111: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v132: bool;
	let mut v167: u64;
	let mut v168: u32;
	let mut v202: u32;
	let mut v210: u32;
	let mut v188: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v229: u32;
	let mut v182: u64;
	let mut v183: u32;
	let mut v234: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v625: u32;
	let mut v247: u32;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: u32;
	let mut v260: R<2>;
	let mut v265: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v275: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<4>;
	let mut v633: u64;
	let mut v327: R<2>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: R<4>;
	let mut v634: u64;
	let mut v336: R<2>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v635: u64;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v378: R<2>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v388: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v500: R<2>;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v401: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v417: R<2>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v433: R<2>;
	let mut v440: R<2>;
	let mut v447: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v458: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v544: R<4>;
	let mut v545: R<2>;
	let mut v553: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v521: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v621: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v576: R<2>;
	let mut v579: R<2>;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v491: R<2>;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v592: R<2>;
	let mut v594: R<4>;
	let mut v595: R<2>;
	'b4: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v22 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0 as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v22);
		if v28 {
			v30 = 0u32;
			'l3: loop {
				v31 = 2u32.wrapping_mul(v25);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(3u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v56 = any(&v0);
				if v56 {
					v61 = v30.wrapping_add(1u32);
					if v56 {
						if ((v61 < v22)) {
							v30 = v61;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'b12: {
		if v28 {
			v69 = 0u32;
			'l11: loop {
				'b19: {
					v71 = 2560u32.wrapping_add(24u32.wrapping_mul(v69));
					v75 = (((v23.wrapping_add(((v71.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v75 == 0u32);
					if v76 {
						v86 = (((v23.wrapping_add(((v71.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v87 = (v86 > 0u32);
						v90 = v87;
						break 'b19;
					} else {
						v90 = v76;
						break 'b19;
					}
				}
				'b28: {
					if v90 {
						v92 = 2u32.wrapping_mul(v25);
						v100 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v92.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v69))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v92.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v100))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v81 = any(&v0);
				if v81 {
					v111 = v69.wrapping_add(1u32);
					if v81 {
						if ((v111 < v22)) {
							v69 = v111;
							continue 'l11;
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
	}
	'b21: {
		if v28 {
			v119 = 0u32;
			'l20: loop {
				'b29: {
					v121 = 2560u32.wrapping_add(24u32.wrapping_mul(v119));
					v125 = (((v23.wrapping_add(((v121.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v125 == 0u32);
					if v126 {
						v137 = (((v23.wrapping_add(((v121.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 > 0u32);
						v141 = v138;
						break 'b29;
					} else {
						v141 = v126;
						break 'b29;
					}
				}
				'b40: {
					if ((!v141)) {
						break 'b40;
					} else {
						'b48: {
							v145 = 2u32.wrapping_mul(v25);
							v153 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v119))) as u64))) as u64)) as *const u32).read_unaligned();
							v157 = (((v23.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v157 & 2u32)) != 0u32)) {
								v167 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v153))) as u64)));
								v168 = (((v167 as u64)) as *const u32).read_unaligned();
								(((v167 as u64)) as *mut u32).write_unaligned(((v168 | 8u32)));
								break 'b48;
							} else {
								break 'b48;
							}
						}
						if ((((v157 & 1u32)) != 0u32)) {
							v182 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v153))) as u64)));
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							(((v182 as u64)) as *mut u32).write_unaligned(((v183 | 16u32)));
							break 'b40;
						} else {
							break 'b40;
						}
					}
				}
				v132 = any(&v0);
				if v132 {
					v188 = v119.wrapping_add(1u32);
					if v132 {
						if ((v188 < v22)) {
							v119 = v188;
							continue 'l20;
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
	}
	v128 = any(&v0);
	if v128 {
		if v128 {
			if v28 {
				(v198, v199, v200, v201) = (0u32, splat(0u32 as u32), splat(0u32 as u32), splat(v18 as u32));
				'l43: loop {
					'b55: {
						v202 = 2u32.wrapping_mul(v25);
						v210 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v202.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v198))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v210 != v198)) {
							(v217, v218, v219) = (v199, v200, v201);
							break 'b55;
						} else {
							v229 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v202.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v198))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v229 == 0u32)) {
								(v217, v218, v219) = (v199, v200, v201);
								break 'b55;
							} else {
								v234 = v202.wrapping_add(v22.wrapping_mul(3u32));
								v239 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v234.wrapping_add(v198))) as u64)));
								v240 = (((v239 as u64)) as *const u32).read_unaligned();
								if ((v240 != 4294967295u32)) {
									(v217, v218, v219) = (v199, v200, v201);
									break 'b55;
								} else {
									if v128 {
										(((v239 as u64)) as *mut u32).write_unaligned((words2(v199)[last(&v0)] as u32));
										v247 = v202.wrapping_add(v22.wrapping_mul(4u32));
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v247.wrapping_add(v198))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v199)[last(&v0)] as u32));
										v254 = add_r(v199, splat(1u32 as u32));
										v255 = add_r(v200, splat(1u32 as u32));
										v257 = v202.wrapping_add(v22.wrapping_mul(7u32));
										v260 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v200)));
										{ let i = words2(v260); stj_u32(v0, splat(v198 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v265 = v202.wrapping_add(v22.wrapping_mul(6u32));
										v270 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v265.wrapping_add(v198))) as u64)));
										v271 = (((v270 as u64)) as *const u32).read_unaligned();
										(((v270 as u64)) as *mut u32).write_unaligned(((v271 | 1u32)));
										v275 = v202.wrapping_add(v22.wrapping_mul(8u32));
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v198);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(1u32))) as u64))) as u64)) as *mut u32).write_unaligned(v198);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(2u32))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
										(v302, v303, v304, v305, v306) = (v0, splat(1u32 as u32), v254, v255, v201);
										'l70: loop {
											v307 = any(&v302);
											if v307 {
												v310 = cgt_r(v303, splat(0u32 as u32));
												v311 = and_r(v302, v310);
												v312 = any(&v311);
												if v312 {
													'b79: {
														v316 = mul_r(splat(4u32 as u32), sub_r(v303, splat(1u32 as u32)));
														v319 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), v316)));
														v322 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v319), 1);
														v323 = fla((fp as u64).wrapping_add(2304), 4);
														v633 = (fp as u64).wrapping_add(2304);
														v327 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(1u32 as u32)))));
														v329 = add64(splat64(v23 as u64), cat_w(v327, R([vdupq_n_u32(0); 2])));
														v330 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v327), 1);
														{ let v = v330; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v311, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v332 = fla((fp as u64).wrapping_add(2560), 4);
														v634 = (fp as u64).wrapping_add(2560);
														v336 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(2u32 as u32)))));
														v338 = add64(splat64(v23 as u64), cat_w(v336, R([vdupq_n_u32(0); 2])));
														v339 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v336), 1);
														{ let v = v339; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v311, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v341 = fla((fp as u64).wrapping_add(2816), 4);
														v635 = (fp as u64).wrapping_add(2816);
														v345 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(3u32 as u32)))));
														v347 = add64(splat64(v23 as u64), cat_w(v345, R([vdupq_n_u32(0); 2])));
														v348 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v345), 1);
														{ let v = v348; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v311, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v350 = i3a5be3c04fd18d3e(cx, fp.wrapping_add(4608), v311, splat64(a0 as u64), v633, v634, v635);
														v351 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														{ let i = words2(v327); stj_u32(v311, v351, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v353 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														{ let i = words2(v336); stj_u32(v311, v353, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v355 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														{ let i = words2(v345); stj_u32(v311, v355, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v358 = cne_r(v350, splat(4294967295u32 as u32));
														v359 = and_r(v311, v358);
														v360 = any(&v359);
														if v360 {
															'b80: {
																v364 = ceq_r(v350, v322);
																v365 = and_r(v359, v364);
																v366 = any(&v365);
																if v366 {
																	v378 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																	v380 = add64(splat64(v23 as u64), cat_w(v378, R([vdupq_n_u32(0); 2])));
																	v381 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v365, v378), 1);
																	{ let i = words2(v378); stj_u32(v365, orr_r(v381, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b80;
																} else {
																	break 'b80;
																}
															}
															'b87: {
																v388 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v234 as u32), v350)));
																v390 = add64(splat64(v23 as u64), cat_w(v388, R([vdupq_n_u32(0); 2])));
																v391 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v359, v388), 1);
																v393 = ceq_r(v391, splat(4294967295u32 as u32));
																v394 = and_r(v359, v393);
																v395 = bic_r(v359, v393);
																v396 = any(&v394);
																if v396 {
																	{ let i = words2(v388); stj_u32(v394, v304, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v401 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v350)));
																	{ let i = words2(v401); stj_u32(v394, v304, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v406 = bsl_r(v394, add_r(v304, splat(1u32 as u32)), v304);
																	v408 = bsl_r(v394, add_r(v305, splat(1u32 as u32)), v305);
																	v411 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v305)));
																	{ let i = words2(v411); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v417 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v350)));
																	v419 = add64(splat64(v23 as u64), cat_w(v417, R([vdupq_n_u32(0); 2])));
																	v420 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v394, v417), 1);
																	{ let i = words2(v417); stj_u32(v394, orr_r(v420, splat(1u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v423 = mul_r(splat(4u32 as u32), v303);
																	v426 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), v423)));
																	{ let i = words2(v426); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v433 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(1u32 as u32)))));
																	{ let i = words2(v433); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v440 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(2u32 as u32)))));
																	{ let i = words2(v440); stj_u32(v394, splat(0u32 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v447 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(3u32 as u32)))));
																	{ let i = words2(v447); stj_u32(v394, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v452 = bsl_r(v394, add_r(v303, splat(1u32 as u32)), v303);
																	(v455, v456, v457) = (v408, v452, v406);
																	break 'b87;
																} else {
																	(v455, v456, v457) = (v305, v303, v304);
																	break 'b87;
																}
															}
															v458 = any(&v395);
															if v458 {
																'b103: {
																	v462 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v350)));
																	v465 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v395, v462), 1);
																	v467 = cne_r(and_r(v465, splat(1u32 as u32)), splat(0u32 as u32));
																	v468 = v467;
																	v469 = and_r(v395, v468);
																	v470 = any(&v469);
																	if v470 {
																		v473 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v469, v388), 1);
																		v476 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
																		v479 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v469, v476), 1);
																		v481 = bsl_r(v469, clt_r(v473, v479), v467);
																		v484 = v481;
																		break 'b103;
																	} else {
																		v484 = v467;
																		break 'b103;
																	}
																}
																v485 = v484;
																v486 = and_r(v395, v485);
																v487 = any(&v486);
																if v487 {
																	v491 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
																	v493 = add64(splat64(v23 as u64), cat_w(v491, R([vdupq_n_u32(0); 2])));
																	v494 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v486, v388), 1);
																	{ let i = words2(v491); stj_u32(v486, v494, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v369, v370, v371, v372) = (v359, v455, v456, v457);
																	break 'b79;
																} else {
																	(v369, v370, v371, v372) = (v359, v455, v456, v457);
																	break 'b79;
																}
															} else {
																(v369, v370, v371, v372) = (v359, v455, v456, v457);
																break 'b79;
															}
														} else {
															(v369, v370, v371, v372) = (v3, v305, v303, v304);
															break 'b79;
														}
													}
													v373 = bic_r(v311, v369);
													v374 = any(&v373);
													if v374 {
														'b89: {
															v500 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
															v502 = add64(splat64(v23 as u64), cat_w(v500, R([vdupq_n_u32(0); 2])));
															v503 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v373, v500), 1);
															v506 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v234 as u32), v322)));
															v509 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v373, v506), 1);
															v511 = ceq_r(v503, v509);
															v512 = and_r(v373, v511);
															v513 = any(&v512);
															if v513 {
																(v527, v528, v529, v530) = (v512, v370, v306, splat(0u32 as u32));
																'l88: loop {
																	'b100: {
																		v531 = sub_r(v528, splat(1u32 as u32));
																		v532 = bsl_r(v527, v531, v528);
																		v535 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v531)));
																		v538 = ld_u32(base_on(&v527, 0u64.wrapping_add((v23 as u64))), ix_on(v527, v535), 1);
																		v539 = bsl_r(v527, v538, v529);
																		v542 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v539)));
																		v544 = add64(splat64(v23 as u64), cat_w(v542, R([vdupq_n_u32(0); 2])));
																		v545 = ld_u32(base_on(&v527, 0u64.wrapping_add((v23 as u64))), ix_on(v527, v542), 1);
																		{ let i = words2(v542); stj_u32(v527, and_r(v545, splat(((!1u32)) as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v553 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v202.wrapping_add(v22.wrapping_mul(5u32)) as u32), v539)));
																		{ let i = words2(v553); stj_u32(v527, v322, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v558 = bsl_r(v527, add_r(v530, splat(1u32 as u32)), v530);
																		v559 = any(&v527);
																		if v559 {
																			v567 = cne_r(v539, v322);
																			v568 = and_r(v527, v567);
																			v569 = any(&v568);
																			if v569 {
																				(v527, v528, v529, v530) = (v568, v532, v539, v558);
																				continue 'l88;
																			} else {
																				break 'b100;
																			}
																		} else {
																			break 'b100;
																		}
																	}
																	'b108: {
																		v561 = cgt_r(v558, splat(1u32 as u32));
																		v562 = v561;
																		v563 = bic_r(v512, v562);
																		v564 = any(&v563);
																		if v564 {
																			v576 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																			v579 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v563, v576), 1);
																			v582 = bsl_r(v563, cne_r(and_r(v579, splat(2u32 as u32)), splat(0u32 as u32)), v561);
																			v585 = v582;
																			break 'b108;
																		} else {
																			v585 = v561;
																			break 'b108;
																		}
																	}
																	v586 = v585;
																	v587 = and_r(v512, v586);
																	v588 = any(&v587);
																	if v588 {
																		v592 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																		v594 = add64(splat64(v23 as u64), cat_w(v592, R([vdupq_n_u32(0); 2])));
																		v595 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v587, v592), 1);
																		{ let i = words2(v592); stj_u32(v587, orr_r(v595, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v518, v519) = (v532, v539);
																		break 'b89;
																	} else {
																		(v518, v519) = (v532, v539);
																		break 'b89;
																	}
																}
															} else {
																(v518, v519) = (v370, v306);
																break 'b89;
															}
														}
														v521 = bsl_r(v373, sub_r(v371, splat(1u32 as u32)), v371);
														v523 = cgt_r(v521, splat(0u32 as u32));
														v524 = and_r(v373, v523);
														v525 = any(&v524);
														if v525 {
															v604 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), mul_r(splat(4u32 as u32), sub_r(v521, splat(1u32 as u32))))));
															v607 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v604), 1);
															v608 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v500), 1);
															v611 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v607)));
															v613 = add64(splat64(v23 as u64), cat_w(v611, R([vdupq_n_u32(0); 2])));
															v614 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v611), 1);
															v616 = clt_r(v608, v614);
															v617 = and_r(v524, v616);
															v618 = any(&v617);
															if v618 {
																v621 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v617, v500), 1);
																{ let i = words2(v611); stj_u32(v617, v621, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
																continue 'l70;
															} else {
																(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
																continue 'l70;
															}
														} else {
															(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
															continue 'l70;
														}
													} else {
														(v302, v303, v304, v305, v306) = (v311, v371, v372, v370, v306);
														continue 'l70;
													}
												} else {
													(v217, v218, v219) = (v304, v305, v306);
													break 'b55;
												}
											} else {
												(v217, v218, v219) = (v304, v305, v306);
												break 'b55;
											}
										}
									} else {
										(v217, v218, v219) = (v199, v200, v201);
										break 'b55;
									}
								}
							}
						}
					}
					if v128 {
						v625 = v198.wrapping_add(1u32);
						if v128 {
							if ((v625 < v22)) {
								(v198, v199, v200, v201) = (v625, v217, v218, v219);
								continue 'l43;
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

/// `pcol_whole`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i10b00c7b510fef42(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<2>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v12: bool;
	let mut v17: bool;
	let mut v15: bool;
	let mut v29: i64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: i64;
	let mut v27: i64;
	'b3: {
		v3 = k;
		v9 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v11 = i8dd844cef09aba2d(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		v12 = (v9 == 0u32);
		if v12 {
			v17 = v12;
			break 'b3;
		} else {
			v15 = (v9 >= 64u32);
			v17 = v15;
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v29 = v11;
			break 'b6;
		} else {
			v20 = (v11 as u64);
			v22 = v20.wrapping_shl(((v9 as u64)) as u32);
			v24 = i8dd844cef09aba2d(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v27 = (((v22 | ((v24 as u64)))) as i64);
			v29 = v27;
			break 'b6;
		}
	}
	return v29;
}

/// `key_cols`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i10ea7286ad2f4817(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i10f2010e77755cb8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: bool;
	let mut v40: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = i138aa4c30255d865(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
		v16 = (v15 != 4294967295u32);
		if v16 {
			v18 = (v12 != 0u32);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		if v21 {
			v24 = v14.wrapping_mul(8u32).wrapping_add(v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v32 = (((a0.wrapping_add(((v26.wrapping_add(128u32.wrapping_mul(v24)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32 != 0u32);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v21;
			break 'b6;
		}
	}
	'b9: {
		if v36 {
			v40 = v15;
			break 'b9;
		} else {
			v40 = 4294967295u32;
			break 'b9;
		}
	}
	return v40;
}

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i10fe14f6ad8b372d(cx: Cx) {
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
	i9caa54ec1166f6dc(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1154369ac4048a07(cx: Cx) {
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
	id747d0afd35a65ab(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i11722694dbd53e5b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v14: R<4>;
	let mut v21: R<4>;
	let mut v28: R<4>;
	let mut v35: R<4>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i118613b4917e07cc(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = ic2873acdd9279d2a(cx, fp.wrapping_add(4096), v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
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
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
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

/// `ch_pv_agg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i11b411027c17c0e0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ceq_r(a3, splat(4294967294u32 as u32));
				v29 = orr_r(v27, ceq_r(a3, splat(4294967295u32 as u32)));
				v30 = v29;
				v31 = bic_r(v0, v30);
				v32 = any(&v31);
				if v32 {
					v38 = iae054e90e645e2bc(cx, fp.wrapping_add(9728), v31, a0, a1, a3);
					v40 = bsl_r(v31, ceq_r(v38, R([vdupq_n_u32(0); 2])), v29);
					v43 = v40;
					break 'b6;
				} else {
					v43 = v29;
					break 'b6;
				}
			}
			v44 = v43;
			v45 = and_r(v0, v44);
			v46 = bic_r(v0, v45);
			v47 = any(&v46);
			if v47 {
				v50 = lda_u32(add64(a2, splat64(36u64 as u64)), v46);
				v52 = lda_u32(add64(a2, splat64(40u64 as u64)), v46);
				v54 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v46);
				v55 = ieb52b72c7efd60e1(cx, fp.wrapping_add(17408), v46, a0, v54, a3, splat(2u32 as u32));
				v56 = i7836e5a3fa238248(cx, fp.wrapping_add(9728), v46, a1, v50, v52, v55);
				v57 = bsl_r(v46, v56, splat(4294967295u32 as u32));
				v36 = v57;
				break 'b5;
			} else {
				v36 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v34 = i2bcb2b7c90218572(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `packed_perm`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i11c2925552d746c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v9, v13);
			'l3: loop {
				'b7: {
					v34 = v24.wrapping_add(((v29.wrapping_mul(200u32) as u64)));
					v36 = (((v34.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v36 == a1)) {
						v46 = orr_r(v30, v5);
						(v49, v50) = (v46, v34);
						break 'b7;
					} else {
						(v49, v50) = (v30, v31);
						break 'b7;
					}
				}
				v51 = bic_r(v5, v49);
				v52 = any(&v51);
				if v52 {
					v54 = v29.wrapping_add(1u32);
					if v52 {
						if ((v54 < v26)) {
							(v29, v30, v31) = (v54, v49, v50);
							continue 'l3;
						} else {
							(v39, v40) = (v49, v50);
							break 'b4;
						}
					} else {
						(v39, v40) = (v49, v50);
						break 'b4;
					}
				} else {
					(v39, v40) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v39, v40) = (v9, v13);
			break 'b4;
		}
	}
	v41 = bic_r(v5, v39);
	return (if any(&v41) { 0u64 } else { v40 });
}

/// `doc_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i11d2cfd29bbc35e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: R<4>;
	v3 = k;
	v9 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = if4d177b29973b08b(cx, fp.wrapping_add(19456), v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = if4d177b29973b08b(cx, fp.wrapping_add(19456), v3, a0, v16);
	v18 = (fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = if4d177b29973b08b(cx, fp.wrapping_add(19456), v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = if4d177b29973b08b(cx, fp.wrapping_add(19456), v3, a0, v26);
	v28 = fla((fp as u64).wrapping_add(7168), 184);
	v29 = (fp as u64).wrapping_add(7168);
	v30 = (fp as u64).wrapping_add(27136);
	i6e47d5d50a6b7dfa(cx, fp.wrapping_add(19456), v3, v13, v14, v17, v19, v21, v24, v27, v29.wrapping_sub(v30));
	v33 = fla((fp as u64).wrapping_add(13312), 184);
	cpyb((fp as u64).wrapping_add(13312).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(7168), &v3, 184);
	return ;
}

/// `enc_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i11d99515f7c0bc40(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<2>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v120: R<2>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		icd41a8218f7c7e3e(cx, fp.wrapping_add(8704), v2, a0, v88, splat(0u32 as u32), 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		icd41a8218f7c7e3e(cx, fp.wrapping_add(8704), v2, a0, v90, splat(0u32 as u32), 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = id139beb5ab48adf6(cx, fp.wrapping_add(8704), v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				icd41a8218f7c7e3e(cx, fp.wrapping_add(8704), v103, a0, v88, v99, v95, 8u32);
				i49f98886da33fffa(cx, fp.wrapping_add(8704), v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						icd41a8218f7c7e3e(cx, fp.wrapping_add(8704), v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						i49f98886da33fffa(cx, fp.wrapping_add(8704), v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `k0_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i11e79093f911fcb1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v120: u64;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v115: R<2>;
	'b5: {
		v1 = k;
		v26 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = add64(a0, splat64(36u64 as u64));
		v30 = (a1 as u64);
		v31 = v30.wrapping_mul(4u64);
		v32 = add64(v29, splat64(v31 as u64));
		v33 = lda_u32(v32, v28);
		v36 = and_r(v26, cne_r(v33, splat(4294967295u32 as u32)));
		v37 = and_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			'b6: {
				v40 = fla((fp as u64).wrapping_add(3328), 4);
				zrow((fp as u64).wrapping_add(3328), &v37, 36);
				{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v43 = fla((fp as u64).wrapping_add(3456), 4);
				{ let v = splat(6u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v45 = fla((fp as u64).wrapping_add(3584), 4);
				{ let v = splat(6u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v47 = fla((fp as u64).wrapping_add(3712), 4);
				{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v49 = fla((fp as u64).wrapping_add(3840), 4);
				{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v51 = fla((fp as u64).wrapping_add(3968), 4);
				{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v53 = fla((fp as u64).wrapping_add(4096), 4);
				{ let v = splat(2u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v55 = fla((fp as u64).wrapping_add(4224), 4);
				{ let v = splat(2u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v57 = fla((fp as u64).wrapping_add(4352), 4);
				{ let v = splat(6u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v37, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v120 = v31.wrapping_shl(5u64 as u32);
				v60 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v120 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v61 = add64(a0, splat64(72u64 as u64));
				v63 = add64(v61, splat64(v30.wrapping_mul(8u64) as u64));
				v64 = lda_u64(v63, v37);
				v65 = lda_u32(v32, v37);
				i32289030552f3ed7(cx, fp.wrapping_add(3072), v37, v64, v65, splat(0u32 as u32), a2);
				v67 = lda_u64(v63, v37);
				v68 = lda_u32(v32, v37);
				i32289030552f3ed7(cx, fp.wrapping_add(3072), v37, v67, v68, splat(1u32 as u32), a3);
				v71 = cgt_r(v60, splat(2u32 as u32));
				v72 = and_r(v37, v71);
				v73 = any(&v72);
				if v73 {
					v81 = lda_u64(v63, v72);
					v82 = lda_u32(v32, v72);
					i32289030552f3ed7(cx, fp.wrapping_add(3072), v72, v81, v82, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v87 = cgt_r(v60, splat(3u32 as u32));
				v88 = and_r(v37, v87);
				v89 = any(&v88);
				if v89 {
					v91 = lda_u64(v63, v88);
					v92 = lda_u32(v32, v88);
					i32289030552f3ed7(cx, fp.wrapping_add(3072), v88, v91, v92, splat(3u32 as u32), a5);
					v94 = lda_u64(v63, v88);
					v95 = lda_u32(v32, v88);
					i32289030552f3ed7(cx, fp.wrapping_add(3072), v88, v94, v95, splat(4u32 as u32), a6);
					v97 = lda_u64(v63, v88);
					v98 = lda_u32(v32, v88);
					i32289030552f3ed7(cx, fp.wrapping_add(3072), v88, v97, v98, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v102 = lda_u64(v63, v37);
			v103 = lda_u32(v32, v37);
			v105 = lda_u32(add64(a0, splat64(148u64 as u64)), v37);
			v107 = lda_u64_o(add64(v102, splat64(600u64 as u64)), v37);
			sta_u32_o(add64(v102, add64(v107, mul64(splat64(4u64 as u64), cat_w(v103, R([vdupq_n_u32(0); 2]))))), v37, v105);
			i227c97949e61718d(cx, fp.wrapping_add(4608), v37, v102, v103, v105);
			v115 = lda_u32(v32, v37);
			sta_u32(v32, v37, add_r(v115, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v76 = add64(a0, splat64(v31 as u64));
	v77 = lda_u32(v76, v1);
	sta_u32(v76, v1, add_r(v77, splat(1u32 as u32)));
	return ;
}

/// `intern_made_hash`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i12100deaa0bbb478(cx: Cx) {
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
	i17da5b70aafd9735(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

