//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_counts`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8a0523236757e367(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v46: u32;
	let mut v20: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v44: u32;
	'b3: {
		v1 = k;
		v15 = i19ffb396b0c0c786(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		if ((v15 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = ida31f755c971c697(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v27, a4);
			v32 = (((a0.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((!((((v32 & 16777216u32)) != 0u32)))) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v15).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = v44;
				break 'b3;
			}
		}
	}
	return v46;
}

/// `wv_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8a057bfd3b3fb241(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8a39931188fd4593(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u32 {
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
			v44 = i4322be08ceac6ffc(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a0, splat(a1 as u32), a2);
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

/// `k0_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8ae29cb9f08445d5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: R<4>;
	let mut v48: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a3);
	v20 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v22 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v20)));
	v28 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v34 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v36 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v34)));
	v42 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v48 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v54 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v56 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words2(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words2(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	ic2440c71df356882(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8af97431449d54dc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = i70a308e2e91aa5fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8b34e0b7d226efd9(cx: Cx) {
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
	i3af3d3965f56691f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8b4039c7b1516641(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> bool {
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
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: u32;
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
		i57ebd840bfec2d2a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i57ebd840bfec2d2a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v102 = true;
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = ie691299bb1e387f7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			if ((v99 == 4294967295u32)) {
				v102 = false;
				break 'b3;
			} else {
				i57ebd840bfec2d2a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, v99, v95, 8u32);
				i41799d1385c7a46d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v102 = true;
					break 'b3;
				} else {
					i57ebd840bfec2d2a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, v99.wrapping_add(8u32.wrapping_mul(v95)), v96, 8u32);
					i41799d1385c7a46d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a1, a2, v96, 1u32, a4, a5, a6, a7);
					v102 = true;
					break 'b3;
				}
			}
		}
	}
	return v102;
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8b7c0e050388c27e(cx: Cx) {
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
	i4a1f9e44b4117abd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_change_semi`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8b8a052263391a0b(cx: Cx) {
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
	ief89ed73dec8dcd6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `k0_relation`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8b9e20cf378f4128(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v13 = iaa6ae2f19342166c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			(((a3 as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v16)] as u32));
			(v22, v23) = (v16, 3u32);
			break 'b3;
		} else {
			(v22, v23) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v24 = bic_r(v0, v22);
		v25 = any(&v24);
		if v25 {
			v28 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
			v30 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v13));
			v33 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v24, v30), 1);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(cat_w(v33, R([vdupq_n_u32(0); 2])))[last(&v24)] as i64));
			v36 = bsl_r(v24, splat(4294967295u32 as u32), splat(v23 as u32));
			v39 = v36;
			break 'b6;
		} else {
			v39 = splat(v23 as u32);
			break 'b6;
		}
	}
	return v39;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8bc2900c67faede5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: i64;
	let mut v25: i64;
	let mut v17: u64;
	let mut v18: i64;
	let mut v20: i64;
	let mut v22: u32;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	let mut v35: i64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: i64;
	'b3: {
		v5 = k;
		v10 = i8ce294c2d4db2b58(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i1ac6dbab1edc32e3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = i8ce294c2d4db2b58(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i1ac6dbab1edc32e3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = ib16e67b0c3fc5fb8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = v20.wrapping_add(v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = ib16e67b0c3fc5fb8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = v30.wrapping_add(((v18 & (((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))))));
				v38 = (v20.wrapping_add(v18.wrapping_shr(v31 as u32)) as u64);
				v40 = v38.wrapping_shl(((v22 as u64)) as u32);
				v43 = (((v40 | ((v35 as u64)))) as i64);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `consolidate_encsum_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8bcbfebd3b001d22(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v57: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v55: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		i08f9df1af693902d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		i6f2528b792f47472(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25088);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28416);
		i9016a69adc091a4e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
		v40 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		core::ptr::copy((v38 as u64) as *const u8, (v29 as u64) as *mut u8, 104);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v44 = (((v33 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v50 = (cx.fp as u64).wrapping_add(25188);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (cx.fp as u64).wrapping_add(25184);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v55 = v51.wrapping_mul(v53).wrapping_mul(6u32);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `seq_b`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8c2bba88a804bf9b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	v0 = k;
	v17 = (((a0 as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v28 = fla((cx.fp as u64).wrapping_add(3840), 32);
	v30 = ceq_r(a2, splat(0u32 as u32));
	v31 = bic_r(v0, v30);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v31, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64).wrapping_add(3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(3844), 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(3848), 32);
	{ let i = words2(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(3852), 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(3856), 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v42 = fla((cx.fp as u64).wrapping_add(3860), 32);
	v50 = add_r(add_r(splat(v21 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v19 as u32), a1), splat(v23 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v53 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v50), 1);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(v53, a2), |j| (((cx.fp as u64).wrapping_add(3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v56 = fla((cx.fp as u64).wrapping_add(3864), 32);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(splat(v25 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v27 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(3868), 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(3840), &v0, 32);
	return ;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8c66cc175cd998bd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v142: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v195: R<2>;
	let mut v211: u32;
	let mut v212: bool;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v215: bool;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v234: u64;
	let mut v235: bool;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v227: u32;
	let mut v247: u32;
	let mut v248: u64;
	let mut v250: u32;
	let mut v251: bool;
	let mut v255: u32;
	let mut v256: bool;
	let mut v259: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v275: u32;
	let mut v277: u32;
	let mut v283: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v299: R<2>;
	let mut v304: u32;
	let mut v305: u64;
	let mut v307: u32;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v332: R<2>;
	let mut v333: u32;
	let mut v334: R<2>;
	let mut v793: u32;
	let mut v794: R<4>;
	let mut v796: R<4>;
	let mut v317: u32;
	let mut v319: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v335: bool;
	let mut v800: R<2>;
	let mut v801: u32;
	let mut v802: R<2>;
	let mut v322: u32;
	let mut v343: u32;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v337: R<2>;
	let mut v803: bool;
	let mut v954: R<2>;
	let mut v955: u32;
	let mut v956: R<2>;
	let mut v350: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v805: R<2>;
	let mut v957: bool;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v819: u32;
	let mut v820: bool;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v959: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v427: bool;
	let mut v823: u32;
	let mut v830: u32;
	let mut v833: R<2>;
	let mut v836: R<2>;
	let mut v857: u32;
	let mut v858: u64;
	let mut v859: u32;
	let mut v860: u32;
	let mut v864: R<4>;
	let mut v967: u32;
	let mut v968: bool;
	let mut v371: u32;
	let mut v377: u32;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: bool;
	let mut v868: R<2>;
	let mut v869: u32;
	let mut v870: R<2>;
	let mut v871: R<4>;
	let mut v976: R<2>;
	let mut v972: bool;
	let mut v974: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v435: u32;
	let mut v449: R<2>;
	let mut v450: u32;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v841: u32;
	let mut v843: R<2>;
	let mut v846: R<2>;
	let mut v872: bool;
	let mut v944: u32;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: bool;
	let mut v1008: u32;
	let mut v1009: R<4>;
	let mut v1011: R<4>;
	let mut v392: u32;
	let mut v393: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v401: R<2>;
	let mut v453: bool;
	let mut v847: R<2>;
	let mut v848: bool;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v984: u32;
	let mut v990: u64;
	let mut v994: R<2>;
	let mut v997: R<2>;
	let mut v1015: R<2>;
	let mut v1016: u32;
	let mut v1017: R<2>;
	let mut v405: R<4>;
	let mut v406: u64;
	let mut v408: u64;
	let mut v411: R<2>;
	let mut v412: u32;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v850: u32;
	let mut v880: u32;
	let mut v881: bool;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v1018: bool;
	let mut v1131: u64;
	let mut v1132: u64;
	let mut v418: R<2>;
	let mut v420: u32;
	let mut v466: u32;
	let mut v471: u32;
	let mut v473: u32;
	let mut v478: u32;
	let mut v482: u32;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v457: bool;
	let mut v897: R<2>;
	let mut v885: u32;
	let mut v892: u32;
	let mut v895: R<2>;
	let mut v1001: u32;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: bool;
	let mut v1020: R<2>;
	let mut v489: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v1034: u32;
	let mut v1035: bool;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: bool;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v573: R<2>;
	let mut v574: u64;
	let mut v577: R<2>;
	let mut v580: R<2>;
	let mut v902: u32;
	let mut v904: R<2>;
	let mut v907: R<2>;
	let mut v1038: bool;
	let mut v1040: R<2>;
	let mut v1043: R<2>;
	let mut v1058: u32;
	let mut v1059: u64;
	let mut v1060: u32;
	let mut v1061: u32;
	let mut v1065: R<4>;
	let mut v502: u32;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: bool;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1049: bool;
	let mut v1069: R<2>;
	let mut v1070: u32;
	let mut v1071: R<2>;
	let mut v1072: R<4>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v507: bool;
	let mut v563: u32;
	let mut v585: u64;
	let mut v586: bool;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: bool;
	let mut v927: R<2>;
	let mut v928: R<4>;
	let mut v1051: u32;
	let mut v1073: bool;
	let mut v1123: u32;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v590: R<2>;
	let mut v932: u32;
	let mut v934: R<2>;
	let mut v935: u32;
	let mut v938: R<4>;
	let mut v929: R<2>;
	let mut v930: bool;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: bool;
	let mut v560: u32;
	let mut v523: u32;
	let mut v524: u64;
	let mut v526: u32;
	let mut v593: u32;
	let mut v594: u64;
	let mut v597: R<2>;
	let mut v598: u32;
	let mut v941: u32;
	let mut v1081: u32;
	let mut v1082: bool;
	let mut v531: u32;
	let mut v534: u32;
	let mut v599: bool;
	let mut v1089: R<2>;
	let mut v1086: bool;
	let mut v1087: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v1094: bool;
	let mut v538: bool;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v625: R<2>;
	let mut v626: u32;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v1097: u32;
	let mut v1103: u64;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1110: R<2>;
	let mut v1112: R<4>;
	let mut v1115: R<2>;
	let mut v1116: R<4>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v622: u32;
	let mut v629: bool;
	let mut v1117: R<2>;
	let mut v1118: bool;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v546: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v1120: u32;
	let mut v639: u32;
	let mut v644: u32;
	let mut v646: u32;
	let mut v651: u32;
	let mut v655: u32;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v675: u32;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v680: bool;
	let mut v784: u32;
	let mut v687: R<2>;
	let mut v688: bool;
	let mut v781: u32;
	let mut v690: u32;
	let mut v691: u32;
	let mut v693: R<2>;
	let mut v698: u32;
	let mut v699: u64;
	let mut v701: u32;
	let mut v706: u32;
	let mut v709: u32;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v720: R<2>;
	let mut v722: R<4>;
	let mut v725: R<2>;
	let mut v729: R<2>;
	let mut v733: R<2>;
	let mut v735: R<4>;
	let mut v752: R<2>;
	let mut v753: u32;
	let mut v754: bool;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v769: u32;
	let mut v770: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v778: u32;
	v24 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v24, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v24, v131);
		v133 = bic_r(v24, v132);
		v134 = any(&v133);
		if v134 {
			v146 = cne_r(v114, splat(0u32 as u32));
			v147 = and_r(v133, v146);
			v148 = orr_r(v132, v147);
			v149 = bic_r(v133, v148);
			v150 = any(&v149);
			if v150 {
				v154 = (((v100.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v155 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v154);
				v157 = (((v100.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v158 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v157);
				v160 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v161 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v160);
				v163 = (((v100.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v164 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v163);
				v166 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v167 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v166);
				v169 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v170 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v169);
				v171 = (((v103 as u64)) as *const u32).read_unaligned();
				v173 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v176 = (cx.fp as u64).wrapping_add(22528);
				v177 = v100.wrapping_add(56u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v178);
				v180 = v100.wrapping_add(60u64);
				v181 = (((v180 as u64)) as *const u32).read_unaligned();
				v182 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v181);
				v183 = (cx.fp as u64).wrapping_add(24064);
				i2403111aea3db20f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v100, v179, v182, 5u32, v173, 2u32);
				v185 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v185 as u64) as *const u8, (v183 as u64) as *mut u8, 48);
				core::ptr::copy((v183 as u64) as *const u8, (v176 as u64) as *mut u8, 48);
				(v190, v191, v192) = (v149, 0u32, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v193 = any(&v190);
						if v193 {
							v206 = splat(if ((v191 < v175)) { u32::MAX } else { 0 });
							v207 = and_r(v190, v206);
							v208 = any(&v207);
							if v208 {
								'b23: {
									v211 = i759c6d8f90e77a44(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v207, v155, v164, v167, v191, v171, v173);
									v212 = (v211 != 4294967295u32);
									if v212 {
										v215 = i0384471d8f08616e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v207, v155, v164, v167, v191, v171);
										v216 = bsl_r(v207, splat(if v215 { u32::MAX } else { 0 }), splat(if v212 { u32::MAX } else { 0 }));
										v219 = v216;
										break 'b23;
									} else {
										v219 = splat(if v212 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v220 = v219;
								v221 = and_r(v207, v220);
								v223 = bsl_r(v221, add_r(v192, splat(1u32 as u32)), v192);
								v224 = bic_r(v207, v148);
								v225 = any(&v224);
								if v225 {
									v227 = v191.wrapping_add(1u32);
									(v190, v191, v192) = (v224, v227, v223);
									continue 'l13;
								} else {
									v195 = v223;
									break 'b18;
								}
							} else {
								v195 = v192;
								break 'b18;
							}
						} else {
							v195 = v192;
							break 'b18;
						}
					}
					'b24: {
						v196 = (((v177 as u64)) as *const u32).read_unaligned();
						v197 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v149, v86, v196);
						v199 = (((v197.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v200 = cgt_r(v195, splat(0u32 as u32));
						v201 = v200;
						v202 = and_r(v149, v201);
						v203 = any(&v202);
						if v203 {
							v234 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v199 as u32), v195))), R([vdupq_n_u32(0); 2])))[first(&v202) & 7] as u64);
							v235 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v202, v111, 14u32, v234);
							v237 = bsl_r(v202, splat(if ((!v235)) { u32::MAX } else { 0 }), v200);
							v240 = v237;
							break 'b24;
						} else {
							v240 = v200;
							break 'b24;
						}
					}
					v241 = v240;
					v242 = and_r(v149, v241);
					v243 = orr_r(v148, v242);
					v244 = bic_r(v149, v243);
					v245 = any(&v244);
					if v245 {
						'b31: {
							v247 = (((v177 as u64)) as *const u32).read_unaligned();
							v248 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v244, v86, v247);
							v250 = (((v248.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v251 = (v250 != 0u32);
							if v251 {
								v255 = (((v248.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v256 = (v255 == 0u32);
								v259 = v256;
								break 'b31;
							} else {
								v259 = v251;
								break 'b31;
							}
						}
						'b36: {
							v260 = splat(if v259 { u32::MAX } else { 0 });
							v261 = and_r(v244, v260);
							v262 = any(&v261);
							if v262 {
								'b38: {
									if v262 {
										(v270, v271, v272, v273) = (v261, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l37: loop {
											'b49: {
												v275 = v173.wrapping_mul(8u32).wrapping_add(v271);
												v277 = (((base_on(&v270, (v164.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v283 = (((base_on(&v270, (v164.wrapping_add(((v277.wrapping_add(128u32.wrapping_mul(v275)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v286 = splat(if ((!((v283 != 0u32)))) { u32::MAX } else { 0 });
												v287 = and_r(v270, v286);
												v288 = bic_r(v270, v287);
												v289 = bic_r(v288, v243);
												v290 = any(&v289);
												if v290 {
													v299 = bsl_r(v289, splat(if true { u32::MAX } else { 0 }), v272);
													v304 = (((v100.wrapping_add((((5u32.wrapping_add(v271) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v305 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v289, v86, v304);
													v307 = (((v305.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
													if ((v307 == 810440018u32)) {
														v317 = (((v305.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
														v319 = bsl_r(v289, add_r(v273, splat(v317 as u32)), v273);
														(v311, v312) = (v299, v319);
														break 'b49;
													} else {
														(v311, v312) = (v299, v273);
														break 'b49;
													}
												} else {
													(v311, v312) = (v272, v273);
													break 'b49;
												}
											}
											v313 = bic_r(v270, v243);
											v314 = any(&v313);
											if v314 {
												v322 = v271.wrapping_add(1u32);
												if v314 {
													if ((v322 < 8u32)) {
														(v270, v271, v272, v273) = (v313, v322, v311, v312);
														continue 'l37;
													} else {
														(v292, v293) = (v312, v311);
														break 'b38;
													}
												} else {
													(v292, v293) = (v312, v311);
													break 'b38;
												}
											} else {
												(v292, v293) = (v312, v311);
												break 'b38;
											}
										}
									} else {
										(v292, v293) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b38;
									}
								}
								v294 = bic_r(v261, v243);
								v295 = any(&v294);
								if v295 {
									(v332, v333, v334) = (v294, 0u32, v292);
									'l50: loop {
										'b64: {
											v335 = any(&v332);
											if v335 {
												v343 = (((v164.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v345 = splat(if ((v333 < v343)) { u32::MAX } else { 0 });
												v346 = and_r(v332, v345);
												v347 = any(&v346);
												if v347 {
													'b79: {
														v350 = 8u32.wrapping_mul(v333);
														v356 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v350.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v357 = (v356 != 4294967295u32);
														if v357 {
															v362 = bsl_r(v346, splat(if ((v356.checked_div(8u32).unwrap_or(0) == v173)) { u32::MAX } else { 0 }), splat(if v357 { u32::MAX } else { 0 }));
															v365 = v362;
															break 'b79;
														} else {
															v365 = splat(if v357 { u32::MAX } else { 0 });
															break 'b79;
														}
													}
													'b100: {
														v366 = v365;
														v367 = and_r(v346, v366);
														v368 = any(&v367);
														if v368 {
															v371 = (((v164.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v377 = (((v164.wrapping_add(((v371.wrapping_add(128u32.wrapping_mul(v356)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v379 = bsl_r(v367, splat(if ((v377 != 0u32)) { u32::MAX } else { 0 }), v365);
															v382 = v379;
															break 'b100;
														} else {
															v382 = v365;
															break 'b100;
														}
													}
													'b126: {
														v383 = v382;
														v384 = and_r(v346, v383);
														v385 = any(&v384);
														if v385 {
															'b139: {
																v392 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v350.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v393 = fla((cx.fp as u64).wrapping_add(31744), 176);
																cpy(at((cx.fp as u64).wrapping_add(31744), iota(0), 176), [(v86 as u64); 8], &v384, 176);
																v396 = splat(if ((v392 == 4294967295u32)) { u32::MAX } else { 0 });
																v397 = bic_r(v384, v396);
																v398 = any(&v397);
																if v398 {
																	v405 = fla((cx.fp as u64).wrapping_add(37632), 80);
																	v406 = (l64(v393)[first(&v397) & 7] as u64);
																	ifb27514bbc292a9c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v397, v406, v392);
																	v408 = (cx.fp as u64).wrapping_add(49664);
																	cpy(at((cx.fp as u64).wrapping_add(37632), iota(0), 80), [(v408 as u64); 8], &v397, 80);
																	v411 = ld_u32(((cx.fp as u64).wrapping_add(37632).wrapping_add(48u64)) as *const u8, iota(0), 80);
																	v412 = (((cx.fp as u64).wrapping_add(37632).wrapping_add(48u64).wrapping_add(first(&v397) as u64 * 80)) as *const u32).read_unaligned();
																	v413 = bsl_r(v397, splat(v412 as u32), splat(0u32 as u32));
																	v416 = v413;
																	break 'b139;
																} else {
																	v416 = splat(0u32 as u32);
																	break 'b139;
																}
															}
															v418 = bsl_r(v384, add_r(v334, v416), v334);
															v401 = v418;
															break 'b126;
														} else {
															v401 = v334;
															break 'b126;
														}
													}
													v402 = bic_r(v346, v243);
													v403 = any(&v402);
													if v403 {
														v420 = v333.wrapping_add(1u32);
														(v332, v333, v334) = (v402, v420, v401);
														continue 'l50;
													} else {
														v337 = v401;
														break 'b64;
													}
												} else {
													v337 = v334;
													break 'b64;
												}
											} else {
												v337 = v334;
												break 'b64;
											}
										}
										v338 = v293;
										v339 = and_r(v294, v338);
										v340 = any(&v339);
										if v340 {
											(v425, v426) = (v339, splat(16u32 as u32));
											'l80: loop {
												'b103: {
													v427 = any(&v425);
													if v427 {
														v439 = clt_r(v426, mul_r(splat(2u32 as u32), v337));
														v440 = and_r(v425, v439);
														v441 = any(&v440);
														if v441 {
															v445 = bsl_r(v440, mul_r(v426, splat(2u32 as u32)), v426);
															v446 = bic_r(v440, v243);
															(v425, v426) = (v446, v445);
															continue 'l80;
														} else {
															break 'b103;
														}
													} else {
														break 'b103;
													}
												}
												v429 = bic_r(v339, v243);
												v431 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v426));
												v432 = add_r(v431, splat(4u32 as u32));
												v433 = add_r(v432, splat(160u32 as u32));
												v435 = (((base_on(&v429, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												(v449, v450, v451, v452) = (v429, 0u32, splat(0u32 as u32), v433);
												'l114: loop {
													'b144: {
														v453 = any(&v449);
														if v453 {
															v460 = splat(if ((v450 < v435)) { u32::MAX } else { 0 });
															v461 = and_r(v449, v460);
															v462 = any(&v461);
															if v462 {
																v466 = (((v155.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																v471 = (((v155.wrapping_add(((v466.wrapping_add(4u32.wrapping_mul(v450)) as u64))) as u64)) as *const u32).read_unaligned();
																v473 = (((v155.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v478 = (((v155.wrapping_add(((v473.wrapping_add(4u32.wrapping_mul(v471)) as u64))) as u64)) as *const u32).read_unaligned();
																v482 = (((v155.wrapping_add(((v478.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v485, v486, v487, v488) = (v461, 1u32, v451, v452);
																'l151: loop {
																	'b170: {
																		v489 = any(&v485);
																		if v489 {
																			v497 = splat(if ((v486 < v482)) { u32::MAX } else { 0 });
																			v498 = and_r(v485, v497);
																			v499 = any(&v498);
																			if v499 {
																				'b190: {
																					v502 = ib4530055bc7ac133(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v498, v155, v164, v173, v450, v486);
																					if ((v502 == 0u32)) {
																						(v512, v513) = (v487, v488);
																						break 'b190;
																					} else {
																						v507 = i0f2e1fc57a6a0cda(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v498, v155, v164, v173, v450, v486, v502);
																						if ((!v507)) {
																							(v512, v513) = (v487, v488);
																							break 'b190;
																						} else {
																							if v499 {
																								'b219: {
																									v523 = (((v100.wrapping_add((((5u32.wrapping_add(((v502.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v524 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v498, v86, v523);
																									v526 = (((v524.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									if ((v526 == 810440018u32)) {
																										v531 = (((v524.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v534 = v531;
																										break 'b219;
																									} else {
																										v534 = 0u32;
																										break 'b219;
																									}
																								}
																								(v536, v537) = (v498, splat(16u32 as u32));
																								'l223: loop {
																									'b237: {
																										v538 = any(&v536);
																										if v538 {
																											v550 = clt_r(v537, splat(2u32.wrapping_mul(v534) as u32));
																											v551 = and_r(v536, v550);
																											v552 = any(&v551);
																											if v552 {
																												v556 = bsl_r(v551, mul_r(v537, splat(2u32 as u32)), v537);
																												v557 = bic_r(v551, v243);
																												(v536, v537) = (v557, v556);
																												continue 'l223;
																											} else {
																												break 'b237;
																											}
																										} else {
																											break 'b237;
																										}
																									}
																									v540 = bic_r(v498, v243);
																									v542 = bsl_r(v540, add_r(v487, splat(1u32 as u32)), v487);
																									v546 = bsl_r(v540, add_r(v488, mul_r(splat(4u32 as u32), add_r(v537, splat(v534 as u32)))), v488);
																									(v512, v513) = (v542, v546);
																									break 'b190;
																								}
																							} else {
																								(v512, v513) = (v487, v488);
																								break 'b190;
																							}
																						}
																					}
																				}
																				v514 = bic_r(v498, v243);
																				v515 = any(&v514);
																				if v515 {
																					v560 = v486.wrapping_add(1u32);
																					(v485, v486, v487, v488) = (v514, v560, v512, v513);
																					continue 'l151;
																				} else {
																					(v491, v492) = (v512, v513);
																					break 'b170;
																				}
																			} else {
																				(v491, v492) = (v487, v488);
																				break 'b170;
																			}
																		} else {
																			(v491, v492) = (v487, v488);
																			break 'b170;
																		}
																	}
																	v493 = bic_r(v461, v243);
																	v494 = any(&v493);
																	if v494 {
																		v563 = v450.wrapping_add(1u32);
																		(v449, v450, v451, v452) = (v493, v563, v491, v492);
																		continue 'l114;
																	} else {
																		(v455, v456) = (v491, v492);
																		break 'b144;
																	}
																}
															} else {
																(v455, v456) = (v451, v452);
																break 'b144;
															}
														} else {
															(v455, v456) = (v451, v452);
															break 'b144;
														}
													}
													v457 = any(&v429);
													if v457 {
														'b171: {
															v567 = cgt_r(v455, splat(8u32 as u32));
															v568 = and_r(v429, v567);
															v569 = any(&v568);
															if v569 {
																{ let a = [(v248.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v568); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																v574 = v111.wrapping_add(360u64);
																(((v574 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v577 = orr_r(v243, v568);
																v580 = v577;
																break 'b171;
															} else {
																v580 = v243;
																break 'b171;
															}
														}
														v581 = bic_r(v429, v580);
														v582 = any(&v581);
														if v582 {
															v585 = (l64(cat_w(v456, R([vdupq_n_u32(0); 2])))[first(&v581) & 7] as u64);
															v586 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v581, v111, 15u32, v585);
															if ((!v586)) {
																v590 = orr_r(v580, v581);
																v266 = v590;
																break 'b36;
															} else {
																if v582 {
																	v593 = (((v180 as u64)) as *const u32).read_unaligned();
																	v594 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v581, v86, v593);
																	(v597, v598) = (v581, 0u32);
																	'l216: loop {
																		'b226: {
																			v599 = any(&v597);
																			if v599 {
																				v608 = clt_r(splat(v598 as u32), v426);
																				v609 = and_r(v597, v608);
																				v610 = any(&v609);
																				if v610 {
																					(((v594.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v598)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v618 = bic_r(v609, v580);
																					v619 = any(&v618);
																					if v619 {
																						v622 = v598.wrapping_add(1u32);
																						(v597, v598) = (v618, v622);
																						continue 'l216;
																					} else {
																						break 'b226;
																					}
																				} else {
																					break 'b226;
																				}
																			} else {
																				break 'b226;
																			}
																		}
																		(((v594.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v426)[last(&v581)] as u32));
																		{ let i = words2(v431); stj_u32(v581, v455, |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v625, v626, v627, v628) = (v581, 0u32, splat(0u32 as u32), v433);
																		'l233: loop {
																			'b244: {
																				v629 = any(&v625);
																				if v629 {
																					v633 = splat(if ((v626 < v435)) { u32::MAX } else { 0 });
																					v634 = and_r(v625, v633);
																					v635 = any(&v634);
																					if v635 {
																						v639 = (((v155.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v644 = (((v155.wrapping_add(((v639.wrapping_add(4u32.wrapping_mul(v626)) as u64))) as u64)) as *const u32).read_unaligned();
																						v646 = (((v155.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v651 = (((v155.wrapping_add(((v646.wrapping_add(4u32.wrapping_mul(v644)) as u64))) as u64)) as *const u32).read_unaligned();
																						v655 = (((v155.wrapping_add(((v651.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						(v658, v659, v660, v661) = (v634, 1u32, v627, v628);
																						'l245: loop {
																							'b252: {
																								v662 = any(&v658);
																								if v662 {
																									v670 = splat(if ((v659 < v655)) { u32::MAX } else { 0 });
																									v671 = and_r(v658, v670);
																									v672 = any(&v671);
																									if v672 {
																										'b257: {
																											v675 = ib4530055bc7ac133(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v671, v155, v164, v173, v626, v659);
																											if ((v675 == 0u32)) {
																												(v685, v686) = (v660, v661);
																												break 'b257;
																											} else {
																												v680 = i0f2e1fc57a6a0cda(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v671, v155, v164, v173, v626, v659, v675);
																												if ((!v680)) {
																													(v685, v686) = (v660, v661);
																													break 'b257;
																												} else {
																													if v672 {
																														'b266: {
																															v690 = v675.wrapping_sub(1u32);
																															v691 = (v690 & 255u32);
																															v693 = add_r(v432, mul_r(splat(20u32 as u32), v660));
																															v698 = (((v100.wrapping_add((((5u32.wrapping_add(v691) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v699 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v671, v86, v698);
																															v701 = (((v699.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															if ((v701 == 810440018u32)) {
																																v706 = (((v699.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v709 = v706;
																																break 'b266;
																															} else {
																																v709 = 0u32;
																																break 'b266;
																															}
																														}
																														(v711, v712) = (v671, splat(16u32 as u32));
																														'l267: loop {
																															'b272: {
																																v713 = any(&v711);
																																if v713 {
																																	v742 = clt_r(v712, splat(2u32.wrapping_mul(v709) as u32));
																																	v743 = and_r(v711, v742);
																																	v744 = any(&v743);
																																	if v744 {
																																		v748 = bsl_r(v743, mul_r(v712, splat(2u32 as u32)), v712);
																																		v749 = bic_r(v743, v580);
																																		(v711, v712) = (v749, v748);
																																		continue 'l267;
																																	} else {
																																		break 'b272;
																																	}
																																} else {
																																	break 'b272;
																																}
																															}
																															v715 = bic_r(v671, v580);
																															v716 = add_r(v693, splat(0u32 as u32));
																															{ let i = words2(v716); stj_u32(v715, splat(v691 as u32), |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v720 = add_r(v693, splat(4u32 as u32));
																															v722 = add64(splat64(v594 as u64), cat_w(v720, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v720); stj_u32(v715, splat(v690.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v725 = add_r(v693, splat(8u32 as u32));
																															{ let i = words2(v725); stj_u32(v715, v712, |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v729 = add_r(v693, splat(12u32 as u32));
																															{ let i = words2(v729); stj_u32(v715, v661, |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v733 = add_r(v693, splat(16u32 as u32));
																															v735 = add64(splat64(v594 as u64), cat_w(v733, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v733); stj_u32(v715, add_r(v661, mul_r(splat(4u32 as u32), v712)), |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v752, v753) = (v715, 0u32);
																															'l273: loop {
																																'b278: {
																																	v754 = any(&v752);
																																	if v754 {
																																		v764 = clt_r(splat(v753 as u32), v712);
																																		v765 = and_r(v752, v764);
																																		v766 = any(&v765);
																																		if v766 {
																																			v769 = 4u32.wrapping_mul(v753);
																																			v770 = add_r(v661, splat(v769 as u32));
																																			{ let i = words2(v770); stj_u32(v765, splat(0u32 as u32), |j| ((0u64.wrapping_add((v594 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v774 = bic_r(v765, v580);
																																			v775 = any(&v774);
																																			if v775 {
																																				v778 = v753.wrapping_add(1u32);
																																				(v752, v753) = (v774, v778);
																																				continue 'l273;
																																			} else {
																																				break 'b278;
																																			}
																																		} else {
																																			break 'b278;
																																		}
																																	} else {
																																		break 'b278;
																																	}
																																}
																																v759 = bsl_r(v715, add_r(v661, mul_r(splat(4u32 as u32), add_r(v712, splat(v709 as u32)))), v661);
																																v761 = bsl_r(v715, add_r(v660, splat(1u32 as u32)), v660);
																																(v685, v686) = (v761, v759);
																																break 'b257;
																															}
																														}
																													} else {
																														(v685, v686) = (v660, v661);
																														break 'b257;
																													}
																												}
																											}
																										}
																										v687 = bic_r(v671, v580);
																										v688 = any(&v687);
																										if v688 {
																											v781 = v659.wrapping_add(1u32);
																											(v658, v659, v660, v661) = (v687, v781, v685, v686);
																											continue 'l245;
																										} else {
																											(v664, v665) = (v685, v686);
																											break 'b252;
																										}
																									} else {
																										(v664, v665) = (v660, v661);
																										break 'b252;
																									}
																								} else {
																									(v664, v665) = (v660, v661);
																									break 'b252;
																								}
																							}
																							v666 = bic_r(v634, v580);
																							v667 = any(&v666);
																							if v667 {
																								v784 = v626.wrapping_add(1u32);
																								(v625, v626, v627, v628) = (v666, v784, v664, v665);
																								continue 'l233;
																							} else {
																								break 'b244;
																							}
																						}
																					} else {
																						break 'b244;
																					}
																				} else {
																					break 'b244;
																				}
																			}
																			if v582 {
																				(((v248.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v426)[last(&v581)] as u32));
																				v266 = v580;
																				break 'b36;
																			} else {
																				v266 = v580;
																				break 'b36;
																			}
																		}
																	}
																} else {
																	v266 = v580;
																	break 'b36;
																}
															}
														} else {
															v266 = v580;
															break 'b36;
														}
													} else {
														v266 = v243;
														break 'b36;
													}
												}
											}
										} else {
											v266 = v243;
											break 'b36;
										}
									}
								} else {
									v266 = v243;
									break 'b36;
								}
							} else {
								v266 = v243;
								break 'b36;
							}
						}
						v267 = bic_r(v244, v266);
						v268 = any(&v267);
						if v268 {
							'b52: {
								if v268 {
									(v793, v794) = (0u32, splat64(0u64 as u64));
									'l51: loop {
										(v800, v801, v802) = (v267, 0u32, splat(0u32 as u32));
										'l57: loop {
											'b76: {
												v803 = any(&v800);
												if v803 {
													v814 = splat(if ((v801 < v175)) { u32::MAX } else { 0 });
													v815 = and_r(v800, v814);
													v816 = any(&v815);
													if v816 {
														'b92: {
															v819 = i6b5c3aca3108c2c1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v815, v86, v155, v158, v161, v164, v176, v167, v170, v801, v171, v173);
															v820 = (v819 != 4294967295u32);
															if v820 {
																v823 = i8a0523236757e367(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v815, v155, v164, v167, v801, v171);
																v830 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v823).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v833 = bsl_r(v815, splat(if ((v830.checked_rem(8u32).unwrap_or(0) == v793)) { u32::MAX } else { 0 }), splat(if v820 { u32::MAX } else { 0 }));
																v836 = v833;
																break 'b92;
															} else {
																v836 = splat(if v820 { u32::MAX } else { 0 });
																break 'b92;
															}
														}
														'b115: {
															v837 = v836;
															v838 = and_r(v815, v837);
															v839 = any(&v838);
															if v839 {
																v841 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v838, v170, v819);
																v843 = bsl_r(v838, add_r(v802, splat(v841 as u32)), v802);
																v846 = v843;
																break 'b115;
															} else {
																v846 = v802;
																break 'b115;
															}
														}
														v847 = bic_r(v815, v266);
														v848 = any(&v847);
														if v848 {
															v850 = v801.wrapping_add(1u32);
															(v800, v801, v802) = (v847, v850, v846);
															continue 'l57;
														} else {
															v805 = v846;
															break 'b76;
														}
													} else {
														v805 = v802;
														break 'b76;
													}
												} else {
													v805 = v802;
													break 'b76;
												}
											}
											'b95: {
												v807 = ceq_r(v805, splat(0u32 as u32));
												v808 = and_r(v267, v807);
												v809 = bic_r(v267, v808);
												v810 = bic_r(v809, v266);
												v811 = any(&v810);
												if v811 {
													'b106: {
														v857 = (((v100.wrapping_add((((5u32.wrapping_add(v793) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v858 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v810, v86, v857);
														v859 = (words2(v805)[first(&v810) & 7] as u32);
														v860 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v810, v858, v859);
														if ((v860 == 4294967295u32)) {
															(v868, v869, v870, v871) = (v810, 0u32, splat(268435455u32 as u32), v794);
															break 'b106;
														} else {
															(v868, v869, v870, v871) = (v810, 0u32, splat(v860 as u32), v794);
															break 'b106;
														}
													}
													'l106: loop {
														v872 = any(&v868);
														if v872 {
															v875 = splat(if ((v869 < v175)) { u32::MAX } else { 0 });
															v876 = and_r(v868, v875);
															v877 = any(&v876);
															if v877 {
																'b154: {
																	v880 = i6b5c3aca3108c2c1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v876, v86, v155, v158, v161, v164, v176, v167, v170, v869, v171, v173);
																	v881 = (v880 == 4294967295u32);
																	if v881 {
																		v897 = splat(if v881 { u32::MAX } else { 0 });
																		break 'b154;
																	} else {
																		v885 = i8a0523236757e367(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v876, v155, v164, v167, v869, v171);
																		v892 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v885).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		v895 = bsl_r(v876, splat(if ((v892.checked_rem(8u32).unwrap_or(0) != v793)) { u32::MAX } else { 0 }), splat(if v881 { u32::MAX } else { 0 }));
																		v897 = v895;
																		break 'b154;
																	}
																}
																'b172: {
																	v898 = v897;
																	v899 = bic_r(v876, v898);
																	v900 = any(&v899);
																	if v900 {
																		v902 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v899, v170, v880);
																		v904 = bsl_r(v899, splat(if ((v902 == 0u32)) { u32::MAX } else { 0 }), v897);
																		v907 = v904;
																		break 'b172;
																	} else {
																		v907 = v897;
																		break 'b172;
																	}
																}
																'b197: {
																	v908 = v907;
																	v909 = and_r(v876, v908);
																	v910 = bic_r(v876, v909);
																	v911 = bic_r(v910, v266);
																	v912 = any(&v911);
																	if v912 {
																		(((v170.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v880).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v870)[last(&v911)] as u32));
																		v922 = cne_r(v870, splat(268435455u32 as u32));
																		v923 = and_r(v911, v922);
																		v924 = any(&v923);
																		if v924 {
																			v932 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v923, v170, v880);
																			v934 = bsl_r(v923, add_r(v870, splat(v932 as u32)), v870);
																			v935 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v923, v170, v880);
																			v938 = bsl_w(v923, add64(v871, splat64(((v935 as u64)) as u64)), v871);
																			(v927, v928) = (v934, v938);
																			break 'b197;
																		} else {
																			(v927, v928) = (v870, v871);
																			break 'b197;
																		}
																	} else {
																		(v927, v928) = (v870, v871);
																		break 'b197;
																	}
																}
																v929 = bic_r(v876, v266);
																v930 = any(&v929);
																if v930 {
																	v941 = v869.wrapping_add(1u32);
																	(v868, v869, v870, v871) = (v929, v941, v927, v928);
																	continue 'l106;
																} else {
																	v864 = v928;
																	break 'b95;
																}
															} else {
																v864 = v871;
																break 'b95;
															}
														} else {
															v864 = v871;
															break 'b95;
														}
													}
												} else {
													v864 = v794;
													break 'b95;
												}
											}
											if v268 {
												v944 = v793.wrapping_add(1u32);
												if v268 {
													if ((v944 < 8u32)) {
														(v793, v794) = (v944, v864);
														continue 'l51;
													} else {
														v796 = v864;
														break 'b52;
													}
												} else {
													v796 = v864;
													break 'b52;
												}
											} else {
												v796 = v864;
												break 'b52;
											}
										}
									}
								} else {
									v796 = splat64(0u64 as u64);
									break 'b52;
								}
							}
							if v268 {
								(v954, v955, v956) = (v267, 0u32, splat(v199 as u32));
								'l67: loop {
									'b87: {
										v957 = any(&v954);
										if v957 {
											v962 = splat(if ((v955 < v175)) { u32::MAX } else { 0 });
											v963 = and_r(v954, v962);
											v964 = any(&v963);
											if v964 {
												'b109: {
													v967 = i759c6d8f90e77a44(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v963, v155, v164, v167, v955, v171, v173);
													v968 = (v967 == 4294967295u32);
													if v968 {
														v976 = splat(if v968 { u32::MAX } else { 0 });
														break 'b109;
													} else {
														v972 = i0384471d8f08616e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v963, v155, v164, v167, v955, v171);
														v974 = bsl_r(v963, splat(if ((!v972)) { u32::MAX } else { 0 }), splat(if v968 { u32::MAX } else { 0 }));
														v976 = v974;
														break 'b109;
													}
												}
												'b135: {
													v977 = v976;
													v978 = and_r(v963, v977);
													v979 = bic_r(v963, v978);
													v980 = bic_r(v979, v266);
													v981 = any(&v980);
													if v981 {
														v984 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v990 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v984.wrapping_mul(v955).wrapping_add(3u32))) as u64)));
														(((v990 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v956))[last(&v980)] as u32));
														v994 = bsl_r(v980, add_r(v956, splat(1u32 as u32)), v956);
														v997 = v994;
														break 'b135;
													} else {
														v997 = v956;
														break 'b135;
													}
												}
												v998 = bic_r(v963, v266);
												v999 = any(&v998);
												if v999 {
													v1001 = v955.wrapping_add(1u32);
													(v954, v955, v956) = (v998, v1001, v997);
													continue 'l67;
												} else {
													v959 = v997;
													break 'b87;
												}
											} else {
												v959 = v956;
												break 'b87;
											}
										} else {
											v959 = v956;
											break 'b87;
										}
									}
									if v268 {
										'b123: {
											(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v959)[last(&v267)] as u32));
											if v268 {
												(v1008, v1009) = (0u32, v796);
												'l122: loop {
													(v1015, v1016, v1017) = (v267, 0u32, splat(0u32 as u32));
													'l136: loop {
														'b157: {
															v1018 = any(&v1015);
															if v1018 {
																v1029 = splat(if ((v1016 < v175)) { u32::MAX } else { 0 });
																v1030 = and_r(v1015, v1029);
																v1031 = any(&v1030);
																if v1031 {
																	'b173: {
																		v1034 = i759c6d8f90e77a44(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1030, v155, v164, v167, v1016, v171, v173);
																		v1035 = (v1034 == v1008);
																		if v1035 {
																			v1038 = i0384471d8f08616e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1030, v155, v164, v167, v1016, v171);
																			v1040 = bsl_r(v1030, splat(if ((!v1038)) { u32::MAX } else { 0 }), splat(if v1035 { u32::MAX } else { 0 }));
																			v1043 = v1040;
																			break 'b173;
																		} else {
																			v1043 = splat(if v1035 { u32::MAX } else { 0 });
																			break 'b173;
																		}
																	}
																	v1044 = v1043;
																	v1045 = and_r(v1030, v1044);
																	v1047 = bsl_r(v1045, add_r(v1017, splat(1u32 as u32)), v1017);
																	v1048 = bic_r(v1030, v266);
																	v1049 = any(&v1048);
																	if v1049 {
																		v1051 = v1016.wrapping_add(1u32);
																		(v1015, v1016, v1017) = (v1048, v1051, v1047);
																		continue 'l136;
																	} else {
																		v1020 = v1047;
																		break 'b157;
																	}
																} else {
																	v1020 = v1017;
																	break 'b157;
																}
															} else {
																v1020 = v1017;
																break 'b157;
															}
														}
														'b176: {
															v1022 = ceq_r(v1020, splat(0u32 as u32));
															v1023 = and_r(v267, v1022);
															v1024 = bic_r(v267, v1023);
															v1025 = bic_r(v1024, v266);
															v1026 = any(&v1025);
															if v1026 {
																'b187: {
																	v1058 = (((v100.wrapping_add((((5u32.wrapping_add(v1008) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	v1059 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v86, v1058);
																	v1060 = (words2(v1020)[first(&v1025) & 7] as u32);
																	v1061 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v1059, v1060);
																	if ((v1061 == 4294967295u32)) {
																		(v1069, v1070, v1071, v1072) = (v1025, 0u32, splat(268435455u32 as u32), v1009);
																		break 'b187;
																	} else {
																		(v1069, v1070, v1071, v1072) = (v1025, 0u32, splat(v1061 as u32), v1009);
																		break 'b187;
																	}
																}
																'l187: loop {
																	v1073 = any(&v1069);
																	if v1073 {
																		v1076 = splat(if ((v1070 < v175)) { u32::MAX } else { 0 });
																		v1077 = and_r(v1069, v1076);
																		v1078 = any(&v1077);
																		if v1078 {
																			'b222: {
																				v1081 = i759c6d8f90e77a44(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1077, v155, v164, v167, v1070, v171, v173);
																				v1082 = (v1081 != v1008);
																				if v1082 {
																					v1089 = splat(if v1082 { u32::MAX } else { 0 });
																					break 'b222;
																				} else {
																					v1086 = i0384471d8f08616e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1077, v155, v164, v167, v1070, v171);
																					v1087 = bsl_r(v1077, splat(if v1086 { u32::MAX } else { 0 }), splat(if v1082 { u32::MAX } else { 0 }));
																					v1089 = v1087;
																					break 'b222;
																				}
																			}
																			'b234: {
																				v1090 = v1089;
																				v1091 = and_r(v1077, v1090);
																				v1092 = bic_r(v1077, v1091);
																				v1093 = bic_r(v1092, v266);
																				v1094 = any(&v1093);
																				if v1094 {
																					v1097 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1103 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1097.wrapping_mul(v1070).wrapping_add(3u32))) as u64)));
																					(((v1103 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1071))[last(&v1093)] as u32));
																					v1107 = cne_r(v1071, splat(268435455u32 as u32));
																					v1108 = and_r(v1093, v1107);
																					v1110 = bsl_r(v1108, add_r(v1071, splat(1u32 as u32)), v1071);
																					v1112 = bsl_w(v1108, add64(v1072, splat64(1u64 as u64)), v1072);
																					(v1115, v1116) = (v1110, v1112);
																					break 'b234;
																				} else {
																					(v1115, v1116) = (v1071, v1072);
																					break 'b234;
																				}
																			}
																			v1117 = bic_r(v1077, v266);
																			v1118 = any(&v1117);
																			if v1118 {
																				v1120 = v1070.wrapping_add(1u32);
																				(v1069, v1070, v1071, v1072) = (v1117, v1120, v1115, v1116);
																				continue 'l187;
																			} else {
																				v1065 = v1116;
																				break 'b176;
																			}
																		} else {
																			v1065 = v1072;
																			break 'b176;
																		}
																	} else {
																		v1065 = v1072;
																		break 'b176;
																	}
																}
															} else {
																v1065 = v1009;
																break 'b176;
															}
														}
														if v268 {
															v1123 = v1008.wrapping_add(1u32);
															if v268 {
																if ((v1123 < 8u32)) {
																	(v1008, v1009) = (v1123, v1065);
																	continue 'l122;
																} else {
																	v1011 = v1065;
																	break 'b123;
																}
															} else {
																v1011 = v1065;
																break 'b123;
															}
														} else {
															v1011 = v1065;
															break 'b123;
														}
													}
												}
											} else {
												v1011 = v796;
												break 'b123;
											}
										}
										if v268 {
											v1131 = v248.wrapping_add(344u64);
											v1132 = (((v1131 as u64)) as *const u64).read_unaligned();
											(((v1131 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1132 as u64), v1011))[last(&v267)] as u64));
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

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8c6e71d8cb09f83e(cx: Cx) {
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
	i469ec5d872f075ae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8c7aa2112603e7f6(cx: Cx) {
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
	i5af0f9b59f8b7e8e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `member_kill`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8c95c6985242c848(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v84: bool;
	let mut v95: bool;
	let mut v86: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u32;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = i397b1db4d8437467(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<2, 4>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = iaf13de9f0e1074d4(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 2]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i84d4cbb8a2eff899(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla((cx.fp as u64).wrapping_add(8448), 352);
				v54 = fla((cx.fp as u64).wrapping_add(19712), 352);
				i3b5c4faed2f7b590(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a0, splat(v22 as u32), v20, a2, v24);
				v56 = fla((cx.fp as u64).wrapping_add(50688), 352);
				cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v50, 352);
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(19712), &v50, 352);
				v59 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, 0u32, splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											'b21: {
												v95 = (v82 < v24);
												if v95 {
													v98 = bsl_r(v81, v83, splat(if v95 { u32::MAX } else { 0 }));
													v101 = v98;
													break 'b21;
												} else {
													v101 = splat(if v95 { u32::MAX } else { 0 });
													break 'b21;
												}
											}
											v102 = v101;
											v103 = and_r(v81, v102);
											v104 = any(&v103);
											if v104 {
												v107 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v103, add64(v53, splat64(184u64 as u64)), v63, splat(v82 as u32));
												v108 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v103, v20, a2, v82);
												v110 = bsl_r(v103, eq64(v107, v108), v83);
												v111 = bic_r(v103, v64);
												v112 = any(&v111);
												if v112 {
													v115 = v82.wrapping_add(1u32);
													(v81, v82, v83) = (v111, v115, v110);
													continue 'l15;
												} else {
													v86 = v110;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v118 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v92, v53);
										(v62, v63, v64, v65) = (v92, v118, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `ch_first2`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8ca19d66f3843aa9(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla((cx.fp as u64).wrapping_add(6400), 352);
					v22 = fla((cx.fp as u64).wrapping_add(36608), 352);
					v23 = fla((cx.fp as u64).wrapping_add(47872), 352);
					if v12 {
						i85f02a83d0049fbc(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v1, a0, splat(a1 as u32));
						v26 = fla((cx.fp as u64).wrapping_add(88064), 352);
						cpyb((cx.fp as u64).wrapping_add(47872), (cx.fp as u64).wrapping_add(88064), &v1, 352);
						break 'b8;
					} else {
						i86837df4309fd14b(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v1, v8, splat(a1 as u32));
						v30 = fla((cx.fp as u64).wrapping_add(88064), 352);
						cpyb((cx.fp as u64).wrapping_add(47872), (cx.fp as u64).wrapping_add(88064), &v1, 352);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(47872), &v1, 352);
				v34 = fla((cx.fp as u64).wrapping_add(36908), 352);
				{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(36908)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v36 = fla((cx.fp as u64).wrapping_add(36888), 352);
				{ let i = words2(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(36888)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v38 = fla((cx.fp as u64).wrapping_add(36872), 352);
				{ let i = words2(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(36872)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v40 = fla((cx.fp as u64).wrapping_add(36880), 352);
				{ let i = words2(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(36880)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(59392), (cx.fp as u64).wrapping_add(36608), &v1, 352);
				v44 = fla((cx.fp as u64).wrapping_add(17664), 352);
				cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v1, 352);
				v47 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, v21);
				v18 = v47;
				break 'b5;
			}
		} else {
			v16 = i8d6a4157958b061a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `pcol_whole`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8cde38733617405d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i89042175408ea925(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i89042175408ea925(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8ce294c2d4db2b58(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

