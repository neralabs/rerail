//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8545e7021aae35e2(cx: Cx) {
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
	iddebb98a5427d870(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8588b37053030a5a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v22: R<2>;
	let mut v43: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, splat(a2 as u32));
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, splat(a2 as u32));
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `k0_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i85b203b3ecd09b79(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v114: R<2>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(36u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 36);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v56 = fla((cx.fp as u64).wrapping_add(3360), 36);
				{ let i = words2(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3360)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v59 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 36);
				v60 = add64(a0, splat64(72u64 as u64));
				v62 = add64(v60, splat64(v29.wrapping_mul(8u64) as u64));
				v63 = lda_u64(v62, v36);
				v64 = lda_u32(v31, v36);
				i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v63, v64, splat(0u32 as u32), a2);
				v66 = lda_u64(v62, v36);
				v67 = lda_u32(v31, v36);
				i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v66, v67, splat(1u32 as u32), a3);
				v70 = cgt_r(v59, splat(2u32 as u32));
				v71 = and_r(v36, v70);
				v72 = any(&v71);
				if v72 {
					v80 = lda_u64(v62, v71);
					v81 = lda_u32(v31, v71);
					i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, v80, v81, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v86 = cgt_r(v59, splat(3u32 as u32));
				v87 = and_r(v36, v86);
				v88 = any(&v87);
				if v88 {
					v90 = lda_u64(v62, v87);
					v91 = lda_u32(v31, v87);
					i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v90, v91, splat(3u32 as u32), a5);
					v93 = lda_u64(v62, v87);
					v94 = lda_u32(v31, v87);
					i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v93, v94, splat(4u32 as u32), a6);
					v96 = lda_u64(v62, v87);
					v97 = lda_u32(v31, v87);
					i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v96, v97, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v101 = lda_u64(v62, v36);
			v102 = lda_u32(v31, v36);
			v104 = lda_u32(add64(a0, splat64(148u64 as u64)), v36);
			v106 = lda_u64(add64(v101, splat64(600u64 as u64)), v36);
			sta_u32(add64(v101, add64(v106, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 2])))), v36, v104);
			i194cbf3e66a2fbce(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v101, v102, v104);
			v114 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v114, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v75 = add64(a0, splat64(v30 as u64));
	v76 = lda_u32(v75, v1);
	sta_u32(v75, v1, add_r(v76, splat(1u32 as u32)));
	return ;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8675f056b8b970e9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86815df7f34e366d(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v37: R<4>;
	let mut v39: bool;
	let mut v41: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			'b6: {
				v16 = i6d7f91bd425486b5(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
				v18 = lo::<2, 4>(v16);
				v19 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, splat(a2 as u32), v18);
				v20 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v21 = (l64(a1)[first(&v1) & 7] as u64);
				v23 = eq64(a1, splat64(v21 as u64));
				v24 = bic_r(v1, v23);
				v25 = any(&v24);
				if v25 {
					ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
					v30 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				} else {
					i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v21, v19);
					v34 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				}
			}
			v37 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, splat(a5 as u32));
			iee9a6aae29b55c79(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v37, 1u64);
			v39 = any(&v1);
			if v39 {
				v41 = v14.wrapping_add(1u32);
				if v39 {
					if ((v41 < a7)) {
						v14 = v41;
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

/// `wv_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86f5e56711304012(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = if67b5bc49c732c41(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i04849021f6ae036f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = (((v10 as u64)) as *const u64).read_unaligned();
						v48 = (((v10 as u64)) as *const u64).read_unaligned();
						v49 = i2771c92429ec0ecb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v47, v12, v48, v17);
						v50 = (((v10 as u64)) as *const u64).read_unaligned();
						v51 = (((v10 as u64)) as *const u64).read_unaligned();
						v52 = i2771c92429ec0ecb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v50, v12, v51, a1);
						v54 = clt_r(v49, v52);
						v55 = bic_r(v34, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v49);
						(v16, v17, v18, v19) = (v34, v56, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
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

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i87078357a552cef5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v26: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: u32;
	'b4: {
		v1 = k;
		v10 = i0fa77283a09b995e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
		v12 = (v10.wrapping_shr(32u64 as u32) as u32);
		v13 = (v10 as u32);
		v14 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
		v15 = (v14 as u32);
		if ((1u32 <= v13)) {
			(v18, v19) = (1u32, splat(v15 as u32));
			'l3: loop {
				v22 = i0b9201c704cdb154(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, v12, v18, 1u32, 2u32, a3.wrapping_sub(v13).wrapping_add(v18));
				v23 = add_r(v19, v22);
				v24 = any(&v1);
				if v24 {
					v30 = v18.wrapping_add(1u32);
					if v24 {
						if ((v30 <= v13)) {
							(v18, v19) = (v30, v23);
							continue 'l3;
						} else {
							v26 = v23;
							break 'b4;
						}
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = splat(v15 as u32);
			break 'b4;
		}
	}
	return v26;
}

/// `own_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i87125214237ce6bb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v15);
			v29 = i8a3057969e2d9b17(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i87b852765ea5d421(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v16, v35, add_r(v37, splat(40u32 as u32)), a1, a2);
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `wv_rfits`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8715f7e0dc0b896d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v28: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v48 = cat_w(v46, R([vdupq_n_u32(0); 2]));
						v50 = lda_u32(add64(v47, v48), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a2, a3, splat(v21 as u32));
							v59 = lda_u64(v31, v53);
							v63 = lda_u32(add64(v59, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
							v66 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v58, v66);
							v69 = and_r(v53, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v22);
							v71 = orr_r(v23, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v54);
						if v76 {
							'b15: {
								v78 = lda_u64(v31, v54);
								v80 = lda_u32(add64(v78, v48), v54);
								v81 = ceq_r(v80, splat(2u32 as u32));
								v83 = orr_r(v81, ceq_r(v80, splat(4u32 as u32)));
								v85 = orr_r(v83, ceq_r(v80, splat(5u32 as u32)));
								v86 = v85;
								v87 = and_r(v54, v86);
								v88 = any(&v87);
								if v88 {
									v96 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a2, a3, splat(v21 as u32));
									v97 = i4d358d9ef767dda4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a0, v46);
									v99 = bsl_r(v87, ne64(v96, v97), v85);
									v102 = v99;
									break 'b15;
								} else {
									v102 = v85;
									break 'b15;
								}
							}
							v103 = v102;
							v104 = and_r(v54, v103);
							v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v74);
							v106 = orr_r(v75, v104);
							(v91, v92) = (v106, v105);
							break 'b14;
						} else {
							(v91, v92) = (v75, v74);
							break 'b14;
						}
					}
					v93 = bic_r(v39, v91);
					v94 = any(&v93);
					if v94 {
						v108 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v93, v108, v92, v91);
						continue 'l1;
					} else {
						(v26, v27) = (v91, v92);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i872cd4a7aaa62473(cx: Cx) {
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
	i34f40782796a5b4a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `semi_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8737e2da8b68a27a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<2>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<2>;
	let mut v21: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: bool;
	let mut v69: bool;
	let mut v72: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v73: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: i32;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v170: bool;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v188: u32;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v174: u32;
	let mut v175: u32;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v163: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v227: u64;
	let mut v207: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v232: u32;
	let mut v233: R<4>;
	let mut v235: u32;
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v224: R<2>;
	let mut v243: u64;
	let mut v255: bool;
	let mut v215: u32;
	let mut v217: u32;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v245: u32;
	let mut v248: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v393: R<2>;
	let mut v394: u32;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v398: bool;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v400: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v411: R<4>;
	let mut v413: R<4>;
	let mut v415: u32;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: u32;
	let mut v423: bool;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v402: u32;
	let mut v403: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v443: u32;
	let mut v445: u32;
	let mut v446: R<4>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v296: R<4>;
	let mut v299: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v453: R<2>;
	let mut v454: R<4>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v347: u64;
	let mut v348: u32;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v472: R<4>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v321: u32;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: u64;
	let mut v339: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v369: R<4>;
	let mut v371: R<4>;
	let mut v373: R<4>;
	let mut v375: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v493: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v329: R<4>;
	let mut v331: R<4>;
	let mut v381: R<4>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<4>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v354: u32;
	let mut v390: u32;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v515: u64;
	let mut v516: R<2>;
	let mut v357: u32;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v531: u32;
	let mut v533: u32;
	let mut v534: R<4>;
	let mut v553: u64;
	let mut v538: R<4>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<4>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v561: u32;
	'b5: {
		v3 = k;
		v21 = 0u32;
		v29 = 0i32;
		v35 = (cx.fp as u64).wrapping_add(7936);
		v36 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v38 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v41 = (cx.fp as u64).wrapping_add(19204);
		v43 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v43 as u32)));
		v46 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v48 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		core::ptr::copy((v48 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v46 as u64) as *const u8, (v62 as u64) as *mut u8, 8);
		core::ptr::copy((v62 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
		v65 = (cx.fp as u64).wrapping_add(7940);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		v67 = (v66 != 4294967295u32);
		if v67 {
			v69 = (!a2);
			if v69 {
				v72 = v69;
				break 'b5;
			} else {
				v76 = (cx.fp as u64).wrapping_add(8452);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 4294967295u32);
				v72 = v78;
				break 'b5;
			}
		} else {
			v72 = v67;
			break 'b5;
		}
	}
	'b8: {
		v73 = (a5 != 0u64);
		if v73 {
			v80 = (cx.fp as u64).wrapping_add(8452);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 4294967295u32);
			v85 = v82;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	'b11: {
		v86 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v87 = fla((cx.fp as u64).wrapping_add(10240), 24);
		i0ed6d5c8968b1b5d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, splat64(a0 as u64), v35);
		v89 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v93 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 24);
		v95 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(10240).wrapping_add(20u64)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
		v96 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v97 = fla((cx.fp as u64).wrapping_add(11776), 24);
		i0ed6d5c8968b1b5d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, splat64(a0 as u64), v51);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		v102 = ld_u32(((cx.fp as u64).wrapping_add(11776).wrapping_add(16u64)) as *const u8, iota(0), 24);
		if v72 {
			v106 = v93;
			break 'b11;
		} else {
			v106 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v85 {
				v110 = splat(if v85 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v72 {
					v117 = ceq_r(v95, R([vdupq_n_u32(0); 2]));
					v110 = v117;
					break 'b16;
				} else {
					v110 = splat(if v72 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v110 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v111 = v110;
		v112 = bic_r(v3, v111);
		v113 = bsl_r(v112, splat(0u32 as u32), v102);
		if v72 {
			v122 = a2;
			break 'b21;
		} else {
			v122 = v72;
			break 'b21;
		}
	}
	'b24: {
		if v122 {
			v124 = ceq_r(v95, R([vdupq_n_u32(0); 2]));
			v127 = v124;
			break 'b24;
		} else {
			v127 = splat(if v122 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v129 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v130 = (v129 as u32);
	(v132, v133, v134) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v135 = any(&v132);
			if v135 {
				v138 = clt_r(v133, v106);
				v139 = and_r(v132, v138);
				v140 = any(&v139);
				if v140 {
					'b35: {
						v143 = i4d14fa12b15ac748(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v139, splat64(a0 as u64), v86, v133);
						v144 = cne_r(v143, splat(4294967295u32 as u32));
						v145 = v144;
						v146 = and_r(v139, v145);
						v147 = any(&v146);
						if v147 {
							v150 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v151 = i0bb86e259ccc8896(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v146, splat64(a0 as u64), a1, a2, v143, v150);
							v153 = bsl_r(v146, cne_r(v151, splat((0i64 as i32) as u32)), v144);
							v156 = v153;
							break 'b35;
						} else {
							v156 = v144;
							break 'b35;
						}
					}
					v157 = v156;
					v158 = bic_r(v139, v157);
					v161 = bsl_r(v139, add_r(v134, bsl_r(v158, splat(0u32 as u32), splat(1u32 as u32))), v134);
					if v140 {
						v163 = add_r(v133, splat(a7 as u32));
						(v132, v133, v134) = (v139, v163, v161);
						continue 'l25;
					} else {
						(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v161);
						break 'b30;
					}
				} else {
					(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
					break 'b30;
				}
			} else {
				(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v170 = any(&v166);
				if v170 {
					v182 = clt_r(v167, v113);
					v183 = and_r(v166, v182);
					v184 = any(&v183);
					if v184 {
						'b47: {
							v188 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v189 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v190 = if8dcd8787213b68b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v183, splat64(a0 as u64), v96, splat64(v51 as u64), v188, v167, v189);
							v194 = ceq_r(v190, splat((0i64 as i32) as u32));
							v195 = and_r(v183, v194);
							v196 = bic_r(v183, v195);
							v197 = any(&v196);
							if v197 {
								'b51: {
									if v85 {
										v207 = 1u32;
										break 'b51;
									} else {
										v207 = 0u32;
										break 'b51;
									}
								}
								v209 = bsl_r(v196, add_r(v168, splat(v207 as u32)), v168);
								v210 = v127;
								v211 = and_r(v196, v210);
								v212 = any(&v211);
								if v212 {
									v215 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v217 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v218 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v219 = i2bb8733da26237c8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v211, a0, v35, v215, v217, v218, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v130);
									v221 = bsl_r(v211, add_r(v169, v219), v169);
									(v202, v203) = (v209, v221);
									break 'b47;
								} else {
									(v202, v203) = (v209, v169);
									break 'b47;
								}
							} else {
								(v202, v203) = (v168, v169);
								break 'b47;
							}
						}
						if v184 {
							v224 = add_r(v167, splat(a7 as u32));
							(v166, v167, v168, v169) = (v183, v224, v202, v203);
							continue 'l30;
						} else {
							(v172, v173) = (v203, v202);
							break 'b38;
						}
					} else {
						(v172, v173) = (v169, v168);
						break 'b38;
					}
				} else {
					(v172, v173) = (v169, v168);
					break 'b38;
				}
			}
			'b50: {
				v174 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v172, a6, a7, a8);
				v175 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v173, a6, a7, a8);
				v177 = ceq_r(a6, splat(0u32 as u32));
				v178 = and_r(v3, v177);
				v179 = any(&v178);
				if v179 {
					'b54: {
						v227 = a9.wrapping_add(0u64);
						if v72 {
							v238 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v178, a3, v174);
							v241 = v238;
							break 'b54;
						} else {
							v241 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v227 as u64)) as *mut u32).write_unaligned(v241);
						v243 = a9.wrapping_add(4u64);
						if v85 {
							v245 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v178, a5, v175);
							v248 = v245;
							break 'b62;
						} else {
							v248 = 4294967295u32;
							break 'b62;
						}
					}
					(((v243 as u64)) as *mut u32).write_unaligned(v248);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v232 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v233 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v235 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v3, splat(v235 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v251, v252, v253, v254) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v255 = any(&v251);
					if v255 {
						v258 = clt_r(splat(v252 as u32), v106);
						v259 = and_r(v251, v258);
						v260 = any(&v259);
						if v260 {
							'b70: {
								v263 = add_r(splat(v252 as u32), a6);
								v264 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words2(iota(0)); stj_u32(v259, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v267 = clt_r(v263, v106);
								v268 = and_r(v259, v267);
								v269 = bic_r(v259, v267);
								v270 = any(&v268);
								if v270 {
									v273 = i4d14fa12b15ac748(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, splat64(a0 as u64), v86, v263);
									v276 = v273;
									break 'b70;
								} else {
									v276 = splat(v21 as u32);
									break 'b70;
								}
							}
							'b78: {
								v277 = bsl_r(v269, splat(4294967295u32 as u32), v276);
								v279 = cne_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v259, v279);
								v281 = bic_r(v259, v279);
								v282 = any(&v280);
								if v282 {
									v284 = i0bb86e259ccc8896(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v280, splat64(a0 as u64), a1, a2, v277, v264);
									v287 = v284;
									break 'b78;
								} else {
									v287 = splat(v29 as u32);
									break 'b78;
								}
							}
							'b86: {
								v288 = bsl_r(v281, splat((0i64 as i32) as u32), v287);
								v289 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v290 = cne_r(v288, splat((0i64 as i32) as u32));
								v291 = v290;
								v292 = bic_r(v259, v291);
								v293 = bsl_r(v292, splat(0u32 as u32), splat(1u32 as u32));
								v294 = fla((cx.fp as u64).wrapping_add(16896), 8);
								i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v259, v293, a6, a7, a8);
								v296 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v259, 8);
								v299 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v303 = and_r(v290, ceq_r(v288, splat(v130 as u32)));
								v304 = bic_r(v259, v303);
								v305 = bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32));
								v306 = fla((cx.fp as u64).wrapping_add(17408), 8);
								i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v259, v305, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v259, 8);
								v312 = and_r(v290, splat(if ((v232 != 4294967295u32)) { u32::MAX } else { 0 }));
								v313 = and_r(v259, v312);
								v314 = any(&v313);
								if v314 {
									'b90: {
										if v314 {
											v347 = a1.wrapping_add(32u64);
											v348 = (((v347 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v348)) {
												v321 = 0u32;
												'l95: loop {
													v322 = add_r(splat(v232 as u32), v253);
													v323 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v324 = add_r(v322, v323);
													v325 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
													v326 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v313, a0, v325, v277);
													v327 = fla((cx.fp as u64).wrapping_add(25344), 80);
													i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v313, a0, v326);
													v329 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v313, 80);
													v331 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v313, v327, v277, splat(v321 as u32));
													id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v313, a3, v324, v321, v331);
													if v314 {
														v354 = v321.wrapping_add(1u32);
														if v314 {
															v357 = (((v347 as u64)) as *const u32).read_unaligned();
															if ((v354 < v357)) {
																v321 = v354;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v334 = add_r(splat(v232 as u32), v253);
									v335 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v336 = add_r(v334, v335);
									v338 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v339 = mul_r(splat(4u32 as u32), v336);
									{ let i = words2(v339); stj_u32(v313, v288, |j| ((0u64.wrapping_add((v338 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if9db1a02b881bcf8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v313, a3, v336, v288);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v318 = and_r(v259, v303);
								v319 = any(&v318);
								if v319 {
									v363 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v364 = add_r(v254, v363);
									v365 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v367 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v368 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, a0, v365, v277);
									v369 = fla((cx.fp as u64).wrapping_add(25344), 80);
									i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, a0, v368);
									v371 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v318, 80);
									v373 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, v369, v277, splat(v367 as u32));
									v375 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v364));
									{ let i = words2(v375); stj_u64(v318, v373, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v381 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v382 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v384 = bsl_r(v259, add_r(v253, v382), v253);
							v385 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v386 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v388 = bsl_r(v259, add_r(v254, v386), v254);
							if v260 {
								v390 = v252.wrapping_add(a7);
								(v251, v252, v253, v254) = (v259, v390, v384, v388);
								continue 'l55;
							} else {
								(v393, v394, v395, v396, v397) = (v3, 0u32, splat(0u32 as u32), v384, v388);
								break 'b65;
							}
						} else {
							(v393, v394, v395, v396, v397) = (v3, 0u32, splat(0u32 as u32), v253, v254);
							break 'b65;
						}
					} else {
						(v393, v394, v395, v396, v397) = (v3, 0u32, splat(0u32 as u32), v253, v254);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v398 = any(&v393);
						if v398 {
							v406 = clt_r(splat(v394 as u32), v113);
							v407 = and_r(v393, v406);
							v408 = any(&v407);
							if v408 {
								'b79: {
									v411 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words2(iota(0)); stj_u64(v407, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v413 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v415 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v417 = if8dcd8787213b68b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v407, splat64(a0 as u64), v96, splat64(v51 as u64), v415, add_r(splat(v394 as u32), a6), v411);
									{ let i = words2(iota(0)); stj_u32(v407, v417, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v419 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v420 = ceq_r(v419, splat((1i64 as i32) as u32));
									v422 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v423 = (v422 != 0u32);
									v424 = and_r(v420, splat(1));
									v427 = cne_r(v424, splat(((v423 as i32)) as u32));
									v428 = bic_r(v407, v427);
									v430 = bsl_r(v428, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v431 = v127;
									v432 = and_r(v407, v431);
									v433 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v436 = and_r(v127, cne_r(v433, splat((0i64 as i32) as u32)));
									v437 = and_r(v407, v436);
									v438 = bic_r(v407, v436);
									v439 = any(&v437);
									if v439 {
										v443 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v445 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v446 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v448 = i43255fac3e982ac3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v437, a0, v35, v443, v445, v446, v430, 0u64, 0u32, 0u64, 0u32, v130);
										v451 = v448;
										break 'b79;
									} else {
										v451 = splat(v21 as u32);
										break 'b79;
									}
								}
								'b87: {
									v453 = bsl_r(v438, splat(0u32 as u32), v451);
									v454 = fla((cx.fp as u64).wrapping_add(16640), 8);
									if v85 {
										v456 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v458 = bsl_r(v407, cne_r(v456, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v461 = v458;
										break 'b87;
									} else {
										v461 = splat(if v85 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v462 = v461;
									v463 = bic_r(v407, v462);
									v464 = bsl_r(v463, splat(0u32 as u32), splat(1u32 as u32));
									v465 = fla((cx.fp as u64).wrapping_add(16896), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v407, v464, a6, a7, a8);
									v467 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v407, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v407, 8);
									v470 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v471 = v453;
									v472 = fla((cx.fp as u64).wrapping_add(17408), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v407, v471, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v407, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v407, 8);
									v476 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v477 = v430;
									v480 = ceq_r(v477, splat(v130 as u32));
									v481 = bic_r(v407, v480);
									v482 = bsl_r(v481, splat(0u32 as u32), v471);
									v483 = fla((cx.fp as u64).wrapping_add(17920), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v407, v482, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v407, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v407, 8);
									if v85 {
										v488 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v490 = bsl_r(v407, cne_r(v488, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v493 = v490;
										break 'b97;
									} else {
										v493 = splat(if v85 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v494 = v493;
									v495 = and_r(v407, v494);
									v496 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
									v499 = and_r(v493, cne_r(v496, splat(4294967295u32 as u32)));
									v500 = and_r(v407, v499);
									v501 = any(&v500);
									if v501 {
										v503 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
										v504 = add_r(v503, v395);
										v505 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v506 = add_r(v504, v505);
										v507 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v500, a5, v506, 0u32, v507);
										v509 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
										v510 = add_r(v509, v395);
										v511 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v512 = add_r(v510, v511);
										v513 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v515 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v516 = mul_r(splat(4u32 as u32), v512);
										{ let i = words2(v516); stj_u32(v500, v513, |j| ((0u64.wrapping_add((v515 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if9db1a02b881bcf8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v500, a5, v512, v513);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v526 = cne_r(v471, splat(0u32 as u32));
									v527 = and_r(v407, v526);
									v528 = any(&v527);
									if v528 {
										'b114: {
											v531 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v533 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v534 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v232 != 4294967295u32)) {
												v553 = a3;
												break 'b114;
											} else {
												v553 = 0u64;
												break 'b114;
											}
										}
										v554 = add_r(splat(v232 as u32), v396);
										v555 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v556 = add_r(v554, v555);
										v557 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v559 = ic2f21c05c4ac6494(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v527, a0, v35, v531, v533, v534, v477, v553, v556, a4, add_r(v397, v557), v130);
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v538 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v539 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v541 = bsl_r(v407, add_r(v395, v539), v395);
								v542 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v543 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v545 = bsl_r(v407, add_r(v396, v543), v396);
								v546 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v547 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v549 = bsl_r(v407, add_r(v397, v547), v397);
								if v408 {
									v561 = v394.wrapping_add(a7);
									(v393, v394, v395, v396, v397) = (v407, v561, v541, v545, v549);
									continue 'l65;
								} else {
									v400 = v549;
									break 'b73;
								}
							} else {
								v400 = v397;
								break 'b73;
							}
						} else {
							v400 = v397;
							break 'b73;
						}
					}
					v402 = (words2(v400)[first(&v3) & 7] as u32);
					v403 = i01738252fb3ecaaf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v402, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i874434a4bcf82a24(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, splat(a1 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v25, a0, v12);
					v31 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(splat(a2 as u32), v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(splat(a2 as u32), v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i878bde87e61e3451(cx: Cx) {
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
	i357ca9f4b360e439(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i87b852765ea5d421(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = i0ebb812a2adb5fe1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = ib6c26d9fd91987c3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `phase_pstarts`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i87c18e0ec0922e46(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = lda_u64(a1, v0);
		v10 = lda_u32(add64(a1, splat64(52u64 as u64)), v0);
		v14 = add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i30f4444ee16ed935(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = i30f4444ee16ed935(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	sta_u32(v14, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `wave_map_write_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i87e80f11cac06d9c(cx: Cx) {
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
	ieb2fb5127443de5a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i87fe8a0b67294977(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v71: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v72: R<2>;
	let mut v91: R<4>;
	let mut v95: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v122: R<4>;
	let mut v126: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(184u64 as u64));
			v20 = lda_u32(v19, v1);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v1, v22);
			v24 = bic_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((cx.fp as u64).wrapping_add(8192), 368);
					v32 = lda_u32(v19, v24);
					v33 = fla((cx.fp as u64).wrapping_add(39680), 368);
					v34 = fla((cx.fp as u64).wrapping_add(51456), 368);
					v35 = (l64(a0)[first(&v24) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v24, a0, v32);
						v43 = fla((cx.fp as u64).wrapping_add(93184), 368);
						cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v24, 368);
						break 'b8;
					} else {
						i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v24, v35, v32);
						v47 = fla((cx.fp as u64).wrapping_add(93184), 368);
						cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v24, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v24, 368);
				v51 = fla((cx.fp as u64).wrapping_add(39984), 368);
				{ let i = words2(iota(0)); stj_u32(v24, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v53 = fla((cx.fp as u64).wrapping_add(39960), 368);
				{ let i = words2(iota(0)); stj_u64(v24, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v55 = fla((cx.fp as u64).wrapping_add(39944), 368);
				{ let i = words2(iota(0)); stj_u64(v24, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v57 = fla((cx.fp as u64).wrapping_add(39952), 368);
				{ let i = words2(iota(0)); stj_u64(v24, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v59 = fla((cx.fp as u64).wrapping_add(63488), 368);
				cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v24, 368);
				v61 = fla((cx.fp as u64).wrapping_add(19968), 368);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v24, 368);
				cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v24, 368);
				v64 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v24, v31);
				(v66, v67, v68) = (v24, v64, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v69 = any(&v66);
						if v69 {
							v75 = cne_r(v67, splat(4294967295u32 as u32));
							v76 = and_r(v66, v75);
							v77 = any(&v76);
							if v77 {
								'b17: {
									v80 = lda_u32(v19, v76);
									v81 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v76, a0, v80, v67);
									v82 = fla((cx.fp as u64).wrapping_add(39168), 80);
									v83 = (l64(a0)[first(&v76) & 7] as u64);
									v85 = eq64(a0, splat64(v83 as u64));
									v86 = bic_r(v76, v85);
									v87 = any(&v86);
									if v87 {
										ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v76, a0, v81);
										v91 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v76, 80);
										break 'b17;
									} else {
										i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v76, v83, v81);
										v95 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v76, 80);
										break 'b17;
									}
								}
								'b22: {
									v98 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v76, v82, v67, splat(2u32 as u32));
									v99 = eq64(v98, a3);
									v100 = v99;
									v101 = and_r(v76, v100);
									v102 = any(&v101);
									if v102 {
										'b23: {
											v104 = lda_u32(v19, v101);
											v105 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v101, a0, v104, v67);
											v106 = (l64(a0)[first(&v101) & 7] as u64);
											v108 = eq64(a0, splat64(v106 as u64));
											v109 = bic_r(v101, v108);
											v110 = any(&v109);
											if v110 {
												ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v101, a0, v105);
												v122 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v101, 80);
												break 'b23;
											} else {
												i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v101, v106, v105);
												v126 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v101, 80);
												break 'b23;
											}
										}
										v129 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v101, v82, v67, splat(3u32 as u32));
										v131 = bsl_r(v101, eq64(v129, a4), v99);
										v113 = v131;
										break 'b22;
									} else {
										v113 = v99;
										break 'b22;
									}
								}
								v114 = v113;
								v115 = and_r(v76, v114);
								v117 = bsl_r(v115, add_r(v68, splat(1u32 as u32)), v68);
								v118 = bic_r(v76, v23);
								v119 = any(&v118);
								if v119 {
									v133 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v118, v31);
									(v66, v67, v68) = (v118, v133, v117);
									continue 'l9;
								} else {
									v71 = v117;
									break 'b14;
								}
							} else {
								v71 = v68;
								break 'b14;
							}
						} else {
							v71 = v68;
							break 'b14;
						}
					}
					v72 = bsl_r(v24, v71, splat(0u32 as u32));
					v29 = v72;
					break 'b5;
				}
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i4ff9b9c4ba5e93f3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, a1, a2, a3, a4);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `runs_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8803d78fb8fd4cba(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `enc_forms`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8826e8a8d92e38e7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = add64(a0, splat64(68u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = clt_r(a2, v15);
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a0, splat64(72u64 as u64)), v18);
			v24 = cne_r(v22, splat(1u32 as u32));
			v25 = bic_r(v18, v24);
			v26 = any(&v25);
			if v26 {
				v34 = lda_u32(v14, v25);
				v35 = ief5120064f7c54f5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v25, a1, v34, a2);
				v37 = cne_r(v35, splat(0u32 as u32));
				v38 = bic_r(v25, v37);
				v40 = bsl_r(v25, bsl_r(v38, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
				(v29, v30) = (v18, v40);
				break 'b5;
			} else {
				(v29, v30) = (v18, splat(1u32 as u32));
				break 'b5;
			}
		} else {
			(v29, v30) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v31 = bic_r(v0, v29);
		v32 = any(&v31);
		if v32 {
			v43 = lda_u32(v14, v31);
			v44 = add64(a0, splat64(80u64 as u64));
			v45 = lda_u32(v44, v31);
			v47 = cge_r(a2, add_r(v43, v45));
			v48 = v47;
			v49 = and_r(v31, v48);
			v50 = lda_u32(v14, v49);
			v51 = sub_r(a2, v50);
			v52 = lda_u32(v44, v49);
			v53 = sub_r(v51, v52);
			v55 = lda_u32(add64(a0, splat64(76u64 as u64)), v49);
			v58 = and_r(v47, cge_r(v53, v55));
			v59 = and_r(v31, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = bsl_r(v62, splat(1u32 as u32), v60);
			v66 = v63;
			break 'b8;
		} else {
			v66 = v30;
			break 'b8;
		}
	}
	return v66;
}

/// `wv_present`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i88766d9cdb9e25e7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v73: R<2>;
	let mut v77: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v97: u64;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v105: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v178: R<2>;
	let mut v202: R<2>;
	'b4: {
		v3 = k;
		v34 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
		v35 = sub_r(v34, splat(1u32 as u32));
		v36 = if6b89ad45525fbae(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, a1, a3, a5, a6, v35);
		v37 = add64(a2, splat64(52u64 as u64));
		v38 = lda_u32(v37, v3);
		v39 = ceq_r(v38, splat(4u32 as u32));
		v40 = v39;
		v41 = and_r(v3, v40);
		v42 = add64(a2, splat64(44u64 as u64));
		v43 = lda_u32(v42, v41);
		v45 = and_r(v39, ceq_r(v43, splat(1u32 as u32)));
		v46 = v45;
		v47 = and_r(v3, v46);
		v48 = add64(a2, splat64(48u64 as u64));
		v49 = lda_u32(v48, v47);
		v53 = and_r(v45, lt64s(cat_w(v49, R([vdupq_n_u32(0); 2])), v36));
		v54 = and_r(v3, v53);
		v55 = bic_r(v3, v54);
		v56 = any(&v55);
		if v56 {
			v58 = lda_u32(v37, v55);
			v59 = ceq_r(v58, splat(4u32 as u32));
			v60 = v59;
			v61 = and_r(v55, v60);
			v62 = lda_u32(v42, v61);
			v64 = and_r(v59, ceq_r(v62, splat(1u32 as u32)));
			v65 = v64;
			v66 = and_r(v55, v65);
			v67 = lda_u32(v48, v66);
			v70 = and_r(v64, eq64(v36, cat_w(v67, R([vdupq_n_u32(0); 2]))));
			(v75, v76) = (v55, 0u32);
			'l3: loop {
				'b9: {
					v77 = any(&v75);
					if v77 {
						v90 = clt_r(splat(v76 as u32), v35);
						v91 = and_r(v75, v90);
						v92 = any(&v91);
						if v92 {
							v95 = fla((cx.fp as u64).wrapping_add(9728), 128);
							v97 = ((v76 as u64)).wrapping_mul(8u64);
							v98 = add64(v95, splat64(v97 as u64));
							v99 = if6b89ad45525fbae(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v91, a0, a1, a3, a5, a6, splat(v76 as u32));
							{ let i = words2(iota(0)); stj_u64(v91, v99, |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add((v97 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
							v101 = bic_r(v91, v54);
							v102 = any(&v101);
							if v102 {
								v105 = v76.wrapping_add(1u32);
								(v75, v76) = (v101, v105);
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v79 = fla((cx.fp as u64).wrapping_add(9728), 128);
				v80 = i60331abc7ecc64bd(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v55, a0, a1, a2, a4, v79, v35);
				v82 = ceq_r(v80, splat(0u32 as u32));
				v83 = and_r(v55, v82);
				v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v85 = orr_r(v54, v83);
				v86 = bic_r(v55, v85);
				v87 = any(&v86);
				if v87 {
					v110 = cne_r(and_r(v80, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v111 = and_r(v86, v110);
					v113 = bsl_r(v111, ceq_r(v70, R([vdupq_n_u32(0); 2])), v84);
					v114 = orr_r(v85, v111);
					v115 = bic_r(v86, v114);
					v116 = any(&v115);
					if v116 {
						'b18: {
							v120 = sub_r(and_r(v80, splat(268435455u32 as u32)), splat(1u32 as u32));
							v121 = a7;
							v122 = and_r(v115, v121);
							v123 = any(&v122);
							if v123 {
								v127 = lda_u64(add64(a2, splat64(8u64 as u64)), v122);
								v132 = lda_u32(add64(v127, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v122);
								v134 = bsl_r(v122, cge_r(v120, v132), a7);
								v137 = v134;
								break 'b18;
							} else {
								v137 = a7;
								break 'b18;
							}
						}
						'b21: {
							v138 = v137;
							v139 = and_r(v115, v138);
							v140 = any(&v139);
							if v140 {
								v143 = lda_u64(add64(a2, splat64(8u64 as u64)), v139);
								v149 = lda_u32(add64(v143, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v139);
								v151 = bsl_r(v139, clt_r(v120, v149), v137);
								v154 = v151;
								break 'b21;
							} else {
								v154 = v137;
								break 'b21;
							}
						}
						'b26: {
							v155 = v154;
							v156 = and_r(v115, v155);
							v157 = any(&v156);
							if v157 {
								'b27: {
									v159 = lda_u32(v37, v156);
									v160 = ceq_r(v159, splat(2u32 as u32));
									v161 = v160;
									v162 = and_r(v156, v161);
									v163 = lda_u32(v42, v162);
									v165 = and_r(v160, ceq_r(v163, splat(1u32 as u32)));
									v166 = v165;
									v167 = and_r(v156, v166);
									v169 = lda_u32(add64(a2, splat64(40u64 as u64)), v167);
									v171 = and_r(v165, cne_r(v169, splat(0u32 as u32)));
									v172 = v171;
									v173 = bic_r(v156, v172);
									v174 = any(&v173);
									if v174 {
										v180 = lda_u64(a2, v173);
										v182 = lda_u32(add64(a2, splat64(32u64 as u64)), v173);
										v187 = lda_u32(add64(v180, mul64(cat_w(add_r(v182, a4), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v173);
										v188 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v173, a0, v187);
										v190 = lda_u64(add64(v188, splat64(600u64 as u64)), v173);
										v196 = lda_u32(add64(v188, add64(v190, cat_w(mul_r(splat(4u32 as u32), v120), R([vdupq_n_u32(0); 2])))), v173);
										v198 = bsl_r(v173, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v196.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v171);
										v201 = v198;
										break 'b27;
									} else {
										v201 = v171;
										break 'b27;
									}
								}
								v202 = bsl_r(v156, v201, v154);
								v177 = v202;
								break 'b26;
							} else {
								v177 = v154;
								break 'b26;
							}
						}
						v178 = bsl_r(v115, v177, v113);
						v73 = v178;
						break 'b4;
					} else {
						v73 = v113;
						break 'b4;
					}
				} else {
					v73 = v84;
					break 'b4;
				}
			}
		} else {
			v73 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v73;
}

/// `sk_vput`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i889b890bc7a0403a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i889f5fd914ad9e0a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v36: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v141: R<2>;
	let mut v128: u32;
	let mut v130: u32;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v148: bool;
	let mut v383: u64;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v218: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v233: R<2>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v240: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v319: R<4>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v317: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v285: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v371: u32;
	let mut v372: u32;
	let mut v373: u32;
	let mut v355: R<2>;
	let mut v356: R<2>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 2]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v5, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v5, v102);
		v104 = bic_r(v5, v103);
		v105 = any(&v104);
		if v105 {
			'b13: {
				v116 = (((v74 as u64)) as *const u32).read_unaligned();
				v118 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v120 = 320u32.wrapping_add(4u32.wrapping_mul(v116));
				v122 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v120 > v122)) {
					v141 = splat(4u32 as u32);
					break 'b13;
				} else {
					v128 = 320u32.wrapping_add(4u32.wrapping_mul(v118));
					v130 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v128 > v130)) {
						v141 = splat(4u32 as u32);
						break 'b13;
					} else {
						v135 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v136 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v135);
						v138 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v139 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v138);
						(v143, v144, v145, v146, v147) = (v104, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
						'l18: loop {
							v148 = any(&v143);
							if v148 {
								v151 = clt_r(v144, splat(v116 as u32));
								v152 = and_r(v143, v151);
								v153 = any(&v152);
								if v153 {
									'b29: {
										v157 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v144));
										v160 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v152, v157), 1);
										v161 = ceq_r(v160, splat(1u32 as u32));
										v162 = ceq_r(v160, splat(2u32 as u32));
										v163 = orr_r(v161, v162);
										v164 = ceq_r(v160, splat(3u32 as u32));
										v166 = orr_r(v163, v164);
										v167 = and_r(v152, v166);
										v168 = any(&v167);
										if v168 {
											v171 = add_r(v144, splat(1u32 as u32));
											v173 = cge_r(v171, splat(v116 as u32));
											v174 = and_r(v167, v173);
											v175 = bsl_r(v174, splat(2u32 as u32), v145);
											v176 = orr_r(v146, v174);
											v177 = bic_r(v167, v176);
											v178 = bic_r(v177, v103);
											v179 = any(&v178);
											if v179 {
												'b36: {
													v193 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v171));
													v196 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v178, v193), 1);
													v198 = bsl_r(v178, add_r(v144, splat(2u32 as u32)), v144);
													v199 = v164;
													v200 = and_r(v178, v199);
													v201 = bic_r(v178, v199);
													v202 = any(&v200);
													if v202 {
														v206 = ceq_r(v147, splat(0u32 as u32));
														v207 = and_r(v200, v206);
														v208 = bsl_r(v207, splat(3u32 as u32), v175);
														v209 = orr_r(v176, v207);
														v210 = bic_r(v200, v209);
														v211 = bic_r(v210, v103);
														v212 = any(&v211);
														if v212 {
															v221 = bsl_r(v211, sub_r(v147, splat(1u32 as u32)), v147);
															v223 = cge_r(v196, splat(v118 as u32));
															v224 = and_r(v211, v223);
															v225 = bsl_r(v224, splat(4u32 as u32), v208);
															v226 = orr_r(v209, v224);
															v227 = bic_r(v211, v226);
															v228 = bic_r(v227, v103);
															v229 = any(&v228);
															if v229 {
																v233 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v196));
																v235 = add64(splat64(v139 as u64), cat_w(v233, R([vdupq_n_u32(0); 2])));
																v236 = fla((cx.fp as u64).wrapping_add(21248), 64);
																v240 = lda_u32(add64(v236, mul64(cat_w(v221, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v228);
																{ let i = words2(v233); stj_u32(v228, v240, |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v215, v216, v217) = (v221, v225, v226);
																break 'b36;
															} else {
																(v215, v216, v217) = (v221, v225, v226);
																break 'b36;
															}
														} else {
															(v215, v216, v217) = (v147, v208, v209);
															break 'b36;
														}
													} else {
														(v215, v216, v217) = (v147, v175, v176);
														break 'b36;
													}
												}
												'b49: {
													v218 = any(&v201);
													if v218 {
														v245 = ceq_r(v215, splat(16u32 as u32));
														v246 = and_r(v201, v245);
														v247 = bsl_r(v246, splat(3u32 as u32), v216);
														v248 = orr_r(v217, v246);
														v249 = bic_r(v201, v248);
														v250 = bic_r(v249, v103);
														v251 = any(&v250);
														if v251 {
															v262 = and_r(v162, cge_r(v196, splat(v118 as u32)));
															v263 = and_r(v250, v262);
															v264 = bsl_r(v263, splat(4u32 as u32), v247);
															v265 = orr_r(v248, v263);
															v266 = bic_r(v250, v265);
															v267 = bic_r(v266, v103);
															v268 = any(&v267);
															if v268 {
																v271 = fla((cx.fp as u64).wrapping_add(21248), 64);
																v274 = add64(v271, mul64(cat_w(v215, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v275 = v161;
																v276 = bic_r(v267, v275);
																v278 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v196));
																v281 = ld_u32(base_on(&v276, 0u64.wrapping_add((v139 as u64))), ix_on(v276, v278), 1);
																sta_u32(v274, v267, bsl_r(v276, v281, v196));
																v285 = bsl_r(v267, add_r(v215, splat(1u32 as u32)), v215);
																(v254, v255, v256) = (v265, v285, v264);
																break 'b49;
															} else {
																(v254, v255, v256) = (v265, v215, v264);
																break 'b49;
															}
														} else {
															(v254, v255, v256) = (v248, v215, v247);
															break 'b49;
														}
													} else {
														(v254, v255, v256) = (v217, v215, v216);
														break 'b49;
													}
												}
												v257 = bic_r(v178, v254);
												v258 = bic_r(v257, v103);
												(v182, v183, v184, v185, v186) = (v254, v258, v198, v255, v256);
												break 'b29;
											} else {
												(v182, v183, v184, v185, v186) = (v176, v36, v144, v147, v175);
												break 'b29;
											}
										} else {
											(v182, v183, v184, v185, v186) = (v146, v36, v144, v147, v145);
											break 'b29;
										}
									}
									'b39: {
										v187 = bic_r(v152, v182);
										v188 = bic_r(v187, v183);
										v189 = bic_r(v188, v103);
										v190 = any(&v189);
										if v190 {
											'b46: {
												v289 = bsl_r(v189, add_r(v184, splat(1u32 as u32)), v184);
												v291 = ceq_r(v160, splat(19u32 as u32));
												v292 = and_r(v189, v291);
												v293 = bic_r(v189, v291);
												v294 = any(&v292);
												if v294 {
													v305 = ceq_r(v185, splat(0u32 as u32));
													v306 = and_r(v292, v305);
													v307 = bsl_r(v306, splat(3u32 as u32), v186);
													v308 = orr_r(v182, v306);
													v309 = bic_r(v292, v308);
													v310 = bic_r(v309, v183);
													v311 = bic_r(v310, v103);
													v312 = any(&v311);
													if v312 {
														v319 = fla((cx.fp as u64).wrapping_add(21248), 64);
														v323 = add64(v319, mul64(cat_w(sub_r(v185, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v324 = lda_u32(v323, v311);
														v326 = ceq_r(v324, splat(0u32 as u32));
														v327 = bic_r(v311, v326);
														sta_u32(v323, v311, bsl_r(v327, splat(0u32 as u32), splat(1u32 as u32)));
														(v315, v316) = (v307, v308);
														break 'b46;
													} else {
														(v315, v316) = (v307, v308);
														break 'b46;
													}
												} else {
													(v315, v316) = (v186, v182);
													break 'b46;
												}
											}
											v317 = any(&v293);
											if v317 {
												'b58: {
													v332 = cge_r(v160, splat(4u32 as u32));
													v335 = and_r(v332, cle_r(v160, splat(18u32 as u32)));
													v336 = and_r(v293, v335);
													v337 = bic_r(v293, v335);
													v338 = any(&v336);
													if v338 {
														v342 = clt_r(v185, splat(2u32 as u32));
														v343 = and_r(v336, v342);
														v344 = bsl_r(v343, splat(3u32 as u32), v315);
														v345 = orr_r(v316, v343);
														v346 = bic_r(v336, v345);
														v347 = bic_r(v346, v183);
														v348 = bic_r(v347, v103);
														v349 = any(&v348);
														if v349 {
															v359 = bsl_r(v348, sub_r(v185, splat(1u32 as u32)), v185);
															v360 = fla((cx.fp as u64).wrapping_add(21248), 64);
															v364 = add64(v360, mul64(cat_w(sub_r(v359, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v365 = lda_u32(v364, v348);
															v369 = lda_u32(add64(v360, mul64(cat_w(v359, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v348);
															v370 = (words2(v160)[first(&v348) & 7] as u32);
															v371 = (words2(v365)[first(&v348) & 7] as u32);
															v372 = (words2(v369)[first(&v348) & 7] as u32);
															v373 = i20a9eaa9c5de4c57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v348, v370, v371, v372);
															sta_u32(v364, v348, splat(v373 as u32));
															(v352, v353, v354) = (v344, v345, v359);
															break 'b58;
														} else {
															(v352, v353, v354) = (v344, v345, v185);
															break 'b58;
														}
													} else {
														(v352, v353, v354) = (v315, v316, v185);
														break 'b58;
													}
												}
												v355 = bsl_r(v337, splat(1u32 as u32), v352);
												v356 = orr_r(v353, v337);
												(v297, v298, v299, v300) = (v356, v289, v355, v354);
												break 'b39;
											} else {
												(v297, v298, v299, v300) = (v316, v289, v315, v185);
												break 'b39;
											}
										} else {
											(v297, v298, v299, v300) = (v182, v184, v186, v185);
											break 'b39;
										}
									}
									v301 = bic_r(v152, v297);
									v302 = bic_r(v301, v103);
									(v143, v144, v145, v146, v147) = (v302, v298, v299, v297, v300);
									continue 'l18;
								} else {
									v141 = v145;
									break 'b13;
								}
							} else {
								v141 = v145;
								break 'b13;
							}
						}
					}
				}
			}
			if v105 {
				v378 = cne_r(v141, splat(0u32 as u32));
				v379 = and_r(v104, v378);
				v380 = any(&v379);
				if v380 {
					v383 = v82.wrapping_add(360u64);
					(((v383 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v141))[last(&v379)] as u32));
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

