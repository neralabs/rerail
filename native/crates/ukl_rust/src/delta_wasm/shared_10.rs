//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1f728f1816ddfab8(cx: Cx) {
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
	i87b2e2a132728595(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1f88def4026eed25(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i0d1d4701ba34b21f(cx, fp.wrapping_add(9728), v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v19 = id1861424527b59fe(cx, fp.wrapping_add(8192), v1, a1, splat(a2 as u32), (lo::<2, 4>(v16)), splat(a5 as u32));
			i3e3d9f18c496e0de(cx, fp.wrapping_add(8192), v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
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

/// `chains_place_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1f9ef1080d2964ac(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: u64;
	let mut v64: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v118: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v129: R<2>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v144: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v50 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
				v64 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v56, v62);
				if ((v64 != 0u64)) {
					(((v64.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v57 {
				if ((0u32 < v44)) {
					v77 = 0u32;
					'l13: loop {
						'b18: {
							v83 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v116 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v56, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v118 = bsl_r(v56, ceq_r(v116, R([vdupq_n_u32(0); 2])), splat(if v91 { u32::MAX } else { 0 }));
								v105 = v118;
								break 'b18;
							} else {
								v105 = splat(if v91 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v106 = v105;
							v107 = and_r(v56, v106);
							v108 = any(&v107);
							if v108 {
								v123 = v84.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v124 = (((v123 as u64)) as *const u32).read_unaligned();
								(((v123 as u64)) as *mut u32).write_unaligned(v124.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v129 = bic_r(v56, v106);
							if v108 {
								v133 = a2.wrapping_add(((v77.wrapping_mul(v46) as u64)));
								v134 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
								v136 = i8e64a13af911ed19(cx, fp.wrapping_add(28672), v107, v134, v133);
								v139 = v136;
								break 'b25;
							} else {
								v139 = v41;
								break 'b25;
							}
						}
						v141 = (words2(bsl_r(v129, splat(0u32 as u32), splat(v139 as u32)))[first(&v56) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v56, v84, v141);
						if v57 {
							v144 = v77.wrapping_add(1u32);
							if v57 {
								if ((v144 < v44)) {
									v77 = v144;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v56);
		return ;
	} else {
		return ;
	}
}

/// `wv_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1fd808838163f9fc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i156281d401d56dae(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = iabef4738dedcf722(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `wv_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2001c300b1da97c3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(40u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = ie1e0575341a8d21c(cx, fp.wrapping_add(2560), v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `wv_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i206bc3399483a368(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v20: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v50: u32;
	let mut v47: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v87: bool;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v119: u32;
	let mut v130: u32;
	let mut v144: u32;
	let mut v142: u32;
	let mut v156: u32;
	let mut v147: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v26 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = i708fbc1572d69e1f(cx, fp.wrapping_add(3584), v2, a0, v33, a4);
		v36 = a0.wrapping_add(((v34 as u64)));
		v37 = (((v36 as u64)) as *const u32).read_unaligned();
		v38 = (v37 == 6u32);
		if v38 {
			v43 = v38;
			break 'b3;
		} else {
			v41 = (v37 == 8u32);
			v43 = v41;
			break 'b3;
		}
	}
	'b6: {
		if ((!v43)) {
			v50 = 4294967295u32;
			break 'b6;
		} else {
			v47 = (((v36 as u64)) as *const u32).read_unaligned();
			if ((v47 == 8u32)) {
				v50 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v53 = a0.wrapping_add(520u64);
					v54 = (((v53 as u64)) as *const u32).read_unaligned();
					v55 = 4u32.wrapping_mul(v33);
					v59 = (((a0.wrapping_add(((v54.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
					v63 = (((a0.wrapping_add(((v59.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v63 == 0u32)) {
						v66 = (((v53 as u64)) as *const u32).read_unaligned();
						v70 = (((a0.wrapping_add(((v66.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
						v74 = (((a0.wrapping_add(((v70.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v83, v84, v85, v86) = (v2, v74, v20, 4294967295u32);
						break 'b11;
					} else {
						v79 = (((a0.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v80 = ifa6571dbf67a89d4(cx, fp.wrapping_add(3584), v2, a1, v79);
						if ((v80 == 4294967295u32)) {
							(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
							break 'b11;
						} else {
							v95 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(4u32))) as u64)));
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							if ((v96 == 4294967295u32)) {
								(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
								break 'b11;
							} else {
								v100 = (((v95 as u64)) as *const u32).read_unaligned();
								(v83, v84, v85, v86) = (v2, v100, v20, v80);
								break 'b11;
							}
						}
					}
				}
				v87 = any(&v83);
				if v87 {
					'b20: {
						if ((v84 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v84.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v87 {
									'b29: {
										if ((v86 != 4294967295u32)) {
											v119 = (((a0.wrapping_add(((v34.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v119 & 16777216u32)) != 0u32)) {
												'b34: {
													v130 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 == 4294967295u32)) {
														v144 = 4294967295u32;
														break 'b34;
													} else {
														v142 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v130).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v144 = v142;
														break 'b34;
													}
												}
												'b37: {
													if ((v144 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v144.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v147 = if any(&v83) { 4294967292u32 } else { v85 };
												v50 = v147;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v87 {
										v156 = if any(&v83) { v84.checked_rem(8u32).unwrap_or(0) } else { v85 };
										v50 = v156;
										break 'b6;
									} else {
										v50 = v85;
										break 'b6;
									}
								} else {
									v50 = v85;
									break 'b6;
								}
							}
						}
					}
					v105 = if any(&v83) { 4294967295u32 } else { v85 };
					v50 = v105;
					break 'b6;
				} else {
					v50 = v85;
					break 'b6;
				}
			}
		}
	}
	return v50;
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

/// `rg_read`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i20eb4761d9e5b0f4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u64) -> bool {
	let mut v2: R<2>;
	let mut v24: u32;
	let mut v55: bool;
	let mut v30: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: bool;
	let mut v41: bool;
	let mut v44: bool;
	let mut v48: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v60: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v66: i32;
	let mut v69: u32;
	let mut v70: bool;
	let mut v75: u32;
	let mut v77: bool;
	let mut v80: bool;
	let mut v88: u32;
	let mut v92: u32;
	let mut v95: u32;
	let mut v96: bool;
	let mut v101: bool;
	let mut v99: bool;
	let mut v106: bool;
	let mut v104: bool;
	let mut v110: u32;
	let mut v112: u32;
	let mut v118: u32;
	let mut v120: bool;
	let mut v127: u32;
	let mut v140: u32;
	let mut v147: u32;
	let mut v156: u32;
	'b3: {
		v2 = k;
		v24 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 == 4294967295u32)) {
			v55 = false;
			break 'b3;
		} else {
			v30 = (((a0.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 != 5u32)) {
				v55 = false;
				break 'b3;
			} else {
				'b8: {
					v37 = (((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v38 = (v37 & 255u32);
					v39 = (v38 >= 2u32);
					if v39 {
						v41 = (v38 <= 5u32);
						v44 = v41;
						break 'b8;
					} else {
						v44 = v39;
						break 'b8;
					}
				}
				if ((!v44)) {
					v55 = false;
					break 'b3;
				} else {
					'b13: {
						v48 = a2.wrapping_add(32u32);
						v49 = v48.wrapping_add(16u32);
						v52 = (((a0.wrapping_add(((v48 as u64))) as u64)) as *const u32).read_unaligned();
						v53 = (v52 == 2u32);
						if v53 {
							v60 = (((a0.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v62 = (((v60 & 255u32)) == v24);
							v65 = v62;
							break 'b13;
						} else {
							v65 = v53;
							break 'b13;
						}
					}
					'b16: {
						v66 = (v65 as i32);
						v69 = (((a0.wrapping_add(((v49 as u64))) as u64)) as *const u32).read_unaligned();
						v70 = (v69 == 2u32);
						if v70 {
							v75 = (((a0.wrapping_add(((v49.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v77 = (((v75 & 255u32)) == v24);
							v80 = v77;
							break 'b16;
						} else {
							v80 = v70;
							break 'b16;
						}
					}
					if ((v66 == ((v80 as i32)))) {
						v55 = false;
						break 'b3;
					} else {
						'b21: {
							if v65 {
								v88 = v48;
								break 'b21;
							} else {
								v88 = v49;
								break 'b21;
							}
						}
						'b24: {
							if v65 {
								v92 = v49;
								break 'b24;
							} else {
								v92 = v48;
								break 'b24;
							}
						}
						'b27: {
							v95 = (((a0.wrapping_add(((v92 as u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 == 4u32);
							if v96 {
								v101 = v96;
								break 'b27;
							} else {
								v99 = (v95 == 5u32);
								v101 = v99;
								break 'b27;
							}
						}
						'b30: {
							if v101 {
								v106 = v101;
								break 'b30;
							} else {
								v104 = (v95 == 2u32);
								if v104 {
									v118 = (((a0.wrapping_add(((v92.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v120 = (((v118 & 255u32)) != v24);
									v106 = v120;
									break 'b30;
								} else {
									v106 = v104;
									break 'b30;
								}
							}
						}
						v110 = (((a0.wrapping_add(((v88.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v112 = (v110.wrapping_shr(16u32 as u32) & 255u32);
						if ((!v106)) {
							v55 = false;
							break 'b3;
						} else {
							v127 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v112 >= v127)) {
								v55 = false;
								break 'b3;
							} else {
								if ((v112 >= 32u32)) {
									v55 = false;
									break 'b3;
								} else {
									v140 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v112)))) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v140 != 1u32)) {
										v55 = false;
										break 'b3;
									} else {
										v147 = (((a0.wrapping_add(((a1.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((((v147.wrapping_shr(v112 as u32) & 1u32)) != 0u32)) {
											v55 = false;
											break 'b3;
										} else {
											'b45: {
												if v65 {
													v156 = 0u32;
													break 'b45;
												} else {
													v156 = 1u32;
													break 'b45;
												}
											}
											(((a3 as u64)) as *mut u32).write_unaligned(v156);
											(((a4 as u64)) as *mut u32).write_unaligned(v112);
											v55 = true;
											break 'b3;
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
	return v55;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i20f2b290fb0127d5(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v145: u32;
	let mut v128: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v151: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v57 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				v109 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v109.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v115 = v70.wrapping_add(8u64);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v105, v54, v116);
						v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v120 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v105, v54, v119);
						v122 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v125 = v120.wrapping_add(((((v122 as u32)) as u64)));
						if v106 {
							v145 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v145)) {
								v128 = 0u32;
								'l17: loop {
									v131 = (344u32.wrapping_add(4u32.wrapping_mul(v128)) as u64);
									v132 = v117.wrapping_add(v131);
									v134 = (((v125.wrapping_add(v131) as u64)) as *const u32).read_unaligned();
									(((v132 as u64)) as *mut u32).write_unaligned(v134);
									if v106 {
										v151 = v128.wrapping_add(1u32);
										if v106 {
											if ((v151 < v145)) {
												v128 = v151;
												continue 'l17;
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
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v137 = (((v115 as u64)) as *const u32).read_unaligned();
					v138 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v105, v54, v137);
					v139 = (((v115 as u64)) as *const u32).read_unaligned();
					v140 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v105, v61, v139);
					v142 = (((v140.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v105, v138, v142);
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

/// `names_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i214bc5c713e6c9cc(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v14 = i8f2f867cd7411388(cx, fp.wrapping_add(6656), v1, a0, a1);
		v15 = and_r(v14, splat(65535u32 as u32));
		v16 = fla((fp as u64).wrapping_add(768), 56);
		v17 = fla((fp as u64).wrapping_add(6144), 24);
		zrob((fp as u64).wrapping_add(6144), &v1, 24);
		v19 = lda_u64(a0, v1);
		stj_u64(v1, v19, |j| (((fp as u64).wrapping_add(6144)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(6152), 24);
		v22 = add64(a0, splat64(8u64 as u64));
		v23 = lda_u64(v22, v1);
		v24 = add64(a0, splat64(40u64 as u64));
		v25 = lda_u64(v22, v1);
		v26 = i3db29b486d1e234f(cx, fp.wrapping_add(8192), v1, v23, v24, v25, a1);
		stj_u32(v1, v26, |j| (((fp as u64).wrapping_add(6152)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(6156), 24);
		v29 = lda_u64(v22, v1);
		v30 = lda_u64(v22, v1);
		v31 = ie8d768d7e14a560a(cx, fp.wrapping_add(8192), v1, v29, v24, v30, a1);
		stj_u32(v1, v31, |j| (((fp as u64).wrapping_add(6156)).wrapping_add(j as u64 * 24)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(6160), 24);
		stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(6160)).wrapping_add(j as u64 * 24)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(7168), 24);
		cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(6144), &v1, 24);
		v37 = fla((fp as u64).wrapping_add(2560), 24);
		cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v40 = fla((fp as u64).wrapping_add(817), 56);
		v41 = ceq_r(v15, splat(41u32 as u32));
		stj_u8(v1, and_r(orr_r(v41, ceq_r(v15, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(816), 56);
		v46 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v47 = v46;
		v48 = bic_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = cge_r(v15, splat(51u32 as u32));
				v52 = v51;
				v53 = and_r(v48, v52);
				v54 = any(&v53);
				if v54 {
					'b9: {
						v66 = i8f2f867cd7411388(cx, fp.wrapping_add(7680), v53, a0, a1);
						v69 = ceq_r(cne_r(and_r(v66, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
						v70 = v69;
						v71 = and_r(v53, v70);
						v72 = any(&v71);
						if v72 {
							v78 = lda_u64(v22, v71);
							v79 = lda_u64(v22, v71);
							v80 = ie1e0575341a8d21c(cx, fp.wrapping_add(6656), v71, v78, v24, v79, a1);
							v82 = bsl_r(v71, ceq_r(v80, splat(4294967295u32 as u32)), v69);
							v85 = v82;
							break 'b9;
						} else {
							v85 = v69;
							break 'b9;
						}
					}
					v86 = bsl_r(v53, v85, v51);
					v75 = v86;
					break 'b8;
				} else {
					v75 = v51;
					break 'b8;
				}
			}
			v76 = bsl_r(v48, v75, v46);
			v57 = v76;
			break 'b5;
		} else {
			v57 = v46;
			break 'b5;
		}
	}
	stj_u8(v1, and_r(v57, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v59 = fla((fp as u64).wrapping_add(818), 56);
	v61 = ida4b0104b45e5b5e(cx, fp.wrapping_add(5632), v1, a0, a1, add64(v16, splat64(24u64 as u64)));
	stj_u8(v1, and_r(v61, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v63 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `ch_pv_of`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i21775e59ee1c565f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v82: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v89: R<2>;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v123: u32;
	let mut v127: R<2>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v130: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v237: R<4>;
	let mut v241: R<4>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v249: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: u32;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v251: R<2>;
	let mut v272: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v280: R<2>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v33 = i5e4284d2ee0e074c(cx, fp.wrapping_add(34304), v3, a0, a2);
		v35 = ceq_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v3, v35);
		v37 = bic_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			v41 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), a2));
			v42 = add64(a0, splat64(176u64 as u64));
			v43 = lda_u32(v42, v37);
			v44 = id1861424527b59fe(cx, fp.wrapping_add(34304), v37, a0, v43, a2, splat(0u32 as u32));
			sta_u64(a4, v37, v44);
			v46 = add64(a4, splat64(8u64 as u64));
			v47 = lda_u32(v42, v37);
			v48 = id1861424527b59fe(cx, fp.wrapping_add(34304), v37, a0, v47, a2, splat(1u32 as u32));
			sta_u64(v46, v37, v48);
			v50 = add64(a4, splat64(16u64 as u64));
			v51 = lda_u32(v42, v37);
			v52 = id1861424527b59fe(cx, fp.wrapping_add(34304), v37, a0, v51, a2, splat(2u32 as u32));
			sta_u64(v50, v37, v52);
			sta_u32(add64(a4, splat64(24u64 as u64)), v37, a2);
			v56 = add64(a4, splat64(40u64 as u64));
			v60 = lda_u32_o(add64(a1, cat_w(add_r(v41, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v37);
			sta_u32(v56, v37, v60);
			v62 = add64(a4, splat64(36u64 as u64));
			v64 = lda_u32_o(add64(a1, splat64(584u64 as u64)), v37);
			v68 = lda_u32_o(add64(a1, cat_w(add_r(v41, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v37);
			sta_u32(v62, v37, add_r(v64, mul_r(splat(168u32 as u32), v68)));
			v72 = add64(a4, splat64(28u64 as u64));
			sta_u32(v72, v37, splat(0u32 as u32));
			v74 = add64(a4, splat64(32u64 as u64));
			sta_u32(v74, v37, splat(0u32 as u32));
			v79 = lda_u32_o(add64(a1, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v37);
			(v84, v85, v86) = (v37, 0u32, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v87 = any(&v84);
					if v87 {
						v96 = lda_u32(v56, v84);
						v98 = clt_r(splat(v85 as u32), v96);
						v99 = and_r(v84, v98);
						v100 = any(&v99);
						if v100 {
							v103 = lda_u32(v62, v99);
							v104 = 168u32.wrapping_mul(v85);
							v109 = lda_u32(add64(a1, cat_w(add_r(add_r(v103, splat(v104 as u32)), splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v99);
							v110 = lda_u32(v62, v99);
							v115 = lda_u32(add64(a1, cat_w(add_r(add_r(v110, splat(v104 as u32)), splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v99);
							v118 = bsl_r(v99, add_r(v86, add_r(v109, v115)), v86);
							v119 = bic_r(v99, v36);
							v120 = any(&v119);
							if v120 {
								v123 = v85.wrapping_add(1u32);
								(v84, v85, v86) = (v119, v123, v118);
								continue 'l3;
							} else {
								v89 = v118;
								break 'b9;
							}
						} else {
							v89 = v86;
							break 'b9;
						}
					} else {
						v89 = v86;
						break 'b9;
					}
				}
				'b15: {
					v90 = sub_r(v79, v89);
					v92 = cge_r(a3, v90);
					v93 = and_r(v37, v92);
					v94 = any(&v93);
					if v94 {
						v127 = bsl_r(v93, sub_r(a3, v90), a3);
						(v132, v133, v134, v135) = (v93, 0u32, v127, v10);
						'l14: loop {
							v136 = any(&v132);
							if v136 {
								v138 = lda_u32(v56, v132);
								v140 = clt_r(splat(v133 as u32), v138);
								v141 = and_r(v132, v140);
								v142 = any(&v141);
								if v142 {
									'b27: {
										v145 = lda_u32(v62, v141);
										v147 = add_r(v145, splat(168u32.wrapping_mul(v133) as u32));
										v151 = lda_u32(add64(a1, cat_w(add_r(v147, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v141);
										v155 = lda_u32(add64(a1, cat_w(add_r(v147, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v141);
										v157 = clt_r(v134, v151);
										v158 = and_r(v141, v157);
										v159 = any(&v158);
										if v159 {
											sta_u32(v72, v158, splat(1u32 as u32));
											sta_u32(v74, v158, v147);
											v164 = orr_r(v135, v158);
											v167 = v164;
											break 'b27;
										} else {
											v167 = v135;
											break 'b27;
										}
									}
									'b35: {
										v168 = bic_r(v141, v167);
										v169 = bic_r(v168, v36);
										v170 = any(&v169);
										if v170 {
											'b37: {
												v172 = add_r(v151, v155);
												v174 = clt_r(v134, v172);
												v175 = and_r(v169, v174);
												v176 = any(&v175);
												if v176 {
													sta_u32(v72, v175, splat(2u32 as u32));
													sta_u32(v74, v175, v147);
													v188 = bsl_r(v175, sub_r(v134, v151), v134);
													v189 = orr_r(v167, v175);
													(v192, v193) = (v189, v188);
													break 'b37;
												} else {
													(v192, v193) = (v167, v134);
													break 'b37;
												}
											}
											v194 = bic_r(v169, v192);
											v195 = bic_r(v194, v36);
											v197 = bsl_r(v195, sub_r(v193, v172), v193);
											(v179, v180) = (v192, v197);
											break 'b35;
										} else {
											(v179, v180) = (v167, v134);
											break 'b35;
										}
									}
									v181 = bic_r(v141, v179);
									v182 = bic_r(v181, v36);
									v183 = any(&v182);
									if v183 {
										v199 = v133.wrapping_add(1u32);
										(v132, v133, v134, v135) = (v182, v199, v180, v179);
										continue 'l14;
									} else {
										v130 = v180;
										break 'b15;
									}
								} else {
									v130 = v134;
									break 'b15;
								}
							} else {
								v130 = v134;
								break 'b15;
							}
						}
					} else {
						v130 = a3;
						break 'b15;
					}
				}
				if v38 {
					'b26: {
						sta_u32(add64(a4, splat64(44u64 as u64)), v37, v130);
						v204 = add64(a4, splat64(48u64 as u64));
						v205 = lda_u32(v72, v37);
						v206 = ceq_r(v205, splat(2u32 as u32));
						v207 = v206;
						v208 = and_r(v37, v207);
						v209 = any(&v208);
						if v209 {
							v212 = lda_u32(v74, v208);
							v216 = lda_u32_o(add64(a1, cat_w(add_r(v212, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v208);
							v218 = bsl_r(v208, cne_r(v216, splat(0u32 as u32)), v206);
							v221 = v218;
							break 'b26;
						} else {
							v221 = v206;
							break 'b26;
						}
					}
					'b32: {
						v222 = v221;
						v223 = bic_r(v37, v222);
						sta_u32(v204, v37, bsl_r(v223, splat(0u32 as u32), splat(1u32 as u32)));
						v226 = fla((fp as u64).wrapping_add(8704), 384);
						v227 = lda_u64(a4, v37);
						v228 = lda_u64(v46, v37);
						v229 = fla((fp as u64).wrapping_add(20992), 384);
						v230 = (l64(a0)[first(&v37) & 7] as u64);
						v232 = eq64(a0, splat64(v230 as u64));
						v233 = bic_r(v37, v232);
						v234 = any(&v233);
						if v234 {
							if42c8afe6af90ef4(cx, fp.wrapping_add(34304), v37, a0, v227, v228);
							v237 = fla((fp as u64).wrapping_add(54272), 384);
							cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(54272), &v37, 384);
							break 'b32;
						} else {
							i21efdc556ff51c40(cx, fp.wrapping_add(34304), v37, v230, v227, v228);
							v241 = fla((fp as u64).wrapping_add(54272), 384);
							cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(54272), &v37, 384);
							break 'b32;
						}
					}
					cpyb((fp as u64).wrapping_add(8704), (fp as u64).wrapping_add(20992), &v37, 384);
					v245 = iefd9649b1efbedb3(cx, fp.wrapping_add(34304), v37, v226);
					(v247, v248) = (v37, v245);
					'l36: loop {
						'b44: {
							v249 = any(&v247);
							if v249 {
								v254 = cne_r(v248, splat(4294967295u32 as u32));
								v255 = and_r(v247, v254);
								v256 = any(&v255);
								if v256 {
									'b47: {
										v259 = lda_u32(v72, v255);
										v260 = lda_u32(v74, v255);
										v261 = ice96a506ce73fe76(cx, fp.wrapping_add(34304), v255, a0, a1, v259, v260, v248);
										v262 = v261;
										v263 = and_r(v255, v262);
										v264 = lda_u32(v204, v263);
										v267 = and_r(v261, clt_r(v264, splat(64u32 as u32)));
										v268 = and_r(v255, v267);
										v269 = any(&v268);
										if v269 {
											v272 = lda_u32(v204, v268);
											sta_u32(v204, v268, add_r(v272, splat(1u32 as u32)));
											break 'b47;
										} else {
											break 'b47;
										}
									}
									v277 = bic_r(v255, v36);
									v278 = any(&v277);
									if v278 {
										v280 = iefd9649b1efbedb3(cx, fp.wrapping_add(34304), v277, v226);
										(v247, v248) = (v277, v280);
										continue 'l36;
									} else {
										break 'b44;
									}
								} else {
									break 'b44;
								}
							} else {
								break 'b44;
							}
						}
						v251 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v82 = v251;
						break 'b4;
					}
				} else {
					v82 = splat(if false { u32::MAX } else { 0 });
					break 'b4;
				}
			}
		} else {
			v82 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v82;
}

/// `wv_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2187b66ff968f7aa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			v41 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v48 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v49 = ic9ddc5ce83cd30f5(cx, fp.wrapping_add(3584), v2, a0, v48, splat(a4 as u32));
			v51 = add64(a0, cat_w(v49, R([vdupq_n_u32(0); 2])));
			v52 = lda_u32(v51, v2);
			v53 = ceq_r(v52, splat(6u32 as u32));
			v57 = ceq_r(orr_r(v53, ceq_r(v52, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
			v58 = and_r(v2, v57);
			v59 = bic_r(v2, v58);
			v60 = any(&v59);
			if v60 {
				v66 = lda_u32(v51, v59);
				v68 = ceq_r(v66, splat(8u32 as u32));
				v69 = and_r(v59, v68);
				v70 = bsl_r(v69, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
				v71 = orr_r(v58, v69);
				v72 = bic_r(v59, v71);
				v73 = any(&v72);
				if v73 {
					'b10: {
						v76 = add64(a0, splat64(520u64 as u64));
						v77 = lda_u32(v76, v72);
						v78 = mul_r(splat(4u32 as u32), v48);
						v82 = lda_u32_o(add64(a0, cat_w(add_r(v77, v78), R([vdupq_n_u32(0); 2]))), v72);
						v86 = lda_u32_o(add64(a0, cat_w(add_r(v82, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v72);
						v88 = ceq_r(v86, splat(0u32 as u32));
						v89 = and_r(v72, v88);
						v90 = bic_r(v72, v88);
						v91 = any(&v89);
						if v91 {
							v94 = lda_u32(v76, v89);
							v98 = lda_u32_o(add64(a0, cat_w(add_r(v94, v78), R([vdupq_n_u32(0); 2]))), v89);
							v102 = lda_u32_o(add64(a0, cat_w(add_r(v98, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v89);
							v105 = v102;
							break 'b10;
						} else {
							v105 = splat(v15 as u32);
							break 'b10;
						}
					}
					'b15: {
						v106 = any(&v90);
						if v106 {
							'b16: {
								v111 = lda_u32_o(add64(a0, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
								v112 = i8096fd2ab1584026(cx, fp.wrapping_add(3584), v90, a1, v111);
								v113 = bsl_r(v90, v112, splat(4294967295u32 as u32));
								v114 = ceq_r(v113, splat(4294967295u32 as u32));
								v115 = v114;
								v116 = bic_r(v90, v115);
								v117 = any(&v116);
								if v117 {
									v133 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v113), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v116);
									v135 = bsl_r(v116, ceq_r(v133, splat(4294967295u32 as u32)), v114);
									v138 = v135;
									break 'b16;
								} else {
									v138 = v114;
									break 'b16;
								}
							}
							v139 = v138;
							v140 = and_r(v90, v139);
							v141 = bsl_r(v140, splat(4294967293u32 as u32), v70);
							v142 = orr_r(v71, v140);
							v143 = bic_r(v90, v142);
							v144 = any(&v143);
							if v144 {
								v152 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v113), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v143);
								v153 = bsl_r(v143, v152, v105);
								(v120, v121, v122, v123) = (v142, v153, v141, v113);
								break 'b15;
							} else {
								(v120, v121, v122, v123) = (v142, v105, v141, v113);
								break 'b15;
							}
						} else {
							(v120, v121, v122, v123) = (v71, v105, v70, splat(4294967295u32 as u32));
							break 'b15;
						}
					}
					v124 = bic_r(v72, v120);
					v125 = any(&v124);
					if v125 {
						v156 = ceq_r(v121, splat(4294967295u32 as u32));
						v157 = v156;
						v158 = bic_r(v124, v157);
						v162 = orr_r(v156, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v121.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32)));
						v163 = and_r(v124, v162);
						v164 = bsl_r(v163, splat(4294967295u32 as u32), v122);
						v165 = orr_r(v120, v163);
						v166 = bic_r(v124, v165);
						v167 = any(&v166);
						if v167 {
							'b25: {
								v170 = cne_r(v123, splat(4294967295u32 as u32));
								v171 = v170;
								v172 = and_r(v166, v171);
								v173 = any(&v172);
								if v173 {
									v179 = lda_u32_o(add64(a0, cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v172);
									v182 = bsl_r(v172, cne_r(and_r(v179, splat(16777216u32 as u32)), splat(0u32 as u32)), v170);
									v185 = v182;
									break 'b25;
								} else {
									v185 = v170;
									break 'b25;
								}
							}
							'b30: {
								v186 = v185;
								v187 = and_r(v166, v186);
								v188 = any(&v187);
								if v188 {
									'b31: {
										v196 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v123), splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v187);
										v198 = ceq_r(v196, splat(4294967295u32 as u32));
										v199 = bic_r(v187, v198);
										v200 = any(&v199);
										if v200 {
											v214 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v196), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v199);
											v215 = bsl_r(v199, v214, splat(4294967295u32 as u32));
											v218 = v215;
											break 'b31;
										} else {
											v218 = splat(4294967295u32 as u32);
											break 'b31;
										}
									}
									v219 = ceq_r(v218, splat(4294967295u32 as u32));
									v220 = v219;
									v221 = bic_r(v187, v220);
									v225 = orr_r(v219, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v218.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32)));
									v226 = and_r(v187, v225);
									v227 = bsl_r(v226, splat(4294967292u32 as u32), v164);
									v228 = orr_r(v165, v226);
									(v203, v204) = (v228, v227);
									break 'b30;
								} else {
									(v203, v204) = (v165, v164);
									break 'b30;
								}
							}
							v205 = bic_r(v166, v203);
							v206 = any(&v205);
							if v206 {
								v231 = bsl_r(v205, and_r(v121, splat(7)), v204);
								v64 = v231;
								break 'b5;
							} else {
								v64 = v204;
								break 'b5;
							}
						} else {
							v64 = v164;
							break 'b5;
						}
					} else {
						v64 = v122;
						break 'b5;
					}
				} else {
					v64 = v70;
					break 'b5;
				}
			} else {
				v64 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v62 = i59119b6cf1c0ad9d(cx, fp.wrapping_add(0), v2, v24, v28, v33, a3, a4, a5);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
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

/// `ch_steps`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i21efdc556ff51c40(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v1 = k;
	v8 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v9 = fla((fp as u64).wrapping_add(39168), 384);
	v10 = (fp as u64).wrapping_add(51456);
	i95cfc2da765b5ff9(cx, fp.wrapping_add(76288), v1, a0, v8);
	v12 = (fp as u64).wrapping_add(94720);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 384);
	cpy(at((fp as u64).wrapping_add(39168), iota(0), 384), [(v10 as u64); 8], &v1, 384);
	v15 = fla((fp as u64).wrapping_add(39472), 384);
	stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39472)).wrapping_add(j as u64 * 384)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(39448), 384);
	stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39448)).wrapping_add(j as u64 * 384)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(39432), 384);
	stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39432)).wrapping_add(j as u64 * 384)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(39440), 384);
	stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39440)).wrapping_add(j as u64 * 384)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(64000), 384);
	cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(39168), &v1, 384);
	v25 = fla((fp as u64).wrapping_add(7424), 384);
	cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(64000), &v1, 384);
	v27 = fla((fp as u64).wrapping_add(19968), 384);
	cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(7424), &v1, 384);
	return ;
}

/// `sk_rank_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i21f358119a1a989b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v6: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<4>;
	let mut v40: u32;
	let mut v41: R<2>;
	v6 = k;
	v17 = i54b83b1546fc88d9(cx, fp.wrapping_add(2560), v6, 0u64, 0u32, a1);
	v18 = a0.wrapping_add(51536u64);
	v20 = lo::<2, 4>(shr64(v17, (56u64 as u32) % 64));
	v22 = orr_r(shl64(v17, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v24, v25, v26) = (v6, v22, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v47 = eq64(and_r(v25, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v48 = and_r(v24, v47);
				v49 = any(&v48);
				if v49 {
					v53 = bsl_w(v48, shl64(v25, (1u64 as u32) % 64), v25);
					v55 = bsl_r(v48, add_r(v26, splat(1u32 as u32)), v26);
					(v24, v25, v26) = (v48, v53, v55);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v29 = add_r(v26, splat(1u32 as u32));
		v30 = mul_r(v20, splat(32u32 as u32));
		v32 = clt_r(v29, splat(32u32 as u32));
		v33 = bic_r(v6, v32);
		v36 = sub_r(add_r(v30, bsl_r(v33, splat(32u32 as u32), v29)), splat(1u32 as u32));
		v39 = add64(splat64(v18 as u64), mul64(cat_w(v36, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v40 = (a2 as u32);
		v41 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v6, v36), 4);
		{ let i = words2(v36); stj_u32(v6, add_r(v41, splat(v40 as u32)), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	}
}

/// `chains_place_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i221d23ddd2adf271(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<4>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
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
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v131: u64;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u32;
	v8 = k;
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(36352), v8);
	v53 = (fp as u64).wrapping_add(53248);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i293a92c25bd9ddf3(cx, fp.wrapping_add(36352), v8, a3, a27);
	v58 = ceq_r(v56, splat(4294967295u32 as u32));
	v59 = and_r(v8, v58);
	v60 = bic_r(v8, v59);
	v61 = any(&v60);
	if v61 {
		v63 = (words2(v56)[first(&v60) & 7] as u32);
		v64 = i2a99190bff3d97c7(cx, fp.wrapping_add(36352), v60, a3, v63);
		v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v60);
		v67 = mul_r(v56, v66);
		v70 = add64(splat64(a1 as u64), mul64(cat_w(v67, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v72 = lda_u32(add64(a3, splat64(16u64 as u64)), v60);
		v75 = add64(splat64(a2 as u64), cat_w(mul_r(v56, v72), R([vdupq_n_u32(0); 2])));
		v79 = mul_r(v56, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v81 = mul64(cat_w(v79, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v82 = add64(splat64(a4 as u64), v81);
		v83 = add64(splat64(a5 as u64), v81);
		v85 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v60, v79), 4);
		v86 = cne_r(v85, splat(0u32 as u32));
		v87 = v86;
		v88 = bic_r(v60, v87);
		v90 = ld_u32(base_on(&v88, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v88, v79), 4);
		v93 = orr_r(v86, cne_r(v90, splat(0u32 as u32)));
		v94 = and_r(v60, v93);
		v95 = orr_r(v59, v94);
		v96 = bic_r(v60, v95);
		v97 = any(&v96);
		if v97 {
			v102 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
			v103 = lda_u32(a3, v96);
			v108 = lda_u32_o(add64(v82, mul64(cat_w(add_r(splat(0u32 as u32), v103), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
			v110 = cge_r(v102, v108);
			v111 = and_r(v96, v110);
			v112 = orr_r(v95, v111);
			v113 = bic_r(v96, v112);
			v114 = any(&v113);
			if v114 {
				'b9: {
					v117 = fla((fp as u64).wrapping_add(19968), 216);
					v118 = fla((fp as u64).wrapping_add(26880), 216);
					v119 = (l64(v75)[first(&v113) & 7] as u64);
					v121 = eq64(v75, splat64(v119 as u64));
					v122 = bic_r(v113, v121);
					v123 = any(&v122);
					if v123 {
						i88cbe657be768dfa(cx, fp.wrapping_add(36352), v113, splat64(v50 as u64), v75);
						v127 = fla((fp as u64).wrapping_add(51200), 216);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(51200), &v113, 216);
						break 'b9;
					} else {
						i102fc6711a2d6a7c(cx, fp.wrapping_add(36352), v113, v50, v119);
						v131 = (fp as u64).wrapping_add(51200);
						cpy(at((fp as u64).wrapping_add(26880), iota(0), 216), [(v131 as u64); 8], &v113, 216);
						break 'b9;
					}
				}
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v113, 216);
				v136 = ldg_u32_o((0u64.wrapping_add((a1 as u64)).wrapping_add(44u64)) as *const u8, ix_on(v113, v67), 4);
				v137 = i84933b8803f657d7(cx, fp.wrapping_add(36352), v113, v50, v136);
				v139 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v102));
				v142 = lda_u32_o(add64(v137, cat_w(v139, R([vdupq_n_u32(0); 2]))), v113);
				v146 = lda_u32_o(add64(v137, cat_w(add_r(v139, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v113);
				v148 = lda_u32_o(add64(v137, splat64(520u64 as u64)), v113);
				(v150, v151, v152) = (v113, 0u32, v112);
				'l10: loop {
					v153 = any(&v150);
					if v153 {
						v156 = clt_r(splat(v151 as u32), v146);
						v157 = and_r(v150, v156);
						v158 = any(&v157);
						if v158 {
							'b17: {
								v166 = lda_u32(add64(v137, cat_w(add_r(v148, mul_r(splat(4u32 as u32), add_r(v142, splat(v151 as u32)))), R([vdupq_n_u32(0); 2]))), v157);
								v167 = ibeaba557fe7e3209(cx, fp.wrapping_add(36352), v157, v117, v137, v102, splat(v151 as u32), v166, splat64(0u64 as u64), splat(0u32 as u32), false);
								v169 = cne_r(v167, splat(0u32 as u32));
								v170 = and_r(v157, v169);
								v171 = any(&v170);
								if v171 {
									sta_u32(add64(v137, cat_w(add_r(v139, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v170, v167);
									v178 = orr_r(v152, v170);
									v181 = v178;
									break 'b17;
								} else {
									v181 = v152;
									break 'b17;
								}
							}
							v182 = bic_r(v157, v181);
							v183 = any(&v182);
							if v183 {
								v185 = v151.wrapping_add(1u32);
								(v150, v151, v152) = (v182, v185, v181);
								continue 'l10;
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

/// `ch_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2248c29a80d2493b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<2> {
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
			v18 = fla((fp as u64).wrapping_add(8192), 384);
			v19 = (fp as u64).wrapping_add(40704);
			v20 = (fp as u64).wrapping_add(52992);
			i95cfc2da765b5ff9(cx, fp.wrapping_add(77824), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(96256);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 384);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 384);
			v25 = (fp as u64).wrapping_add(41008);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(40984);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(40968);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(40976);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(65536);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 384);
			v35 = (fp as u64).wrapping_add(20480);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 384), [(v35 as u64); 8], &v1, 384);
			v38 = iefd9649b1efbedb3(cx, fp.wrapping_add(33792), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, splat64(a3 as u64));
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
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
							v71 = iefd9649b1efbedb3(cx, fp.wrapping_add(33792), v49, v18);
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

/// `clif_f16_column`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i236ac81d62d9c573(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = i93fe61e39863301a(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = i93fe61e39863301a(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = iba5deb07bd46fd93(cx, fp.wrapping_add(0), v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i237042afa21391a9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = ib72ef352124c490a(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i61069c3aae608650(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `wv_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i23b9a4dd1e8159e1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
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
		v11 = add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2])));
		v12 = lda_u32(v11, v0);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u32(v11, v17);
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

/// `k0_pass_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i23c13ee53cc52d70(cx: Cx) {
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
	ib40e7e63ddba9de6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i23c85e423318d411(cx: Cx) {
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
	ia47d3f75b5a4708e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_col_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i23cdaa5ff1f8661f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	v3 = k;
	v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
	v23 = add64(shrv64(v19, and_r(lo::<2, 4>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<2, 4>(shrv64(v32, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))));
	v41 = add_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<2, 4>(v32)), v49);
	v54 = add_r(add_r(a1, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(8u32 as u32));
	v57 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `ch_pv_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i23dd9d9b3ab1a551(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v13: i64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: u32;
	let mut v32: u32;
	let mut v36: i64;
	let mut v39: R<2>;
	let mut v40: i64;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: u32;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v19 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = ceq_r(a3, splat(4294967294u32 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			v30 = (((a1.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = (2147483648u32 | v19.wrapping_shl(8u32 as u32));
			v36 = (((v32 | 4u32.wrapping_mul(v30).wrapping_add(2u32))) as i64);
			(v39, v40) = (v24, v36);
			break 'b3;
		} else {
			(v39, v40) = (v6, v13);
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = i130258beab1cdd38(cx, fp.wrapping_add(10240), v41, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
				v46 = cne_r(v44, splat(4294967295u32 as u32));
				v47 = and_r(v41, v46);
				v48 = any(&v47);
				if v48 {
					v53 = add_r(v44, splat(8u32 as u32));
					v56 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v47, v53), 1);
					v58 = (2147483648u32 | v19.wrapping_shl(8u32 as u32));
					v63 = bsl_w(v47, cat_w(orr_r(splat(v58 as u32), add_r(mul_r(splat(4u32 as u32), v56), splat(0u32 as u32))), R([vdupq_n_u32(0); 2])), splat64(v40 as u64));
					v64 = orr_r(v39, v47);
					(v67, v68) = (v64, v63);
					break 'b9;
				} else {
					(v67, v68) = (v39, splat64(v40 as u64));
					break 'b9;
				}
			}
			v69 = bic_r(v41, v67);
			v70 = any(&v69);
			if v70 {
				v73 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v69);
				v74 = id1861424527b59fe(cx, fp.wrapping_add(10240), v69, a0, v73, a3, splat(5u32 as u32));
				v75 = bsl_w(v69, v74, v68);
				v51 = v75;
				break 'b8;
			} else {
				v51 = v68;
				break 'b8;
			}
		} else {
			v51 = splat64(v40 as u64);
			break 'b8;
		}
	}
	return v51;
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i23df016022e0e663(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v27: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v98: R<4>;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v110: bool;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v197: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v172: u32;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v43 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<2, 4>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 2])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56) = (v4, v51, splat(if v27 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v57 = any(&v53);
			if v57 {
				v64 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v54.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
				v67 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v64, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v68 = cat_w(v32, R([vdupq_n_u32(0); 2]));
				v69 = shlv64(v67, and_r(lo::<2, 4>(v68), splat(63)));
				v71 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 2]));
				v77 = add64(v69, mul64(v71, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v64), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))));
				v80 = lt64(v77, splat64(((a4 as u64)) as u64));
				v81 = and_r(v53, v80);
				v82 = any(&v81);
				if v82 {
					'b12: {
						v86 = cge_r(v54, splat(96u32 as u32));
						v87 = and_r(v81, v86);
						v88 = bsl_r(v87, splat(if false { u32::MAX } else { 0 }), v55);
						v89 = orr_r(v56, v87);
						v90 = bic_r(v81, v89);
						v91 = any(&v90);
						if v91 {
							v98 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v54.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) })), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
							(v106, v107, v108, v109) = (v90, 0u32, v88, v89);
							'l11: loop {
								'b20: {
									v110 = any(&v106);
									if v110 {
										v118 = clt_r(splat(v107 as u32), v36);
										v119 = and_r(v106, v118);
										v120 = any(&v119);
										if v120 {
											'b27: {
												v123 = v107.wrapping_mul(776u32);
												v124 = add_r(v47, splat(v123 as u32));
												v125 = add_r(v124, splat(0u32 as u32));
												v128 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v119, v125), 1);
												v130 = mul64(v98, cat_w(v128, R([vdupq_n_u32(0); 2])));
												v133 = lt64(splat64(((4292870144u32 as u64)) as u64), v130);
												v134 = and_r(v119, v133);
												v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v108);
												v136 = orr_r(v109, v134);
												v137 = bic_r(v119, v136);
												v138 = any(&v137);
												if v138 {
													v141 = lo::<2, 4>(v130);
													v143 = cge_r(v141, splat(16384u32 as u32));
													v144 = bic_r(v137, v143);
													v146 = i957494c29fce0569(cx, fp.wrapping_add(4608), v137, a1, a2, v141, bsl_r(v144, splat(64u32 as u32), splat(16384u32 as u32)));
													v148 = ceq_r(v146, splat(4294967295u32 as u32));
													v149 = and_r(v137, v148);
													v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v135);
													v151 = orr_r(v136, v149);
													v152 = bic_r(v137, v151);
													v153 = any(&v152);
													if v153 {
														v161 = add_r(v124, splat(8u32 as u32));
														v163 = add_r(v161, mul_r(splat(8u32 as u32), v54));
														v165 = add64(splat64(a0 as u64), cat_w(v163, R([vdupq_n_u32(0); 2])));
														v166 = cat_w(v146, R([vdupq_n_u32(0); 2]));
														{ let i = words2(v163); stj_u64(v152, sub64(v166, cat_w(v124, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v156, v157) = (v151, v150);
														break 'b27;
													} else {
														(v156, v157) = (v151, v150);
														break 'b27;
													}
												} else {
													(v156, v157) = (v136, v135);
													break 'b27;
												}
											}
											v158 = bic_r(v119, v156);
											v159 = any(&v158);
											if v159 {
												v172 = v107.wrapping_add(1u32);
												(v106, v107, v108, v109) = (v158, v172, v157, v156);
												continue 'l11;
											} else {
												(v112, v113) = (v156, v157);
												break 'b20;
											}
										} else {
											(v112, v113) = (v109, v108);
											break 'b20;
										}
									} else {
										(v112, v113) = (v109, v108);
										break 'b20;
									}
								}
								v114 = bic_r(v90, v112);
								v115 = any(&v114);
								if v115 {
									v175 = add_r(v54, splat(1u32 as u32));
									{ let i = words2(v48); stj_u32(v114, v175, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v177 = add_r(v28, splat(4u32 as u32));
									v179 = add64(splat64(a0 as u64), cat_w(v177, R([vdupq_n_u32(0); 2])));
									v180 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v175.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
									v184 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v180, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v68), splat(63)));
									v186 = cat_w(and_r(v175, splat(3)), R([vdupq_n_u32(0); 2]));
									{ let i = words2(v177); stj_u32(v114, (lo::<2, 4>(add64(v184, mul64(v186, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v180), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									(v101, v102) = (v112, v113);
									break 'b12;
								} else {
									(v101, v102) = (v112, v113);
									break 'b12;
								}
							}
						} else {
							(v101, v102) = (v89, v88);
							break 'b12;
						}
					}
					v103 = bic_r(v81, v101);
					v104 = any(&v103);
					if v104 {
						v197 = add_r(v54, splat(1u32 as u32));
						(v53, v54, v55, v56) = (v103, v197, v102, v101);
						continue 'l1;
					} else {
						(v59, v60) = (v101, v102);
						break 'b6;
					}
				} else {
					(v59, v60) = (v56, v55);
					break 'b6;
				}
			} else {
				(v59, v60) = (v56, v55);
				break 'b6;
			}
		}
		'b13: {
			v61 = bic_r(v4, v59);
			v62 = any(&v61);
			if v62 {
				v200 = add_r(v28, splat(0u32 as u32));
				v202 = add64(splat64(a0 as u64), cat_w(v200, R([vdupq_n_u32(0); 2])));
				v203 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v200), 1);
				{ let i = words2(v200); stj_u32(v61, add_r(v203, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v206 = bsl_r(v61, splat(if true { u32::MAX } else { 0 }), v60);
				v209 = v206;
				break 'b13;
			} else {
				v209 = v60;
				break 'b13;
			}
		}
		return v209;
	}
}

/// `intern_hash`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i245b0c5338eb55cb(cx: Cx) {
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
	i3b6a0d3954b289d1(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

