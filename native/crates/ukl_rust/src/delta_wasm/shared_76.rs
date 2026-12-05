//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `order_passes_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifca84389f35d13be(cx: Cx) {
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
	i52aeecc7d62b88c2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_run_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifca913d998ba6002(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v20: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v13 = ica442045dba5cf5e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v12, a1);
	(v15, v16, v17) = (v1, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v15, v22), 1);
				v28 = and_r(clt_r(v16, v25), v17);
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					'b9: {
						v36 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
						v37 = and_r(v29, v36);
						v38 = any(&v37);
						if v38 {
							v41 = id02abe6c05a9edee(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v37, a2, a3, v16);
							v46 = ic2dcbb6836c53f3c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v37, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v16)))));
							v48 = bsl_r(v37, eq64(v41, v46), v17);
							v51 = v48;
							break 'b9;
						} else {
							v51 = v17;
							break 'b9;
						}
					}
					if v30 {
						v54 = bsl_r(v29, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17) = (v29, v54, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `po_subset`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifcf21c28188f78d9(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v36: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			(v21, v22, v23) = (v2, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v27 = clt_r(v22, a2);
					v28 = and_r(v21, v27);
					v29 = any(&v28);
					if v29 {
						v36 = lda_u8(add64(a0, cat_w(add_r(add_r(a1, splat(114688u32 as u32)), v22), R([vdupq_n_u32(0); 2]))), v28);
						v41 = ne64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v42 = and_r(v28, v41);
						v45 = bsl_r(v42, orr_r(v23, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))))), v23);
						if v29 {
							v49 = bsl_r(v28, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23) = (v28, v49, v45);
							continue 'l3;
						} else {
							v19 = v45;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i997ddd72dbe6deeb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1, a2, a3);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `by_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifcfedd3fb2541450(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v21: R<2>;
	let mut v52: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(0), 104);
	cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
	(v13, v14, v15, v16) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = fla((cx.fp as u64).wrapping_add(96), 104);
				v26 = ld_u32(((cx.fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
				v28 = clt_r(v14, v26);
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = add64(v10, splat64(80u64 as u64));
					v36 = add64(v33, mul64(cat_w(v14, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v37 = lda_u32(v36, v29);
					v38 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a1, v37);
					v39 = lda_u32(v36, v29);
					v40 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v52 = bsl_r(v47, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16) = (v47, v52, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `blob_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd0baa40a44025f2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: i64;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v36: R<2>;
	let mut v50: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v52: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v100: R<4>;
	let mut v103: u64;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla((cx.fp as u64).wrapping_add(18176), 368);
	ib7e52b006a9bf026(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, a0, a1, 0u32, v20);
	v23 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v3, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v3, 368);
	v26 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v18);
	(v28, v29, v30, v31) = (v3, v26, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = cne_r(v29, splat(4294967295u32 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					(v47, v48, v49) = (v41, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v50 = any(&v47);
							if v50 {
								v63 = and_r(clt_r(v48, splat(4u32 as u32)), v49);
								v64 = and_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v29);
									v69 = fla((cx.fp as u64).wrapping_add(37632), 80);
									i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v68);
									v71 = fla((cx.fp as u64).wrapping_add(49664), 80);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v64, 80);
									v73 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v69, v29, v48);
									v77 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v64, v48), 8);
									v79 = bsl_r(v64, eq64(v73, v77), v49);
									v80 = bic_r(v64, v30);
									v81 = any(&v80);
									if v81 {
										v85 = bsl_r(v80, add_r(v48, splat(1u32 as u32)), v48);
										(v47, v48, v49) = (v80, v85, v79);
										continue 'l7;
									} else {
										v52 = v79;
										break 'b12;
									}
								} else {
									v52 = v49;
									break 'b12;
								}
							} else {
								v52 = v49;
								break 'b12;
							}
						}
						'b17: {
							v53 = bic_r(v41, v30);
							v55 = ceq_r(v52, R([vdupq_n_u32(0); 2]));
							v56 = and_r(v53, v55);
							v57 = bic_r(v53, v56);
							v58 = bic_r(v57, v30);
							v59 = any(&v58);
							if v59 {
								v88 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								v89 = fla((cx.fp as u64).wrapping_add(37632), 80);
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v88);
								v91 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v93 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(4u32 as u32));
								(((a3 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v93)))[last(&v58)] as u32));
								v96 = a3.wrapping_add(4u64);
								v97 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v97);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v100 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(5u32 as u32));
								(((v96 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v100)))[last(&v58)] as u32));
								v103 = a3.wrapping_add(8u64);
								v104 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v104);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v107 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(6u32 as u32));
								(((v103 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v107)))[last(&v58)] as u32));
								v110 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v31);
								v111 = orr_r(v30, v58);
								(v114, v115) = (v111, v110);
								break 'b17;
							} else {
								(v114, v115) = (v30, v31);
								break 'b17;
							}
						}
						v116 = bic_r(v41, v114);
						v117 = any(&v116);
						if v117 {
							v119 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v116, v18);
							v120 = bsl_r(v116, v119, v29);
							(v28, v29, v30, v31) = (v116, v120, v114, v115);
							continue 'l1;
						} else {
							(v34, v35) = (v114, v115);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
	}
}

/// `wv_level`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd189fe701f9384f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v88: R<4>;
	let mut v92: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v104: R<4>;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v105: R<4>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v362: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v229: R<2>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v285: R<4>;
	let mut v286: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<4>;
	let mut v301: R<4>;
	let mut v303: R<2>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v311: R<2>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v317: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<4>;
	let mut v318: bool;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v343: u64;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v351: R<4>;
	let mut v355: R<4>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	'b5: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v30 = 0i64;
		v31 = (l64(a0)[first(&v5) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = (l64(a1)[first(&v5) & 7] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a2)[first(&v5) & 7] as u64);
		v42 = eq64(a2, splat64(v40 as u64));
		v43 = bic_r(v5, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a3)[first(&v5) & 7] as u64);
		v47 = eq64(a3, splat64(v45 as u64));
		v48 = bic_r(v5, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a4)[first(&v5) & 7] as u64);
		v52 = eq64(a4, splat64(v50 as u64));
		v53 = bic_r(v5, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a4, splat64(324u64 as u64));
				v58 = lda_u32(v57, v5);
				v65 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v5);
				v67 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
				v72 = lda_u32(add64(a1, cat_w(add_r(v67, mul_r(splat(4u32 as u32), v65)), R([vdupq_n_u32(0); 2]))), v5);
				v76 = lda_u32(add64(a1, cat_w(add_r(v72, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v5);
				v77 = fla((cx.fp as u64).wrapping_add(8960), 288);
				v78 = fla((cx.fp as u64).wrapping_add(18176), 288);
				v79 = orr_r(v44, v53);
				v80 = orr_r(v79, v48);
				v81 = any(&v80);
				if v81 {
					i952a199107a74bbb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a1, a2, a4, a5, a3);
					v88 = fla((cx.fp as u64).wrapping_add(48128), 288);
					cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(48128), &v5, 288);
					break 'b6;
				} else {
					if9071b68e2322566(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, v31, v35, v40, v50, a5, v45);
					v92 = fla((cx.fp as u64).wrapping_add(48128), 288);
					cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(48128), &v5, 288);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(18176), &v5, 288);
			(v97, v98, v99, v100, v101) = (v5, splat(0u32 as u32), v12, splat64(v30 as u64), splat64((0i64 as i64) as u64));
			'l7: loop {
				'b12: {
					v102 = any(&v97);
					if v102 {
						v108 = clt_r(v98, v76);
						v109 = and_r(v97, v108);
						v110 = any(&v109);
						if v110 {
							'b17: {
								v113 = i9d3405895b4cec2d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v109, a1, v65, v98);
								v115 = add64(a1, cat_w(v113, R([vdupq_n_u32(0); 2])));
								v116 = lda_u32(v115, v109);
								v117 = ceq_r(v116, splat(6u32 as u32));
								v120 = orr_r(v117, ceq_r(v116, splat(8u32 as u32)));
								v121 = and_r(v109, v120);
								v122 = orr_r(v99, v121);
								v123 = bic_r(v109, v122);
								v124 = any(&v123);
								if v124 {
									'b18: {
										v129 = add64(a1, cat_w(add_r(v113, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
										v130 = lda_u32(v129, v123);
										v131 = ceq_r(v130, splat(4294967295u32 as u32));
										v132 = v131;
										v133 = bic_r(v123, v132);
										v134 = any(&v133);
										if v134 {
											v143 = lda_u32(add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v133);
											v146 = bsl_r(v133, cne_r(and_r(v143, splat(255u32 as u32)), splat(255u32 as u32)), v131);
											v149 = v146;
											break 'b18;
										} else {
											v149 = v131;
											break 'b18;
										}
									}
									'b23: {
										v150 = v149;
										v151 = bic_r(v123, v150);
										v152 = any(&v151);
										if v152 {
											v154 = lda_u32(v115, v151);
											v156 = bsl_r(v151, ceq_r(v154, splat(7u32 as u32)), v149);
											v159 = v156;
											break 'b23;
										} else {
											v159 = v149;
											break 'b23;
										}
									}
									v160 = v159;
									v161 = and_r(v123, v160);
									v162 = bic_r(v123, v161);
									v163 = any(&v162);
									if v163 {
										'b28: {
											v168 = lda_u32(add64(a1, cat_w(add_r(v113, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v162);
											v169 = i2222030952adbdad(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v162, a2, v168);
											v170 = ceq_r(v169, splat(4294967295u32 as u32));
											v171 = v170;
											v172 = bic_r(v162, v171);
											v173 = any(&v172);
											if v173 {
												v182 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v172);
												v184 = bsl_r(v172, ceq_r(v182, splat(4294967295u32 as u32)), v170);
												v187 = v184;
												break 'b28;
											} else {
												v187 = v170;
												break 'b28;
											}
										}
										'b31: {
											v188 = v187;
											v189 = bic_r(v162, v188);
											v190 = any(&v189);
											if v190 {
												v198 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v189);
												v200 = lda_u32(add64(a2, splat64(324u64 as u64)), v189);
												v206 = lda_u32(add64(a2, cat_w(add_r(add_r(v200, mul_r(splat(128u32 as u32), v198)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v189);
												v209 = bsl_r(v189, ceq_r(cne_r(v206, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v187);
												v212 = v209;
												break 'b31;
											} else {
												v212 = v187;
												break 'b31;
											}
										}
										v213 = v212;
										v214 = and_r(v162, v213);
										v215 = orr_r(v161, v214);
										v216 = bic_r(v162, v122);
										v217 = bic_r(v216, v215);
										v218 = any(&v217);
										if v218 {
											'b36: {
												v220 = lda_u32(v129, v217);
												v221 = add_r(splat(4u32 as u32), v220);
												v222 = lda_u32(v57, v217);
												v229 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v222, a5), v221))), R([vdupq_n_u32(0); 2]))), v217);
												v232 = add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
												v233 = lda_u32(v232, v217);
												v237 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v233.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
												v238 = and_r(v217, v237);
												v239 = bic_r(v217, v237);
												v240 = any(&v238);
												if v240 {
													v243 = ib9a7520307c2cc58(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v238, a2, a3, v169);
													v246 = v243;
													break 'b36;
												} else {
													v246 = splat(v17 as u32);
													break 'b36;
												}
											}
											'b39: {
												v247 = bsl_r(v239, splat(4294967295u32 as u32), v246);
												v248 = ceq_r(v247, splat(4294967295u32 as u32));
												v251 = and_r(v248, cne_r(and_r(v229, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v252 = v251;
												v253 = and_r(v217, v252);
												v254 = any(&v253);
												if v254 {
													v256 = i25179db753a6860f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v253, a2, a3, v169);
													v258 = bsl_r(v253, cne_r(v256, splat(4294967295u32 as u32)), v251);
													v261 = v258;
													break 'b39;
												} else {
													v261 = v251;
													break 'b39;
												}
											}
											'b42: {
												v262 = v261;
												v263 = and_r(v217, v262);
												v264 = bic_r(v217, v262);
												v265 = any(&v263);
												if v265 {
													v267 = i25179db753a6860f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v263, a2, a3, v169);
													v268 = i25179db753a6860f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v263, a2, a3, v169);
													v269 = lda_u64(a3, v263);
													v271 = lda_u32(add64(a3, splat64(32u64 as u64)), v263);
													v276 = lda_u32(add64(v269, mul64(cat_w(add_r(v271, v268), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v263);
													v277 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v263, a0, v276);
													v279 = lda_u32(add64(v277, splat64(344u64 as u64)), v263);
													v281 = i224ae3a036619c06(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v263, a0, a3, v267, v229, sub_r(v279, splat(1u32 as u32)));
													v282 = bsl_w(v263, v281, v100);
													v285 = v282;
													break 'b42;
												} else {
													v285 = v100;
													break 'b42;
												}
											}
											'b47: {
												v286 = any(&v264);
												if v286 {
													'b48: {
														v289 = cne_r(v247, splat(4294967295u32 as u32));
														v290 = and_r(v264, v289);
														v291 = bic_r(v264, v289);
														v292 = any(&v290);
														if v292 {
															v301 = lda_u64(a3, v290);
															v303 = lda_u32(add64(a3, splat64(32u64 as u64)), v290);
															v308 = lda_u32(add64(v301, mul64(cat_w(add_r(v303, v247), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v290);
															v309 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v290, a0, v308);
															v311 = lda_u32(add64(v309, splat64(344u64 as u64)), v290);
															v313 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v290, v309, v229, sub_r(v311, splat(1u32 as u32)));
															v314 = bsl_w(v290, v313, v285);
															v317 = v314;
															break 'b48;
														} else {
															v317 = v285;
															break 'b48;
														}
													}
													v318 = any(&v291);
													if v318 {
														'b53: {
															v320 = lda_u32(v232, v291);
															v322 = and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
															v323 = lda_u32(v57, v291);
															v330 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v323, a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v291);
															v332 = id7732db905363372(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v291, v77, v169, v322, v330);
															v339 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v291);
															v340 = sub_r(v339, splat(1u32 as u32));
															v341 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, a0, v332, v229);
															v342 = fla((cx.fp as u64).wrapping_add(36608), 80);
															v343 = (l64(a0)[first(&v291) & 7] as u64);
															v345 = eq64(a0, splat64(v343 as u64));
															v346 = bic_r(v291, v345);
															v347 = any(&v346);
															if v347 {
																idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, a0, v341);
																v351 = fla((cx.fp as u64).wrapping_add(48640), 80);
																cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v291, 80);
																break 'b53;
															} else {
																i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, v343, v341);
																v355 = fla((cx.fp as u64).wrapping_add(48640), 80);
																cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v291, 80);
																break 'b53;
															}
														}
														v358 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, v342, v229, v340);
														v359 = bsl_w(v291, v358, v317);
														v295 = v359;
														break 'b47;
													} else {
														v295 = v317;
														break 'b47;
													}
												} else {
													v295 = v285;
													break 'b47;
												}
											}
											v297 = lt64s(v101, v295);
											v298 = and_r(v217, v297);
											v299 = bsl_w(v298, v295, v101);
											(v137, v138) = (v295, v299);
											break 'b17;
										} else {
											(v137, v138) = (v100, v101);
											break 'b17;
										}
									} else {
										(v137, v138) = (v100, v101);
										break 'b17;
									}
								} else {
									(v137, v138) = (v100, v101);
									break 'b17;
								}
							}
							if v124 {
								v362 = bsl_r(v123, add_r(v98, splat(1u32 as u32)), v98);
								(v97, v98, v99, v100, v101) = (v123, v362, v122, v137, v138);
								continue 'l7;
							} else {
								v104 = v138;
								break 'b12;
							}
						} else {
							v104 = v101;
							break 'b12;
						}
					} else {
						v104 = v101;
						break 'b12;
					}
				}
				v105 = add64(v104, splat64((1i64 as i64) as u64));
				v85 = v105;
				break 'b5;
			}
		} else {
			v83 = if48a9ad4ae73f6d9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v31, v35, v40, v45, v50, a5);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd32f0770c9c9c60(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v150: u32;
	let mut v132: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v156: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v119 = v67.wrapping_add(8u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v123);
					v126 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v129 = v124.wrapping_add(((((v126 as u32)) as u64)));
					if v101 {
						v150 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v150)) {
							v132 = 0u32;
							'l18: loop {
								v135 = (344u32.wrapping_add(4u32.wrapping_mul(v132)) as u64);
								v136 = v121.wrapping_add(v135);
								v138 = (((v129.wrapping_add(v135) as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v138);
								if v101 {
									v156 = v132.wrapping_add(1u32);
									if v101 {
										if ((v156 < v150)) {
											v132 = v156;
											continue 'l18;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v141 = (((v119 as u64)) as *const u32).read_unaligned();
				v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v141);
				v143 = (((v53 as u64)) as *const u64).read_unaligned();
				v144 = (((v119 as u64)) as *const u32).read_unaligned();
				v145 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v143, v144);
				v147 = (((v145.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v142, v147);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_seal_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd40e95fead7b058(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v154: u32;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v165: u32;
	let mut v168: u32;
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
				v66 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = a2.wrapping_add(((v84.wrapping_mul(v50) as u64)));
								v145 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v51 as u64); 8], &v114, 176);
								v147 = fla((cx.fp as u64).wrapping_add(27904), 144);
								v148 = fla((cx.fp as u64).wrapping_add(32512), 144);
								i356ea481ed14bd15(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, v141, v144);
								v150 = fla((cx.fp as u64).wrapping_add(52224), 144);
								cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(52224), &v114, 144);
								cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(32512), &v114, 144);
								v154 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v155 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, splat(v154 as u32));
								v156 = fla((cx.fp as u64).wrapping_add(28040), 144);
								v157 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(28040)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
								v158 = v157;
								v159 = bic_r(v114, v158);
								v160 = bsl_r(v159, splat(1u32 as u32), splat(0u32 as u32));
								v163 = v160;
								break 'b25;
							} else {
								v163 = splat(v43 as u32);
								break 'b25;
							}
						}
						v165 = (words2(bsl_r(v136, splat(0u32 as u32), v163))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v165);
						if v61 {
							v168 = v84.wrapping_add(1u32);
							if v61 {
								if ((v168 < v46)) {
									v84 = v168;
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

/// `killed_above`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd4116f30af55aa2(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v18 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
			v19 = i064df1aabec4223f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v18, a3);
			v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
			v22 = and_r(v2, v21);
			v23 = bic_r(v2, v22);
			v24 = any(&v23);
			if v24 {
				(v32, v33, v34, v35) = (v23, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v22);
				'l6: loop {
					'b11: {
						v36 = any(&v32);
						if v36 {
							v44 = clt_r(v33, a1);
							v45 = and_r(v32, v44);
							v46 = any(&v45);
							if v46 {
								v52 = i60d365cd1f4104c2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v45, add64(a0, mul64(cat_w(v33, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64))), v18, a2, a3);
								v53 = v52;
								v54 = and_r(v45, v53);
								v55 = bsl_r(v54, splat(if true { u32::MAX } else { 0 }), v34);
								v56 = orr_r(v35, v54);
								v57 = bic_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v62 = bsl_r(v57, add_r(v33, splat(1u32 as u32)), v33);
									(v32, v33, v34, v35) = (v57, v62, v55, v56);
									continue 'l6;
								} else {
									(v38, v39) = (v56, v55);
									break 'b11;
								}
							} else {
								(v38, v39) = (v35, v34);
								break 'b11;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b11;
						}
					}
					v40 = bic_r(v23, v38);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
					v28 = v41;
					break 'b5;
				}
			} else {
				v28 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = ieb03f49cb17fb0e1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd42b971ee3f077f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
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
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd9bf412d6792e29(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v167: R<2>;
	let mut v170: R<4>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v210: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v218: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v22 = fla((cx.fp as u64).wrapping_add(9472), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v24 = fla((cx.fp as u64).wrapping_add(9480), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(9488), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v28 = fla((cx.fp as u64).wrapping_add(9496), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(9504), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(9512), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v34 = fla((cx.fp as u64).wrapping_add(9516), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v36 = i8e9ea459c9c177ed(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v37 = fla((cx.fp as u64).wrapping_add(11264), 4);
		v38 = i12e29afbdf160363(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2, a3, v37);
		v39 = add64(a1, splat64(16u64 as u64));
		v40 = lda_u64(v39, v2);
		v41 = add64(a1, splat64(56u64 as u64));
		v42 = lda_u32(v41, v2);
		v43 = add_r(v42, splat(1448u32 as u32));
		v48 = lda_u32(add64(v40, cat_w(add_r(v43, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v49 = ceq_r(v48, v38);
		v50 = lda_u64(v39, v2);
		v51 = lda_u32(v41, v2);
		v52 = add_r(v51, splat(936u32 as u32));
		v57 = lda_u64(add64(v50, cat_w(add_r(v52, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v58 = if98fb5378ce75d9d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v59 = ceq_r(v58, R([vdupq_n_u32(0); 2]));
		v60 = v59;
		v61 = and_r(v2, v60);
		v62 = any(&v61);
		if v62 {
			v64 = lda_u64(a1, v61);
			v65 = i43b229b72c6dd82a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v61, a0, a1, a2);
			v66 = if65833995c6fc834(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v61, v64, v65);
			v67 = bsl_r(v61, v66, v59);
			v70 = v67;
			break 'b3;
		} else {
			v70 = v59;
			break 'b3;
		}
	}
	'b6: {
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			{ let i = words2(iota(0)); stj_u32(v72, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v76 = v49;
			v77 = and_r(v72, v76);
			v78 = bic_r(v72, v76);
			v80 = lt64(v57, splat64(65536u64 as u64));
			v81 = bic_r(v77, v80);
			{ let i = words2(iota(0)); stj_u64(v72, bsl_w(v78, splat64(65536u64 as u64), bsl_w(v81, splat64(65536u64 as u64), v57)), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v72, orr_r(bsl_r(v78, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v88 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			{ let i = words2(iota(0)); stj_u64(v72, v88, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(14336), 48);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v72, 48);
			v94 = v72;
			break 'b6;
		} else {
			v94 = v14;
			break 'b6;
		}
	}
	v95 = bic_r(v2, v94);
	v96 = any(&v95);
	if v96 {
		'b11: {
			v98 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v99 = fla((cx.fp as u64).wrapping_add(12800), 4);
			v100 = ica0108308ccdf627(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v95, a0, a1, a2, v98, v99);
			v101 = ceq_r(v100, splat(4294967295u32 as u32));
			v102 = v101;
			v103 = and_r(v95, v102);
			v104 = any(&v103);
			if v104 {
				v107 = lda_u64(a1, v103);
				v108 = id57848db434f4ec2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v103, a0, a1, a2);
				v109 = i8e9ea459c9c177ed(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v103, a0, a1, a2);
				v110 = id363396362432541(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v103, v107, v108, v109);
				v112 = bsl_r(v103, cne_r(v110, splat(4294967295u32 as u32)), v101);
				v115 = v112;
				break 'b11;
			} else {
				v115 = v101;
				break 'b11;
			}
		}
		v116 = v115;
		v117 = and_r(v95, v116);
		v118 = fla((cx.fp as u64).wrapping_add(14336), 48);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v117, 48);
		v120 = orr_r(v94, v117);
		v121 = bic_r(v95, v120);
		v122 = any(&v121);
		if v122 {
			'b18: {
				v124 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v126 = cne_r(v124, splat(4294967295u32 as u32));
				v127 = and_r(v121, v126);
				v128 = bic_r(v121, v126);
				v129 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v130 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
				v131 = bsl_r(v128, v130, v129);
				v132 = fla((cx.fp as u64).wrapping_add(11520), 4);
				v133 = i0d0049896d3fd8f1(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v121, v36, v38, v132);
				{ let i = words2(iota(0)); stj_u32(v121, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v135 = i17c1611ffdb7ad6e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v121, a0, v131, splat64(0u64 as u64), splat(0u32 as u32));
				{ let i = words2(iota(0)); stj_u64(v121, v135, |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v137 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
				v139 = i9eb6a49e5c1304fd(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v121, a0, v131, v133, v137, add64(v22, splat64(32u64 as u64)));
				{ let i = words2(iota(0)); stj_u64(v121, v139, |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v141 = if98fb5378ce75d9d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v121, a0, a1, a2);
				v143 = ceq_r(v141, R([vdupq_n_u32(0); 2]));
				v144 = and_r(v121, v143);
				v145 = any(&v144);
				if v145 {
					'b19: {
						{ let i = words2(iota(0)); stj_u64(v144, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words2(iota(0)); stj_u32(v144, splat(5u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v150 = v49;
						v151 = and_r(v144, v150);
						v152 = any(&v151);
						if v152 {
							v160 = lt64(v57, splat64(65536u64 as u64));
							v161 = bic_r(v151, v160);
							{ let i = words2(iota(0)); stj_u64(v151, bsl_w(v161, splat64(65536u64 as u64), v57), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words2(iota(0)); stj_u32(v151, splat(7u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v167 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u32(v144, orr_r(v167, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v170 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v144, v170, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v144, 48);
					v173 = orr_r(v120, v144);
					v155 = v173;
					break 'b18;
				} else {
					v155 = v120;
					break 'b18;
				}
			}
			v156 = bic_r(v121, v155);
			v157 = any(&v156);
			if v157 {
				'b26: {
					v175 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v176 = fla((cx.fp as u64).wrapping_add(13568), 4);
					v177 = i74d4cae74c7d2449(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v156, a0, a1, a2, v131, v38, v175, v176);
					v178 = v49;
					v179 = bic_r(v156, v178);
					{ let i = words2(iota(0)); stj_u64(v156, bsl_w(v179, v177, v57), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v182 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13568)) as *const u32).add(4 * r))));
					{ let i = words2(iota(0)); stj_u32(v156, bsl_r(v179, v182, splat(7u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v187 = cne_r(v185, splat(0u32 as u32));
					v188 = and_r(v156, v187);
					v189 = any(&v188);
					if v189 {
						'b27: {
							v192 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v194 = lt64(splat64(65536u64 as u64), v192);
							v195 = and_r(v188, v194);
							v196 = any(&v195);
							if v196 {
								{ let i = words2(iota(0)); stj_u64(v195, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v210 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						{ let i = words2(iota(0)); stj_u32(v188, orr_r(v210, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v199 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v156, v199, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v201 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v203 = cne_r(v201, splat(0u32 as u32));
					v204 = bic_r(v156, v203);
					v205 = any(&v204);
					if v205 {
						v214 = i82cd0b6efdf9dc3b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v204, a0, a1, a2, a3, v177);
						v215 = bsl_w(v204, v214, splat64(18446744073709551615u64 as u64));
						v218 = v215;
						break 'b30;
					} else {
						v218 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v220 = ne64(v218, splat64(18446744073709551615u64 as u64));
					v221 = and_r(v156, v220);
					v222 = any(&v221);
					if v222 {
						{ let i = words2(iota(0)); stj_u64(v221, v218, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v156, 48);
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

/// `ix_less`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifdb1d1b1165030a3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v95: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v107: bool;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v149: R<2>;
	'b5: {
		v0 = k;
		v18 = (l64(a0)[first(&v0) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(20u64 as u64));
			v25 = lda_u32(v24, v0);
			v26 = bsl_r(v0, { let w0 = words2(a1); let w1 = words2(v25); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v27 = lda_u32(v24, v0);
			v28 = bsl_r(v0, { let w0 = words2(a2); let w1 = words2(v27); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v30 = cne_r(v26, v28);
			v31 = and_r(v0, v30);
			v32 = clt_r(v26, v28);
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = add64(a0, splat64(32u64 as u64));
					v41 = lda_u32(v40, v33);
					v43 = cge_r(v26, v41);
					v44 = and_r(v33, v43);
					v45 = any(&v44);
					if v45 {
						v49 = lda_u64(add64(a0, splat64(256u64 as u64)), v44);
						v50 = lda_u32(v40, v44);
						v52 = ifae950b6d9cc7755(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v49, sub_r(v26, v50));
						v53 = add64(a0, splat64(40u64 as u64));
						v54 = lda_u32(v24, v44);
						v56 = iddce9756a490d29d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words2(a1); let w1 = words2(v54); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v52);
						v57 = lda_u32(v24, v44);
						v59 = iddce9756a490d29d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words2(a2); let w1 = words2(v57); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v52);
						v61 = ne64(v56, v59);
						v62 = bic_r(v44, v61);
						v64 = and_r(lt64s(v56, v59), splat(1));
						v69 = bsl_r(v44, cne_r(bsl_r(v62, and_r(clt_r(a1, a2), splat(1)), v64), R([vdupq_n_u32(0); 2])), v32);
						v70 = orr_r(v31, v44);
						(v73, v74) = (v70, v69);
						break 'b8;
					} else {
						(v73, v74) = (v31, v32);
						break 'b8;
					}
				}
				v75 = bic_r(v33, v73);
				v76 = any(&v75);
				if v76 {
					'b14: {
						v79 = lda_u32(add64(a0, splat64(28u64 as u64)), v75);
						v81 = cge_r(v26, v79);
						v82 = and_r(v75, v81);
						v83 = any(&v82);
						if v83 {
							v87 = lda_u32(add64(a0, splat64(36u64 as u64)), v82);
							v89 = add_r(v87, mul_r(v26, splat(120u32 as u32)));
							v90 = add64(a0, splat64(8u64 as u64));
							v91 = lda_u64(v90, v82);
							v95 = lda_u32(add64(v91, cat_w(add_r(v89, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v82);
							(v103, v104, v105, v106) = (v82, splat(0u32 as u32), v74, v73);
							'l13: loop {
								'b21: {
									v107 = any(&v103);
									if v107 {
										v117 = clt_r(v104, v95);
										v118 = and_r(v103, v117);
										v119 = any(&v118);
										if v119 {
											v122 = lda_u64(v90, v118);
											v125 = add64(add64(v122, cat_w(v89, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
											v129 = lda_u16(add64(v125, cat_w(mul_r(splat(2u32 as u32), v104), R([vdupq_n_u32(0); 2]))), v118);
											v130 = v129;
											v131 = add64(a0, splat64(40u64 as u64));
											v132 = lda_u32(v24, v118);
											v134 = iddce9756a490d29d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words2(a1); let w1 = words2(v132); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v130);
											v135 = lda_u32(v24, v118);
											v137 = iddce9756a490d29d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words2(a2); let w1 = words2(v135); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v130);
											v139 = ne64(v134, v137);
											v140 = and_r(v118, v139);
											v142 = bsl_r(v140, lt64s(v134, v137), v105);
											v143 = orr_r(v106, v140);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v149 = bsl_r(v144, add_r(v104, splat(1u32 as u32)), v104);
												(v103, v104, v105, v106) = (v144, v149, v142, v143);
												continue 'l13;
											} else {
												(v109, v110) = (v143, v142);
												break 'b21;
											}
										} else {
											(v109, v110) = (v106, v105);
											break 'b21;
										}
									} else {
										(v109, v110) = (v106, v105);
										break 'b21;
									}
								}
								v111 = bic_r(v82, v109);
								v113 = bsl_r(v111, clt_r(a1, a2), v110);
								v114 = orr_r(v109, v111);
								(v98, v99) = (v114, v113);
								break 'b14;
							}
						} else {
							(v98, v99) = (v73, v74);
							break 'b14;
						}
					}
					v100 = bic_r(v75, v98);
					v101 = any(&v100);
					if v101 {
						v152 = lda_u64(a0, v100);
						v153 = add64(a0, splat64(16u64 as u64));
						v154 = lda_u32(v153, v100);
						v159 = lda_u64(add64(v152, cat_w(add_r(v154, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v100);
						v160 = lo::<2, 4>(v159);
						v161 = add64(a0, splat64(24u64 as u64));
						v162 = lda_u32(v161, v100);
						v163 = and_r(v160, v162);
						v164 = lda_u64(a0, v100);
						v165 = lda_u32(v153, v100);
						v170 = lda_u64(add64(v164, cat_w(add_r(v165, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v100);
						v171 = lo::<2, 4>(v170);
						v172 = lda_u32(v161, v100);
						v173 = and_r(v171, v172);
						v175 = cne_r(v163, v173);
						v176 = and_r(v100, v175);
						v178 = bsl_r(v176, clt_r(v163, v173), v99);
						v179 = orr_r(v98, v176);
						v180 = bic_r(v100, v179);
						v182 = bsl_r(v180, clt_r(a1, a2), v178);
						v38 = v182;
						break 'b5;
					} else {
						v38 = v99;
						break 'b5;
					}
				} else {
					v38 = v74;
					break 'b5;
				}
			} else {
				v38 = v32;
				break 'b5;
			}
		} else {
			v36 = i49437f23d98f9386(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `probe_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifdc856a08ea5b85a(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v12: R<2>;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v86: u64;
	let mut v94: R<4>;
	let mut v97: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: bool;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: i64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v139: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v141: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v142: R<2>;
	let mut v218: u32;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v223: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v175: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v230: bool;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v258: u64;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v232: u32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v274: R<2>;
	let mut v289: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v339: R<4>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<4>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v291: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v354: bool;
	let mut v314: bool;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v356: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v366: u32;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v383: bool;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: u32;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v392: u32;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v385: R<2>;
	let mut v457: R<4>;
	let mut v459: u64;
	let mut v463: R<4>;
	let mut v465: R<4>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v400: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: u64;
	let mut v414: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v482: R<4>;
	let mut v483: i64;
	let mut v484: R<4>;
	let mut v485: u64;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v418: R<2>;
	let mut v422: u32;
	let mut v423: u32;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v493: R<4>;
	let mut v497: R<4>;
	let mut v510: bool;
	let mut v501: R<4>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v512: R<2>;
	let mut v431: R<2>;
	let mut v528: u32;
	let mut v529: R<4>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: u32;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v545: bool;
	let mut v554: u32;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v547: R<2>;
	let mut v562: R<4>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v569: u64;
	let mut v576: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v580: R<2>;
	let mut v585: R<2>;
	let mut v601: u32;
	let mut v594: R<4>;
	let mut v587: R<4>;
	let mut v588: u32;
	let mut v595: R<4>;
	let mut v596: u32;
	let mut v597: R<4>;
	let mut v599: R<2>;
	let mut v617: R<2>;
	let mut v589: R<4>;
	let mut v590: i64;
	let mut v592: R<4>;
	let mut v607: u32;
	let mut v610: u32;
	v12 = k;
	v31 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v33, v34, v35) = (v12, splat(v31 as u32), splat(0u32 as u32));
	'l1: loop {
		v36 = any(&v33);
		if v36 {
			v39 = cne_r(v34, splat(4294967295u32 as u32));
			v40 = and_r(v33, v39);
			v41 = any(&v40);
			if v41 {
				v44 = fla((cx.fp as u64).wrapping_add(768), 80);
				v45 = fla((cx.fp as u64).wrapping_add(3328), 80);
				i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, a0, v34);
				v47 = fla((cx.fp as u64).wrapping_add(17920), 80);
				cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v40, 80);
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v40, 80);
				v50 = fla((cx.fp as u64).wrapping_add(816), 80);
				v51 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
				v52 = fla((cx.fp as u64).wrapping_add(812), 80);
				v53 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
				v54 = sub_r(v51, v53);
				v55 = fla((cx.fp as u64).wrapping_add(820), 80);
				v56 = ld_u32(((cx.fp as u64).wrapping_add(820)) as *const u8, iota(0), 80);
				v57 = bsl_r(v40, v56, v34);
				v58 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v40) & 7] as *const u8, (v58 as u64) as *mut u8, 80); }
				v61 = ceq_r(v54, splat(0u32 as u32));
				v62 = and_r(v40, v61);
				v63 = bic_r(v40, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v67 = fla((cx.fp as u64).wrapping_add(832), 80);
						v68 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v69 = v68;
						v70 = and_r(v63, v69);
						v71 = any(&v70);
						if v71 {
							'b13: {
								v74 = a0.wrapping_add(304u64);
								v75 = (((v74 as u64)) as *const u32).read_unaligned();
								if ((v75 != 0u32)) {
									v84 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
									v86 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v94 = lda_u64(add64(v84, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v86.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v70);
									v97 = v94;
									break 'b13;
								} else {
									v97 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v99 = eq64(v97, splat64(0u64 as u64));
							v100 = and_r(v70, v99);
							v102 = bsl_r(v100, add_r(v35, v54), v35);
							v103 = orr_r(v62, v100);
							v104 = bic_r(v70, v103);
							v105 = any(&v104);
							if v105 {
								v107 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v109 = lda_u32(add64(v107, splat64(632u64 as u64)), v104);
								v111 = v97;
								v118 = mul64(shr64(add64(add64(v111, mul64(splat64(4u64 as u64), add64(cat_w(v109, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v119 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v120 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v104, a0, 0u32);
								v133 = lda_u32(add64(v119, add64(v97, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v120 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v109)), R([vdupq_n_u32(0); 2])))), v104);
								(v136, v137, v138) = (v104, v133, v102);
								'l20: loop {
									'b28: {
										v139 = any(&v136);
										if v139 {
											v145 = cne_r(v137, splat(0u32 as u32));
											v146 = and_r(v136, v145);
											v147 = any(&v146);
											if v147 {
												'b35: {
													v150 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v152 = sub_r(add_r(v150, v137), splat(1u32 as u32));
													v153 = (((v74 as u64)) as *const u32).read_unaligned();
													v154 = ib5124dbd27946201(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v146, splat64(a0 as u64), v44, v152, splat(v153 as u32));
													v155 = ceq_r(v154, splat((0i64 as i32) as u32));
													v156 = v155;
													v157 = and_r(v146, v156);
													v158 = any(&v157);
													if v158 {
														v161 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
														v164 = id07d7bfcd787ad74(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v157, splat64(a0 as u64), v44, sub_r(add_r(v161, v137), splat(1u32 as u32)));
														v166 = bsl_r(v157, ceq_r(v164, R([vdupq_n_u32(0); 2])), v155);
														v169 = v166;
														break 'b35;
													} else {
														v169 = v155;
														break 'b35;
													}
												}
												v170 = v169;
												v171 = and_r(v146, v170);
												v173 = bsl_r(v171, add_r(v138, splat(1u32 as u32)), v138);
												if v147 {
													v175 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
													v182 = lda_u32(add64(v175, add64(v118, cat_w(mul_r(splat(4u32 as u32), sub_r(v137, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v146);
													v183 = bsl_r(v146, v182, v137);
													(v136, v137, v138) = (v146, v183, v173);
													continue 'l20;
												} else {
													v141 = v173;
													break 'b28;
												}
											} else {
												v141 = v138;
												break 'b28;
											}
										} else {
											v141 = v138;
											break 'b28;
										}
									}
									v142 = orr_r(v103, v104);
									(v79, v80) = (v142, v141);
									break 'b12;
								}
							} else {
								(v79, v80) = (v103, v102);
								break 'b12;
							}
						} else {
							(v79, v80) = (v62, v35);
							break 'b12;
						}
					}
					v81 = bic_r(v63, v79);
					v82 = any(&v81);
					if v82 {
						'b21: {
							v186 = a0.wrapping_add(304u64);
							v187 = (((v186 as u64)) as *const u32).read_unaligned();
							v188 = (v187 != 0u32);
							if v188 {
								v191 = i3a230c8023ae381f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v81, a0, v34);
								v193 = bsl_r(v81, ceq_r(v191, R([vdupq_n_u32(0); 2])), splat(if v188 { u32::MAX } else { 0 }));
								v196 = v193;
								break 'b21;
							} else {
								v196 = splat(if v188 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v197 = v196;
						v198 = and_r(v81, v197);
						v199 = orr_r(v79, v198);
						v200 = bic_r(v81, v199);
						v201 = any(&v200);
						if v201 {
							v203 = i771b6599ea410188(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v200, splat64(a0 as u64), v44);
							v204 = v203;
							v205 = and_r(v200, v204);
							v206 = a0.wrapping_add(332u64);
							v207 = (((base_on(&v205, (v206 as u64)) as u64)) as *const u32).read_unaligned();
							v208 = a0.wrapping_add(328u64);
							v209 = (((base_on(&v205, (v208 as u64)) as u64)) as *const u32).read_unaligned();
							v212 = bsl_r(v205, add_r(v80, splat(v207.wrapping_sub(v209) as u32)), v80);
							v213 = orr_r(v199, v205);
							v214 = bic_r(v200, v213);
							v215 = any(&v214);
							if v215 {
								v218 = (((v186 as u64)) as *const u32).read_unaligned();
								if ((v218 == 0u32)) {
									v223 = bsl_r(v214, add_r(v212, v54), v212);
									(v33, v34, v35) = (v40, v57, v223);
									continue 'l1;
								} else {
									if v215 {
										(v228, v229) = (v214, splat(0u32 as u32));
										'l40: loop {
											'b45: {
												v230 = any(&v228);
												if v230 {
													'b46: {
														v238 = (((v186 as u64)) as *const u32).read_unaligned();
														v239 = clt_r(v229, splat(v238 as u32));
														v240 = v239;
														v241 = and_r(v228, v240);
														v242 = fla((cx.fp as u64).wrapping_add(824), 80);
														v243 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 80);
														v245 = and_r(v239, clt_r(v229, v243));
														v246 = v245;
														v247 = and_r(v228, v246);
														v248 = any(&v247);
														if v248 {
															v251 = fla((cx.fp as u64).wrapping_add(792), 80);
															v252 = ld_u64(((cx.fp as u64).wrapping_add(792)) as *const u8, iota(0), 80);
															v255 = lda_u8(add64(v252, cat_w(v229, R([vdupq_n_u32(0); 2]))), v247);
															v256 = v255;
															v258 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v265 = bsl_r(v247, ceq_r(v256, and_r((lo::<2, 4>(shrv64(splat64(v258 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v229), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v245);
															v268 = v265;
															break 'b46;
														} else {
															v268 = v245;
															break 'b46;
														}
													}
													v269 = v268;
													v270 = and_r(v228, v269);
													v271 = any(&v270);
													if v271 {
														v274 = bsl_r(v270, add_r(v229, splat(1u32 as u32)), v229);
														(v228, v229) = (v270, v274);
														continue 'l40;
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											'b52: {
												v232 = (((v186 as u64)) as *const u32).read_unaligned();
												v234 = ceq_r(v229, splat(v232 as u32));
												v235 = and_r(v214, v234);
												v236 = any(&v235);
												if v236 {
													v277 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v278 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
													(v286, v287, v288) = (v235, v277, v278);
													'l51: loop {
														'b59: {
															v289 = any(&v286);
															if v289 {
																v294 = clt_r(v287, v288);
																v295 = and_r(v286, v294);
																v296 = any(&v295);
																if v296 {
																	v300 = R(core::array::from_fn(|r| vshlq_u32(add_r(v287, v288).0[r], vdupq_n_s32(-1))));
																	v301 = ib5124dbd27946201(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v295, splat64(a0 as u64), v44, v300, v229);
																	v303 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v304 = and_r(v295, v303);
																	v305 = bic_r(v295, v303);
																	v307 = bsl_r(v304, add_r(v300, splat(1u32 as u32)), v287);
																	v308 = bsl_r(v305, v300, v288);
																	(v286, v287, v288) = (v295, v307, v308);
																	continue 'l51;
																} else {
																	break 'b59;
																}
															} else {
																break 'b59;
															}
														}
														v291 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
														(v311, v312, v313) = (v235, v287, v291);
														'l61: loop {
															'b71: {
																v314 = any(&v311);
																if v314 {
																	v322 = clt_r(v312, v313);
																	v323 = and_r(v311, v322);
																	v324 = any(&v323);
																	if v324 {
																		v328 = R(core::array::from_fn(|r| vshlq_u32(add_r(v312, v313).0[r], vdupq_n_s32(-1))));
																		v329 = ib5124dbd27946201(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v323, splat64(a0 as u64), v44, v328, v229);
																		v331 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v329.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v332 = and_r(v323, v331);
																		v333 = bic_r(v323, v331);
																		v335 = bsl_r(v332, add_r(v328, splat(1u32 as u32)), v312);
																		v336 = bsl_r(v333, v328, v313);
																		(v311, v312, v313) = (v323, v335, v336);
																		continue 'l61;
																	} else {
																		break 'b71;
																	}
																} else {
																	break 'b71;
																}
															}
															v318 = bsl_r(v235, add_r(v212, sub_r(v312, v287)), v212);
															v319 = orr_r(v213, v235);
															(v281, v282) = (v319, v318);
															break 'b52;
														}
													}
												} else {
													(v281, v282) = (v213, v212);
													break 'b52;
												}
											}
											v283 = bic_r(v214, v281);
											v284 = any(&v283);
											if v284 {
												v339 = fla((cx.fp as u64).wrapping_add(9216), 80);
												cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
												v341 = fla((cx.fp as u64).wrapping_add(9280), 80);
												v342 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
												v343 = v342;
												v344 = bic_r(v283, v343);
												v345 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v347 = lda_u32(add64(v345, splat64(36u64 as u64)), v344);
												v348 = bsl_r(v344, v347, splat(0u32 as u32));
												(v351, v352, v353) = (v283, splat(0u32 as u32), splat(4294967295u32 as u32));
												'l60: loop {
													'b68: {
														v354 = any(&v351);
														if v354 {
															v358 = clt_r(v352, v348);
															v361 = and_r(v358, ceq_r(v353, splat(4294967295u32 as u32)));
															v362 = and_r(v351, v361);
															v363 = any(&v362);
															if v363 {
																v366 = (words2(v352)[first(&v362) & 7] as u32);
																v367 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v362, v44, v366);
																v369 = lda_u32(add64(v367, splat64(4u64 as u64)), v362);
																v370 = ceq_r(v369, splat(2u32 as u32));
																v371 = v370;
																v372 = and_r(v362, v371);
																v374 = lda_u32(add64(v367, splat64(0u64 as u64)), v372);
																v375 = (((base_on(&v372, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																v377 = and_r(v370, cge_r(v374, splat(v375 as u32)));
																(v380, v381, v382) = (v362, splat(0u32 as u32), v377);
																'l72: loop {
																	'b81: {
																		v383 = any(&v380);
																		if v383 {
																			v392 = (((v186 as u64)) as *const u32).read_unaligned();
																			v395 = and_r(clt_r(v381, splat(v392 as u32)), v382);
																			v396 = and_r(v380, v395);
																			v397 = any(&v396);
																			if v397 {
																				v400 = add64(v367, splat64(8u64 as u64));
																				v404 = lda_u16(add64(v400, cat_w(mul_r(splat(2u32 as u32), v381), R([vdupq_n_u32(0); 2]))), v396);
																				v405 = v404;
																				v407 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v414 = bsl_r(v396, ceq_r(v405, and_r((lo::<2, 4>(shrv64(splat64(v407 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v381), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v382);
																				if v397 {
																					v418 = bsl_r(v396, add_r(v381, splat(1u32 as u32)), v381);
																					(v380, v381, v382) = (v396, v418, v414);
																					continue 'l72;
																				} else {
																					v385 = v414;
																					break 'b81;
																				}
																			} else {
																				v385 = v382;
																				break 'b81;
																			}
																		} else {
																			v385 = v382;
																			break 'b81;
																		}
																	}
																	'b92: {
																		v387 = ceq_r(v385, R([vdupq_n_u32(0); 2]));
																		v388 = and_r(v362, v387);
																		v389 = bic_r(v362, v388);
																		v390 = any(&v389);
																		if v390 {
																			idc4f5c10970755b4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v389, splat64(a0 as u64), v367);
																			v422 = (((v206 as u64)) as *const u32).read_unaligned();
																			v423 = (((v208 as u64)) as *const u32).read_unaligned();
																			v425 = bsl_r(v389, splat(v422.wrapping_sub(v423) as u32), v353);
																			v428 = v425;
																			break 'b92;
																		} else {
																			v428 = v353;
																			break 'b92;
																		}
																	}
																	if v363 {
																		v431 = bsl_r(v362, add_r(v352, splat(1u32 as u32)), v352);
																		(v351, v352, v353) = (v362, v431, v428);
																		continue 'l60;
																	} else {
																		v356 = v428;
																		break 'b68;
																	}
																}
															} else {
																v356 = v353;
																break 'b68;
															}
														} else {
															v356 = v353;
															break 'b68;
														}
													}
													if v284 {
														'b84: {
															v434 = ceq_r(v356, splat(4294967295u32 as u32));
															v435 = v434;
															v436 = and_r(v283, v435);
															v437 = (((base_on(&v436, (v186 as u64)) as u64)) as *const u32).read_unaligned();
															v439 = and_r(v434, splat(if ((v437 == 1u32)) { u32::MAX } else { 0 }));
															v440 = v439;
															v441 = and_r(v283, v440);
															v442 = fla((cx.fp as u64).wrapping_add(800), 80);
															v443 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
															v445 = and_r(v439, ne64(v443, splat64(0u64 as u64)));
															v446 = v445;
															v447 = and_r(v283, v446);
															v448 = fla((cx.fp as u64).wrapping_add(808), 80);
															v449 = ld_u32(((cx.fp as u64).wrapping_add(808)) as *const u8, iota(0), 80);
															v452 = and_r(v445, cne_r(v449, splat(2u32 as u32)));
															v453 = and_r(v283, v452);
															v454 = any(&v453);
															if v454 {
																v457 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																v459 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v463 = icc7541328887f151(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v453, v457, splat(((((v459.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v465 = v463;
																v467 = ne64(v465, splat64(0u64 as u64));
																v468 = and_r(v453, v467);
																v469 = any(&v468);
																if v469 {
																	'b93: {
																		v482 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v483 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, a0, 0u32);
																		v484 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v485 = (l64(v465)[first(&v468) & 7] as u64);
																		v487 = eq64(v465, splat64(v485 as u64));
																		v488 = bic_r(v468, v487);
																		v489 = any(&v488);
																		if v489 {
																			i398580042e012710(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v465, splat64(v483 as u64));
																			v493 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		} else {
																			ie55896b3758c9146(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v485, splat64(v483 as u64));
																			v497 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v468, 8);
																	v501 = fla((cx.fp as u64).wrapping_add(7172), 8);
																	v502 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																	v503 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																	v505 = bsl_r(v468, sub_r(v502, v503), v356);
																	v472 = v505;
																	break 'b84;
																} else {
																	v472 = v356;
																	break 'b84;
																}
															} else {
																v472 = v356;
																break 'b84;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
														v474 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v475 = v474;
														v476 = bic_r(v283, v475);
														v477 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v479 = lda_u32(add64(v477, splat64(36u64 as u64)), v476);
														v480 = bsl_r(v476, v479, splat(0u32 as u32));
														(v507, v508, v509) = (v283, splat(0u32 as u32), v472);
														'l91: loop {
															'b100: {
																v510 = any(&v507);
																if v510 {
																	v520 = clt_r(v508, v480);
																	v523 = and_r(v520, ceq_r(v509, splat(4294967295u32 as u32)));
																	v524 = and_r(v507, v523);
																	v525 = any(&v524);
																	if v525 {
																		v528 = (words2(v508)[first(&v524) & 7] as u32);
																		v529 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v524, v44, v528);
																		v531 = lda_u32(add64(v529, splat64(4u64 as u64)), v524);
																		v532 = ceq_r(v531, splat(0u32 as u32));
																		v533 = v532;
																		v534 = and_r(v524, v533);
																		v536 = lda_u32(add64(v529, splat64(0u64 as u64)), v534);
																		v537 = (((base_on(&v534, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																		v539 = and_r(v532, ceq_r(v536, splat(v537 as u32)));
																		(v542, v543, v544) = (v524, splat(0u32 as u32), v539);
																		'l101: loop {
																			'b106: {
																				v545 = any(&v542);
																				if v545 {
																					v554 = (((v186 as u64)) as *const u32).read_unaligned();
																					v557 = and_r(clt_r(v543, splat(v554 as u32)), v544);
																					v558 = and_r(v542, v557);
																					v559 = any(&v558);
																					if v559 {
																						v562 = add64(v529, splat64(8u64 as u64));
																						v566 = lda_u16(add64(v562, cat_w(mul_r(splat(2u32 as u32), v543), R([vdupq_n_u32(0); 2]))), v558);
																						v567 = v566;
																						v569 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v576 = bsl_r(v558, ceq_r(v567, and_r((lo::<2, 4>(shrv64(splat64(v569 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v543), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v544);
																						if v559 {
																							v580 = bsl_r(v558, add_r(v543, splat(1u32 as u32)), v543);
																							(v542, v543, v544) = (v558, v580, v576);
																							continue 'l101;
																						} else {
																							v547 = v576;
																							break 'b106;
																						}
																					} else {
																						v547 = v544;
																						break 'b106;
																					}
																				} else {
																					v547 = v544;
																					break 'b106;
																				}
																			}
																			'b113: {
																				v549 = ceq_r(v547, R([vdupq_n_u32(0); 2]));
																				v550 = and_r(v524, v549);
																				v551 = bic_r(v524, v550);
																				v552 = any(&v551);
																				if v552 {
																					'b116: {
																						if v552 {
																							v601 = (((v186 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v601)) {
																								(v587, v588) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l119: loop {
																									v589 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																									v590 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, a0, v588);
																									v592 = i5a7d6956e4d7ee6c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v589, 0u32, v587, splat64(((v590 as u64)) as u64));
																									if v552 {
																										v607 = v588.wrapping_add(1u32);
																										if v552 {
																											v610 = (((v186 as u64)) as *const u32).read_unaligned();
																											if ((v607 < v610)) {
																												(v587, v588) = (v592, v607);
																												continue 'l119;
																											} else {
																												v594 = v592;
																												break 'b116;
																											}
																										} else {
																											v594 = v592;
																											break 'b116;
																										}
																									} else {
																										v594 = v592;
																										break 'b116;
																									}
																								}
																							} else {
																								v594 = splat64(2611923443488327891u64 as u64);
																								break 'b116;
																							}
																						} else {
																							v594 = splat64(2611923443488327891u64 as u64);
																							break 'b116;
																						}
																					}
																					v595 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																					v596 = (words2(v508)[first(&v551) & 7] as u32);
																					v597 = id76d4e68c49b1dbd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v595, 0u32, v596, v594);
																					v599 = bsl_r(v551, (lo::<2, 4>(v597)), v509);
																					v585 = v599;
																					break 'b113;
																				} else {
																					v585 = v509;
																					break 'b113;
																				}
																			}
																			if v525 {
																				v617 = bsl_r(v524, add_r(v508, splat(1u32 as u32)), v508);
																				(v507, v508, v509) = (v524, v617, v585);
																				continue 'l91;
																			} else {
																				v512 = v585;
																				break 'b100;
																			}
																		}
																	} else {
																		v512 = v509;
																		break 'b100;
																	}
																} else {
																	v512 = v509;
																	break 'b100;
																}
															}
															v514 = ceq_r(v512, splat(4294967295u32 as u32));
															v515 = bic_r(v283, v514);
															v518 = bsl_r(v283, add_r(v282, bsl_r(v515, v512, v54)), v282);
															(v33, v34, v35) = (v40, v57, v518);
															continue 'l1;
														}
													} else {
														(v33, v34, v35) = (v40, v57, v282);
														continue 'l1;
													}
												}
											} else {
												(v33, v34, v35) = (v40, v57, v282);
												continue 'l1;
											}
										}
									} else {
										(v33, v34, v35) = (v40, v57, v212);
										continue 'l1;
									}
								}
							} else {
								(v33, v34, v35) = (v40, v57, v212);
								continue 'l1;
							}
						} else {
							(v33, v34, v35) = (v40, v57, v80);
							continue 'l1;
						}
					} else {
						(v33, v34, v35) = (v40, v57, v80);
						continue 'l1;
					}
				} else {
					(v33, v34, v35) = (v40, v57, v35);
					continue 'l1;
				}
			} else {
				return v35;
			}
		} else {
			return v35;
		}
	}
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife0a62c1d4be3cfc(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v14: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, a1, splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					v23 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v24 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v19, a0, v9);
					v26 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v19, 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v19, 80);
					v29 = fla((cx.fp as u64).wrapping_add(6444), 80);
					v30 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
					v32 = cge_r(a2, v30);
					v33 = and_r(v19, v32);
					v34 = fla((cx.fp as u64).wrapping_add(6448), 80);
					v35 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
					v37 = clt_r(a2, v35);
					v38 = bic_r(v33, v37);
					v40 = bsl_r(v33, bsl_r(v38, splat(4294967295u32 as u32), v9), v10);
					v41 = orr_r(v11, v33);
					v42 = bic_r(v19, v41);
					v43 = fla((cx.fp as u64).wrapping_add(6452), 80);
					v44 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
					v45 = bsl_r(v42, v44, v9);
					(v8, v9, v10, v11) = (v42, v45, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife290dc6785afce4(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `ch_step_arg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife2feff13977afd4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v41: R<4>;
	let mut v45: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: i64;
	let mut v38: R<2>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b5: {
		v1 = k;
		v12 = i8dc007ce86ae0a28(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a4);
		v13 = i1bd099cff931d372(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a4);
		v14 = add_r(a5, splat(1u32 as u32));
		v15 = i9c0f73c37664dc86(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v12, v13);
		v16 = ceq_r(v14, v15);
		v17 = v16;
		v18 = and_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u32(add64(a0, splat64(180u64 as u64)), v18);
				v23 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v18, a0, v22, a4);
				v24 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v25 = (l64(a0)[first(&v18) & 7] as u64);
				v27 = eq64(a0, splat64(v25 as u64));
				v28 = bic_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v18, a0, v23);
					v41 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v18, 80);
					break 'b6;
				} else {
					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v18, v25, v23);
					v45 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v18, 80);
					break 'b6;
				}
			}
			v48 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v18, v24, a4, splat(4u32 as u32));
			v50 = lda_u32(add64(a1, splat64(440u64 as u64)), v18);
			v53 = bsl_r(v18, eq64(v48, cat_w(v50, R([vdupq_n_u32(0); 2]))), v16);
			v32 = v53;
			break 'b5;
		} else {
			v32 = v16;
			break 'b5;
		}
	}
	v33 = v32;
	v34 = bic_r(v1, v33);
	v35 = ((-1i64 as i32) as i64);
	v38 = if380f7585c969546(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v12, v13, bsl_w(v34, cat_w(a5, R([vdupq_n_u32(0); 2])), splat64(v35 as u64)));
	return v38;
}

