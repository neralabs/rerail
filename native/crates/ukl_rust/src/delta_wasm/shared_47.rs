//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `merge_places_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ae449c17fe44367(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v150: u32;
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
								v142 = i59b06a74b5298aa4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9af5894c37aeed78(cx: Cx, k: R<2>, a0: u64) {
	let mut v5: R<2>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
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
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `cache_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9b0c0abb05443550(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i2a9d3e5bddec47bb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i7e6ae6ed727f08d1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9b3283cdaa768da2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `phase_pscan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ba2df64aa81ffaa(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v25: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v58: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v108: R<4>;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v97: R<2>;
	v3 = k;
	v16 = lda_u64(a0, v3);
	v18 = lda_u32(add64(v16, splat64(0u64 as u64)), v3);
	(v20, v21, v22) = (v3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v20);
			if v23 {
				v33 = clt_r(v21, v18);
				v34 = and_r(v20, v33);
				v35 = any(&v34);
				if v35 {
					'b13: {
						v38 = add_r(v21, a2);
						v40 = clt_r(v38, v18);
						v41 = and_r(v34, v40);
						v42 = bic_r(v34, v40);
						v43 = lda_u64(a0, v41);
						v45 = lda_u32(add64(a0, splat64(52u64 as u64)), v41);
						v46 = mul_r(splat(4u32 as u32), v38);
						v50 = lda_u32(add64(v43, cat_w(add_r(v45, v46), R([vdupq_n_u32(0); 2]))), v41);
						v51 = bsl_r(v42, splat(0u32 as u32), v50);
						v52 = fla((cx.fp as u64).wrapping_add(4608), 8);
						v53 = fla((cx.fp as u64).wrapping_add(4864), 8);
						i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v34, v51, a2, a3, a4);
						v55 = fla((cx.fp as u64).wrapping_add(8704), 8);
						cpyb((cx.fp as u64).wrapping_add(4864), (cx.fp as u64).wrapping_add(8704), &v34, 8);
						cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(4864), &v34, 8);
						v58 = any(&v41);
						if v58 {
							'b14: {
								v62 = cne_r(v51, splat(0u32 as u32));
								v63 = and_r(v41, v62);
								v64 = any(&v63);
								if v64 {
									v72 = lda_u64(a0, v63);
									v74 = lda_u32(add64(a0, splat64(56u64 as u64)), v63);
									v75 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v72, cat_w(add_r(v74, mul_r(splat(4u32 as u32), add_r(v22, v75))), R([vdupq_n_u32(0); 2]))), v63, v38);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v84 = lda_u64(a0, v41);
							v86 = lda_u32(add64(a0, splat64(24u64 as u64)), v41);
							v89 = add64(v84, cat_w(add_r(v86, v46), R([vdupq_n_u32(0); 2])));
							v90 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v89, v41, sub_r(add_r(add_r(v22, v90), v51), splat(1u32 as u32)));
							break 'b13;
						} else {
							break 'b13;
						}
					}
					v67 = fla((cx.fp as u64).wrapping_add(4612), 8);
					v68 = ld_u32(((cx.fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v70 = bsl_r(v34, add_r(v22, v68), v22);
					if v35 {
						v97 = bsl_r(v34, add_r(v21, splat(a3 as u32)), v21);
						(v20, v21, v22) = (v34, v97, v70);
						continue 'l1;
					} else {
						v25 = v70;
						break 'b6;
					}
				} else {
					v25 = v22;
					break 'b6;
				}
			} else {
				v25 = v22;
				break 'b6;
			}
		}
		v27 = cne_r(a2, splat(0u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v100 = lda_u64(a0, v29);
			v102 = lda_u32(add64(a0, splat64(56u64 as u64)), v29);
			sta_u32(add64(v100, cat_w(add_r(v102, mul_r(splat(4u32 as u32), v25)), R([vdupq_n_u32(0); 2]))), v29, v18);
			v108 = lda_u64(a0, v29);
			sta_u32(add64(v108, splat64(20u64 as u64)), v29, v25);
			v112 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v113 = (v112 as u32);
			v114 = (words2(v25)[first(&v29) & 7] as u32);
			v115 = i9e844c970d0c798b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a1, a5, 1u32, v113, v114);
			return ;
		} else {
			return ;
		}
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9bad74b31b7e0c93(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v74: R<2>;
	let mut v154: R<2>;
	let mut v196: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v94: R<2>;
	let mut v157: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v100: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v175: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v106: bool;
	let mut v102: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v225: R<4>;
	let mut v229: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v231: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v239: bool;
	let mut v311: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v233: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v139: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v256: R<2>;
	let mut v328: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v262: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v383: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v334: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v268: bool;
	let mut v264: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v385: u32;
	let mut v390: R<2>;
	let mut v392: u64;
	let mut v393: R<2>;
	let mut v340: bool;
	let mut v336: R<2>;
	let mut v377: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: u64;
	let mut v274: R<2>;
	let mut v406: u32;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: u64;
	let mut v346: R<2>;
	let mut v301: R<2>;
	let mut v373: R<2>;
	'b5: {
		v2 = k;
		v18 = a2.wrapping_add(600u64);
		v19 = (((v18 as u64)) as *const u64).read_unaligned();
		v20 = mul_r(splat(4u32 as u32), a3);
		v21 = cat_w(v20, R([vdupq_n_u32(0); 2]));
		v25 = ld_u32((0u64.wrapping_add((v19 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v20), 1);
		v27 = ceq_r(v25, splat((0i64 as i32) as u32));
		v28 = and_r(v2, v27);
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				v32 = (((v18 as u64)) as *const u64).read_unaligned();
				v36 = ld_u32((0u64.wrapping_add((v32 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v29, v20), 1);
				v38 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v39 = and_r(v29, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v40 {
									v60 = fla((cx.fp as u64).wrapping_add(7680), 368);
									v61 = fla((cx.fp as u64).wrapping_add(19456), 368);
									id6f590693564b3e3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, a0, a1, a2, a3, a5);
									v63 = fla((cx.fp as u64).wrapping_add(62976), 368);
									cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(62976), &v39, 368);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(19456), &v39, 368);
									v66 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, v60);
									(v69, v70, v71) = (v39, v66, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v72 = any(&v69);
											if v72 {
												v80 = cne_r(v70, splat(4294967295u32 as u32));
												v81 = and_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b45: {
														v85 = if5cd384d7f27b459(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v81, a0, a1, v70, a2, a3, a5);
														v86 = v85;
														v87 = and_r(v81, v86);
														v88 = any(&v87);
														if v88 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v104, v105) = (v87, splat(0u32 as u32));
																	'l52: loop {
																		'b68: {
																			v106 = any(&v104);
																			if v106 {
																				v121 = clt_r(v105, splat(a4 as u32));
																				v122 = and_r(v104, v121);
																				v123 = any(&v122);
																				if v123 {
																					v126 = add_r(splat(a7 as u32), v71);
																					v127 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, a1, v70);
																					v128 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, v127);
																					v130 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v122, 80);
																					v132 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, v128, v70, v105);
																					i9e88467719bc5898(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v122, a6, v126, v105, v132);
																					v134 = bic_r(v122, v28);
																					v135 = any(&v134);
																					if v135 {
																						v139 = bsl_r(v134, add_r(v105, splat(1u32 as u32)), v105);
																						(v104, v105) = (v134, v139);
																						continue 'l52;
																					} else {
																						break 'b68;
																					}
																				} else {
																					break 'b68;
																				}
																			} else {
																				break 'b68;
																			}
																		}
																		v108 = bic_r(v87, v28);
																		v109 = add_r(splat(a7 as u32), v71);
																		v111 = (((base_on(&v108, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v112 = mul_r(splat(4u32 as u32), v109);
																		{ let i = words2(v112); stj_u32(v108, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v111 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i6afcbfd3bce565af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v108, a6, v109, splat((-1i64 as i32) as u32));
																		v100 = v108;
																		break 'b53;
																	}
																} else {
																	v100 = v87;
																	break 'b53;
																}
															}
															v102 = bsl_r(v100, add_r(v71, splat(1u32 as u32)), v71);
															v94 = v102;
															break 'b45;
														} else {
															v94 = v71;
															break 'b45;
														}
													}
													v95 = bic_r(v81, v28);
													v96 = any(&v95);
													if v96 {
														v142 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v95, v60);
														v143 = bsl_r(v95, v142, v70);
														(v69, v70, v71) = (v95, v143, v94);
														continue 'l18;
													} else {
														v74 = v94;
														break 'b31;
													}
												} else {
													v74 = v71;
													break 'b31;
												}
											} else {
												v74 = v71;
												break 'b31;
											}
										}
										v75 = bic_r(v39, v28);
										v76 = bsl_r(v75, v74, splat(0u32 as u32));
										v77 = orr_r(v28, v75);
										(v48, v49) = (v77, v76);
										break 'b8;
									}
								} else {
									(v48, v49) = (v28, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v53 = orr_r(v28, v39);
					(v48, v49) = (v53, splat(0u32 as u32));
					break 'b8;
				} else {
					(v48, v49) = (v28, splat(0u32 as u32));
					break 'b8;
				}
			}
			v50 = bic_r(v29, v48);
			v51 = any(&v50);
			if v51 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v51 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a2, a3, v156);
											id950f2a8e2b9ac4b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a6, a7, v156, v157);
											if v51 {
												v175 = v156.wrapping_add(1u32);
												if v51 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v161.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((1i64 as i32));
							i6afcbfd3bce565af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v50, a6, splat(a7 as u32), splat((1i64 as i32) as u32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v50, splat(1u32 as u32), v49);
					v43 = v154;
					break 'b5;
				} else {
					if v51 {
						v183 = fla((cx.fp as u64).wrapping_add(7424), 368);
						v184 = fla((cx.fp as u64).wrapping_add(19200), 368);
						id6f590693564b3e3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a0, a1, a2, a3, a5);
						v186 = fla((cx.fp as u64).wrapping_add(62976), 368);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(62976), &v50, 368);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19200), &v50, 368);
						v189 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, v183);
						(v192, v193, v194, v195) = (v50, v189, v49, v48);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = if5cd384d7f27b459(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v214, v183);
											v219 = bsl_r(v214, v218, v193);
											(v192, v193, v194, v195) = (v214, v219, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v50, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v225 = fla((cx.fp as u64).wrapping_add(31232), 368);
										id6f590693564b3e3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(62976), &v200, 368);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(31232), &v200, 368);
										v229 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, v183);
										(v236, v237, v238) = (v200, v229, splat(0u32 as u32));
										'l64: loop {
											v239 = any(&v236);
											if v239 {
												v242 = cne_r(v237, splat(4294967295u32 as u32));
												v243 = and_r(v236, v242);
												v244 = any(&v243);
												if v244 {
													'b88: {
														v247 = if5cd384d7f27b459(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v243, a0, a1, v237, a2, a3, a5);
														v248 = v247;
														v249 = and_r(v243, v248);
														v250 = any(&v249);
														if v250 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v266, v267) = (v249, splat(0u32 as u32));
																	'l95: loop {
																		'b113: {
																			v268 = any(&v266);
																			if v268 {
																				v283 = clt_r(v267, splat(a4 as u32));
																				v284 = and_r(v266, v283);
																				v285 = any(&v284);
																				if v285 {
																					v288 = add_r(splat(a7 as u32), v238);
																					v289 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, a1, v237);
																					v290 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, v289);
																					v292 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v284, 80);
																					v294 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, v290, v237, v267);
																					i9e88467719bc5898(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v284, a6, v288, v267, v294);
																					v296 = bic_r(v284, v198);
																					v297 = any(&v296);
																					if v297 {
																						v301 = bsl_r(v296, add_r(v267, splat(1u32 as u32)), v267);
																						(v266, v267) = (v296, v301);
																						continue 'l95;
																					} else {
																						break 'b113;
																					}
																				} else {
																					break 'b113;
																				}
																			} else {
																				break 'b113;
																			}
																		}
																		v270 = bic_r(v249, v198);
																		v271 = add_r(splat(a7 as u32), v238);
																		v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v274 = mul_r(splat(4u32 as u32), v271);
																		{ let i = words2(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i6afcbfd3bce565af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v270, a6, v271, splat((-1i64 as i32) as u32));
																		v262 = v270;
																		break 'b96;
																	}
																} else {
																	v262 = v249;
																	break 'b96;
																}
															}
															v264 = bsl_r(v262, add_r(v238, splat(1u32 as u32)), v238);
															v256 = v264;
															break 'b88;
														} else {
															v256 = v238;
															break 'b88;
														}
													}
													v257 = bic_r(v243, v198);
													v258 = any(&v257);
													if v258 {
														v304 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v257, v183);
														v305 = bsl_r(v257, v304, v237);
														(v236, v237, v238) = (v257, v305, v256);
														continue 'l64;
													} else {
														v233 = v256;
														break 'b77;
													}
												} else {
													v233 = v238;
													break 'b77;
												}
											} else {
												v233 = v238;
												break 'b77;
											}
										}
									} else {
										v231 = i069a5191d1910473(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1);
										(v308, v309, v310) = (v200, splat(0u32 as u32), splat(0u32 as u32));
										'l65: loop {
											v311 = any(&v308);
											if v311 {
												v314 = clt_r(v309, v231);
												v315 = and_r(v308, v314);
												v316 = any(&v315);
												if v316 {
													'b94: {
														v319 = ib70d983309965724(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v315, a0, a1, v309);
														v320 = v319;
														v321 = and_r(v315, v320);
														v322 = any(&v321);
														if v322 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v338, v339) = (v321, splat(0u32 as u32));
																	'l102: loop {
																		'b118: {
																			v340 = any(&v338);
																			if v340 {
																				v355 = clt_r(v339, splat(a4 as u32));
																				v356 = and_r(v338, v355);
																				v357 = any(&v356);
																				if v357 {
																					v360 = add_r(splat(a7 as u32), v310);
																					v361 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, a1, v309);
																					v362 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, v361);
																					v364 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v356, 80);
																					v366 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, v362, v309, v339);
																					i9e88467719bc5898(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v356, a6, v360, v339, v366);
																					v368 = bic_r(v356, v198);
																					v369 = any(&v368);
																					if v369 {
																						v373 = bsl_r(v368, add_r(v339, splat(1u32 as u32)), v339);
																						(v338, v339) = (v368, v373);
																						continue 'l102;
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			} else {
																				break 'b118;
																			}
																		}
																		v342 = bic_r(v321, v198);
																		v343 = add_r(splat(a7 as u32), v310);
																		v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v346 = mul_r(splat(4u32 as u32), v343);
																		{ let i = words2(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i6afcbfd3bce565af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v342, a6, v343, splat((-1i64 as i32) as u32));
																		v334 = v342;
																		break 'b103;
																	}
																} else {
																	v334 = v321;
																	break 'b103;
																}
															}
															v336 = bsl_r(v334, add_r(v310, splat(1u32 as u32)), v310);
															v328 = v336;
															break 'b94;
														} else {
															v328 = v310;
															break 'b94;
														}
													}
													v329 = bic_r(v315, v198);
													v330 = any(&v329);
													if v330 {
														v377 = bsl_r(v329, add_r(v309, splat(1u32 as u32)), v309);
														(v308, v309, v310) = (v329, v377, v328);
														continue 'l65;
													} else {
														v233 = v328;
														break 'b77;
													}
												} else {
													v233 = v310;
													break 'b77;
												}
											} else {
												v233 = v310;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v201 {
												if ((0u32 < a4)) {
													v385 = 0u32;
													'l108: loop {
														v386 = add_r(splat(a7 as u32), v233);
														v387 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a2, a3, v385);
														id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a6, v386, v385, v387);
														if v201 {
															v406 = v385.wrapping_add(1u32);
															if v201 {
																if ((v406 < a4)) {
																	v385 = v406;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v390 = add_r(splat(a7 as u32), v233);
										v392 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v393 = mul_r(splat(4u32 as u32), v390);
										{ let i = words2(v393); stj_u32(v200, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v392 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i6afcbfd3bce565af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v200, a6, v390, splat((1i64 as i32) as u32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v383 = bsl_r(v200, add_r(v233, splat(1u32 as u32)), v199);
								v43 = v383;
								break 'b5;
							} else {
								v43 = v199;
								break 'b5;
							}
						}
					} else {
						v43 = v49;
						break 'b5;
					}
				}
			} else {
				v43 = v49;
				break 'b5;
			}
		} else {
			v43 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v43;
}

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9bafe87b2253d2be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(101376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v112 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v66, v69, true);
				v114 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(104448), &v99, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v99, 216);
				v117 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v123 = fla((cx.fp as u64).wrapping_add(35840), 64);
				ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(87552), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87552), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v132 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v133 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(84480), 64);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i1a16796d905d1a2f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, splat64(v133 as u64), v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(110592), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(110592), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v146 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(0u64 as u64)), v99);
				v150 = lda_u32(add64(v144, splat64(24u64 as u64)), v99);
				v152 = clt_r(v150, v148);
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, splat(0u32 as u32), v148);
				v156 = clt_r(v80, v154);
				v157 = and_r(v99, v156);
				v158 = bic_r(v99, v156);
				v159 = any(&v157);
				if v159 {
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v157, 64);
					v163 = fla((cx.fp as u64).wrapping_add(86528), 16);
					v164 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v157, v164, |j| (((cx.fp as u64).wrapping_add(86528)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v166 = fla((cx.fp as u64).wrapping_add(86536), 16);
					v167 = fla((cx.fp as u64).wrapping_add(84504), 64);
					v168 = ld_u32(((cx.fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v157, v168, |j| (((cx.fp as u64).wrapping_add(86536)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v170 = fla((cx.fp as u64).wrapping_add(86540), 16);
					v171 = fla((cx.fp as u64).wrapping_add(84524), 64);
					v172 = ld_u32(((cx.fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v157, v172, |j| (((cx.fp as u64).wrapping_add(86540)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v174 = fla((cx.fp as u64).wrapping_add(87040), 16);
					cpyb((cx.fp as u64).wrapping_add(87040), (cx.fp as u64).wrapping_add(86528), &v157, 16);
					v176 = fla((cx.fp as u64).wrapping_add(45056), 16);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(87040), &v157, 16);
					v178 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
					v179 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(33808), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(33812), 64);
					v183 = ld_u32(((cx.fp as u64).wrapping_add(33812)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v157, 64);
					v185 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v187 = lda_u32(add64(v185, splat64(0u64 as u64)), v157);
					v188 = (((cx.fp as u64).wrapping_add(33808).wrapping_add(first(&v157) as u64 * 64)) as *const u32).read_unaligned();
					i4818d469f13313b6(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v157, v176, v178, 24u32, v179, v188, v183, v187, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v192 = any(&v158);
			if v192 {
				v194 = fla((cx.fp as u64).wrapping_add(54784), 480);
				i8eb80cf5d282fc4b(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v111, splat64(v129 as u64));
				v196 = fla((cx.fp as u64).wrapping_add(121856), 480);
				cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(121856), &v158, 480);
				v198 = fla((cx.fp as u64).wrapping_add(45568), 288);
				icad2e044c0427f41(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v130, v194, splat64(v129 as u64));
				v200 = fla((cx.fp as u64).wrapping_add(112640), 288);
				cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(112640), &v158, 288);
				v202 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v203 = ld_u64(((cx.fp as u64).wrapping_add(38144)) as *const u8, iota(0), 104);
				v204 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v205 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v206 = fla((cx.fp as u64).wrapping_add(38172), 104);
				v207 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 104);
				v208 = fla((cx.fp as u64).wrapping_add(70144), 216);
				id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v111);
				v210 = fla((cx.fp as u64).wrapping_add(100352), 216);
				cpyb((cx.fp as u64).wrapping_add(70144), (cx.fp as u64).wrapping_add(100352), &v158, 216);
				v212 = ld_u32(((cx.fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
				v213 = fla((cx.fp as u64).wrapping_add(77056), 216);
				id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v111);
				cpyb((cx.fp as u64).wrapping_add(77056), (cx.fp as u64).wrapping_add(100352), &v158, 216);
				v217 = ld_u32(((cx.fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v218 = add_r(v212, v217);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v158, 64);
				v220 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v222 = lda_u32(add64(v220, splat64(4u64 as u64)), v158);
				v223 = mul_r(v218, v222);
				i2485e3f8167491fb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v198, v202, 32u32, v203, v205, v207, v223, sub_r(v80, v154));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9bc5a0657eb9ce5e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9bf0faa2936abddc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v144: bool;
	let mut v148: u32;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v161: bool;
	let mut v158: u32;
	let mut v159: bool;
	let mut v154: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v263: bool;
	let mut v176: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v265: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v281: bool;
	let mut v486: u64;
	let mut v487: u64;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v339: R<4>;
	let mut v233: bool;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v342: R<2>;
	let mut v235: bool;
	let mut v334: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v483: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v355: R<2>;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v361: u32;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v255: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v371: R<4>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<4>;
	let mut v379: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v381: R<2>;
	let mut v382: R<4>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v413: R<2>;
	let mut v414: R<4>;
	let mut v474: u32;
	let mut v419: R<2>;
	let mut v424: R<2>;
	let mut v422: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v471: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v446: R<2>;
	let mut v452: bool;
	let mut v456: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v468: R<4>;
	v10 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v10, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v10, v110);
		v112 = bic_r(v10, v111);
		v113 = any(&v112);
		if v113 {
			v125 = cne_r(v93, splat(0u32 as u32));
			v126 = and_r(v112, v125);
			v127 = orr_r(v111, v126);
			v128 = bic_r(v112, v127);
			v129 = any(&v128);
			if v129 {
				'b17: {
					v133 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v134 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v128, v65, v133);
					v136 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v128, v65, v136);
					v139 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v143 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v144 = (v141 == 4u32);
					if v144 {
						'b18: {
							v148 = (((v137.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v149 = (v148 == 0u32);
							if v149 {
								v161 = v149;
								break 'b18;
							} else {
								v158 = (((v137.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v159 = (v158 != 0u32);
								v161 = v159;
								break 'b18;
							}
						}
						v162 = splat(if v161 { u32::MAX } else { 0 });
						v163 = and_r(v128, v162);
						v164 = orr_r(v127, v163);
						v165 = bic_r(v128, v164);
						v166 = any(&v165);
						if v166 {
							v169 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v171 = (((v137.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
							(v174, v175) = (v165, splat(0u32 as u32));
							'l24: loop {
								v176 = any(&v174);
								if v176 {
									v179 = clt_r(v175, splat(v143 as u32));
									v180 = and_r(v174, v179);
									v181 = any(&v180);
									if v181 {
										'b41: {
											v184 = mul_r(splat(8u32 as u32), v175);
											v187 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v184, splat(5u32 as u32))));
											v189 = add64(splat64(v137 as u64), cat_w(v187, R([vdupq_n_u32(0); 2])));
											v190 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v180, v187), 1);
											v193 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v184, splat(2u32 as u32))));
											v196 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v180, v193), 1);
											v197 = cne_r(v196, splat(0u32 as u32));
											v198 = (v169 == 1u32);
											if v198 {
												v202 = bsl_r(v180, ceq_r(v190, splat(1u32 as u32)), splat(if v198 { u32::MAX } else { 0 }));
												v205 = v202;
												break 'b41;
											} else {
												v205 = splat(if v198 { u32::MAX } else { 0 });
												break 'b41;
											}
										}
										'b51: {
											v206 = v205;
											v207 = and_r(v180, v206);
											v210 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v184, splat(4u32 as u32))));
											v213 = ld_u32(base_on(&v207, 0u64.wrapping_add((v137 as u64))), ix_on(v207, v210), 1);
											v216 = and_r(v205, ceq_r(v213, splat(v171 as u32)));
											v217 = and_r(v180, v216);
											v218 = bic_r(v180, v216);
											v219 = any(&v217);
											if v219 {
												v222 = ceq_r(v197, R([vdupq_n_u32(0); 2]));
												v223 = bic_r(v217, v222);
												v226 = cle_r(sub_r(splat(4294967295u32 as u32), v196), splat(v171 as u32));
												v227 = bic_r(v223, v226);
												{ let i = words2(v187); stj_u32(v217, bsl_r(v223, bsl_r(v227, splat(7u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b51;
											} else {
												break 'b51;
											}
										}
										'b65: {
											v233 = any(&v218);
											if v233 {
												'b68: {
													v235 = (v169 == 2u32);
													if v235 {
														v242 = bsl_r(v218, ceq_r(v190, splat(3u32 as u32)), splat(if v235 { u32::MAX } else { 0 }));
														v245 = v242;
														break 'b68;
													} else {
														v245 = splat(if v235 { u32::MAX } else { 0 });
														break 'b68;
													}
												}
												v247 = and_r(v245, v197);
												v248 = and_r(v218, v247);
												v249 = any(&v248);
												if v249 {
													{ let i = words2(v187); stj_u32(v248, splat(6u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b65;
												} else {
													break 'b65;
												}
											} else {
												break 'b65;
											}
										}
										v238 = bic_r(v180, v164);
										v239 = any(&v238);
										if v239 {
											v255 = bsl_r(v238, add_r(v175, splat(1u32 as u32)), v175);
											(v174, v175) = (v238, v255);
											continue 'l24;
										} else {
											(v152, v153) = (v165, v164);
											break 'b17;
										}
									} else {
										(v152, v153) = (v165, v164);
										break 'b17;
									}
								} else {
									(v152, v153) = (v165, v164);
									break 'b17;
								}
							}
						} else {
							(v152, v153) = (v165, v164);
							break 'b17;
						}
					} else {
						(v152, v153) = (v128, v127);
						break 'b17;
					}
				}
				v154 = any(&v152);
				if v154 {
					(v260, v261, v262) = (v152, splat(0u32 as u32), splat64(0u64 as u64));
					'l23: loop {
						'b31: {
							v263 = any(&v260);
							if v263 {
								v270 = clt_r(v261, splat(8u32 as u32));
								v271 = and_r(v260, v270);
								v272 = any(&v271);
								if v272 {
									(v277, v278, v279, v280) = (v271, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									'l34: loop {
										'b44: {
											v281 = any(&v277);
											if v281 {
												v289 = clt_r(v278, splat(v143 as u32));
												v290 = and_r(v277, v289);
												v291 = any(&v290);
												if v291 {
													'b52: {
														v294 = id45cc11e5ef1dc82(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v290, v134, v137, v278, v139, v141);
														v296 = cne_r(v294, v261);
														v297 = and_r(v290, v296);
														v298 = bic_r(v290, v297);
														v299 = bic_r(v298, v153);
														v300 = any(&v299);
														if v300 {
															v306 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v278), splat(5u32 as u32))));
															v309 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v299, v306), 1);
															v311 = cne_r(v309, splat(6u32 as u32));
															v312 = bic_r(v299, v311);
															v313 = bsl_r(v312, splat(0u32 as u32), splat(1u32 as u32));
															v314 = ceq_r(v309, splat(6u32 as u32));
															v317 = orr_r(v314, ceq_r(v309, splat(7u32 as u32)));
															v318 = bic_r(v299, v317);
															v322 = bsl_r(v299, add_r(v279, add_r(v313, bsl_r(v318, splat(0u32 as u32), splat(1u32 as u32)))), v279);
															v323 = and_r(v299, v317);
															v325 = bsl_r(v323, add_r(v280, splat(1u32 as u32)), v280);
															(v328, v329) = (v322, v325);
															break 'b52;
														} else {
															(v328, v329) = (v279, v280);
															break 'b52;
														}
													}
													v330 = bic_r(v290, v153);
													v331 = any(&v330);
													if v331 {
														v334 = bsl_r(v330, add_r(v278, splat(1u32 as u32)), v278);
														(v277, v278, v279, v280) = (v330, v334, v328, v329);
														continue 'l34;
													} else {
														(v283, v284) = (v329, v328);
														break 'b44;
													}
												} else {
													(v283, v284) = (v280, v279);
													break 'b44;
												}
											} else {
												(v283, v284) = (v280, v279);
												break 'b44;
											}
										}
										'b55: {
											v285 = bic_r(v271, v153);
											v286 = any(&v285);
											if v286 {
												'b60: {
													if v144 {
														v342 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), v261));
														{ let i = words2(v342); stj_u32(v285, v283, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b60;
													} else {
														break 'b60;
													}
												}
												v349 = ceq_r(v284, splat(0u32 as u32));
												v350 = and_r(v285, v349);
												v351 = bic_r(v285, v350);
												v352 = bic_r(v351, v153);
												v353 = any(&v352);
												if v353 {
													v355 = add_r(splat(2u32 as u32), v261);
													v359 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v352, v355), 4);
													v360 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v352, v65, v359);
													v361 = (words2(v284)[first(&v352) & 7] as u32);
													v362 = i2e0076414c1582b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v352, v360, v361);
													v364 = ceq_r(v362, splat(4294967295u32 as u32));
													v365 = bic_r(v352, v364);
													v366 = bsl_r(v365, v362, splat(268435455u32 as u32));
													if v353 {
														(v369, v370, v371) = (0u32, v366, v262);
														'l75: loop {
															(v375, v376, v377, v378) = (v352, splat(0u32 as u32), v370, v371);
															'l76: loop {
																'b81: {
																	v379 = any(&v375);
																	if v379 {
																		v385 = clt_r(v376, splat(v143 as u32));
																		v386 = and_r(v375, v385);
																		v387 = any(&v386);
																		if v387 {
																			'b88: {
																				v390 = id45cc11e5ef1dc82(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v386, v134, v137, v376, v139, v141);
																				v392 = cne_r(v390, v261);
																				v393 = and_r(v386, v392);
																				v394 = bic_r(v386, v393);
																				v395 = bic_r(v394, v153);
																				v396 = any(&v395);
																				if v396 {
																					'b91: {
																						v399 = mul_r(splat(8u32 as u32), v376);
																						v402 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v399, splat(5u32 as u32))));
																						v405 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v395, v402), 1);
																						v406 = cne_r(v405, splat(6u32 as u32));
																						v407 = ceq_r(v405, splat(6u32 as u32));
																						v409 = orr_r(v407, ceq_r(v405, splat(7u32 as u32)));
																						v410 = (v369 != 0u32);
																						if v410 {
																							v419 = and_r(ceq_r(v409, R([vdupq_n_u32(0); 2])), splat(1));
																							v424 = v419;
																							break 'b91;
																						} else {
																							v422 = and_r(ceq_r(v406, R([vdupq_n_u32(0); 2])), splat(1));
																							v424 = v422;
																							break 'b91;
																						}
																					}
																					v426 = cne_r(v424, R([vdupq_n_u32(0); 2]));
																					v427 = and_r(v395, v426);
																					v428 = orr_r(v393, v427);
																					v429 = bic_r(v395, v428);
																					v430 = bic_r(v429, v153);
																					v431 = any(&v430);
																					if v431 {
																						'b100: {
																							if v410 {
																								v435 = bsl_r(v430, v406, splat(if v410 { u32::MAX } else { 0 }));
																								v438 = v435;
																								break 'b100;
																							} else {
																								v438 = splat(if v410 { u32::MAX } else { 0 });
																								break 'b100;
																							}
																						}
																						'b103: {
																							v439 = v438;
																							v440 = and_r(v430, v439);
																							v441 = bic_r(v430, v439);
																							v442 = any(&v440);
																							if v442 {
																								v446 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v399, splat(6u32 as u32))));
																								{ let i = words2(v446); stj_u32(v440, v377, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								break 'b103;
																							} else {
																								break 'b103;
																							}
																						}
																						'b106: {
																							v452 = any(&v441);
																							if v452 {
																								v456 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v399, splat(3u32 as u32))));
																								{ let i = words2(v456); stj_u32(v441, v377, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								break 'b106;
																							} else {
																								break 'b106;
																							}
																						}
																						v463 = cne_r(v377, splat(268435455u32 as u32));
																						v464 = and_r(v430, v463);
																						v466 = bsl_r(v464, add_r(v377, splat(1u32 as u32)), v377);
																						v468 = bsl_w(v464, add64(v378, splat64(1u64 as u64)), v378);
																						(v413, v414) = (v466, v468);
																						break 'b88;
																					} else {
																						(v413, v414) = (v377, v378);
																						break 'b88;
																					}
																				} else {
																					(v413, v414) = (v377, v378);
																					break 'b88;
																				}
																			}
																			v415 = bic_r(v386, v153);
																			v416 = any(&v415);
																			if v416 {
																				v471 = bsl_r(v415, add_r(v376, splat(1u32 as u32)), v376);
																				(v375, v376, v377, v378) = (v415, v471, v413, v414);
																				continue 'l76;
																			} else {
																				(v381, v382) = (v413, v414);
																				break 'b81;
																			}
																		} else {
																			(v381, v382) = (v377, v378);
																			break 'b81;
																		}
																	} else {
																		(v381, v382) = (v377, v378);
																		break 'b81;
																	}
																}
																if v353 {
																	v474 = v369.wrapping_add(1u32);
																	if v353 {
																		if ((v474 < 2u32)) {
																			(v369, v370, v371) = (v474, v381, v382);
																			continue 'l75;
																		} else {
																			v339 = v382;
																			break 'b55;
																		}
																	} else {
																		v339 = v382;
																		break 'b55;
																	}
																} else {
																	v339 = v382;
																	break 'b55;
																}
															}
														}
													} else {
														v339 = v262;
														break 'b55;
													}
												} else {
													v339 = v262;
													break 'b55;
												}
											} else {
												v339 = v262;
												break 'b55;
											}
										}
										if v286 {
											v483 = bsl_r(v285, add_r(v261, splat(1u32 as u32)), v261);
											(v260, v261, v262) = (v285, v483, v339);
											continue 'l23;
										} else {
											v265 = v339;
											break 'b31;
										}
									}
								} else {
									v265 = v262;
									break 'b31;
								}
							} else {
								v265 = v262;
								break 'b31;
							}
						}
						v266 = bic_r(v152, v153);
						v267 = any(&v266);
						if v267 {
							v486 = v137.wrapping_add(344u64);
							v487 = (((v486 as u64)) as *const u64).read_unaligned();
							(((v486 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v487 as u64), v265))[last(&v266)] as u64));
							return ;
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
}

/// `ch_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9c0f73c37664dc86(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: R<4>;
	let mut v45: u32;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v58: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v59: R<2>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: u64;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla((cx.fp as u64).wrapping_add(8192), 368);
					v31 = lda_u32(v18, v23);
					v32 = fla((cx.fp as u64).wrapping_add(19968), 368);
					v33 = (l64(a0)[first(&v23) & 7] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words2(v31)[first(&v23) & 7] as u32);
						i95059990c2acfd4a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v23, a0, v40, 0u32, a1, 1u32, a2);
						v42 = fla((cx.fp as u64).wrapping_add(63488), 368);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v23, 368);
						break 'b8;
					} else {
						v45 = (words2(v31)[first(&v23) & 7] as u32);
						i1ccd86b5f1680346(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v23, v33, v45, 0u32, a1, 1u32, a2);
						v47 = fla((cx.fp as u64).wrapping_add(63488), 368);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v23, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v23, 368);
				v51 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v23, v30);
				(v53, v54, v55) = (v23, v51, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v56 = any(&v53);
						if v56 {
							v62 = cne_r(v54, splat(4294967295u32 as u32));
							v63 = and_r(v53, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v67 = lda_u32(v18, v63);
									v68 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v63, a0, v67, v54);
									v69 = fla((cx.fp as u64).wrapping_add(39168), 80);
									v70 = (l64(a0)[first(&v63) & 7] as u64);
									v72 = eq64(a0, splat64(v70 as u64));
									v73 = bic_r(v63, v72);
									v74 = any(&v73);
									if v74 {
										idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v63, a0, v68);
										v78 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v63, 80);
										break 'b17;
									} else {
										i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v63, v70, v68);
										v82 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v63, 80);
										break 'b17;
									}
								}
								'b22: {
									v85 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v63, v69, v54, splat(2u32 as u32));
									v86 = eq64(v85, a3);
									v87 = v86;
									v88 = and_r(v63, v87);
									v89 = any(&v88);
									if v89 {
										'b23: {
											v91 = lda_u32(v18, v88);
											v92 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v88, a0, v91, v54);
											v93 = (l64(a0)[first(&v88) & 7] as u64);
											v95 = eq64(a0, splat64(v93 as u64));
											v96 = bic_r(v88, v95);
											v97 = any(&v96);
											if v97 {
												idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v88, a0, v92);
												v109 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v88, 80);
												break 'b23;
											} else {
												i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v88, v93, v92);
												v113 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v88, 80);
												break 'b23;
											}
										}
										v116 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v88, v69, v54, splat(3u32 as u32));
										v118 = bsl_r(v88, eq64(v116, a4), v86);
										v100 = v118;
										break 'b22;
									} else {
										v100 = v86;
										break 'b22;
									}
								}
								v101 = v100;
								v102 = and_r(v63, v101);
								v104 = bsl_r(v102, add_r(v55, splat(1u32 as u32)), v55);
								v105 = bic_r(v63, v22);
								v106 = any(&v105);
								if v106 {
									v120 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v105, v30);
									v121 = bsl_r(v105, v120, v54);
									(v53, v54, v55) = (v105, v121, v104);
									continue 'l9;
								} else {
									v58 = v104;
									break 'b14;
								}
							} else {
								v58 = v55;
								break 'b14;
							}
						} else {
							v58 = v55;
							break 'b14;
						}
					}
					v59 = bsl_r(v23, v58, splat(0u32 as u32));
					v28 = v59;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i51f9ed9cd25605f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9c17c1cf007ebce6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i5009b1a4a1f7c55d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = if16157b06d0738c9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9c87e3b0fefc33d0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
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
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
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
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ord_a0`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9c8d90133ead23fa(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v18: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v42: R<4>;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(v14, cat_w(v11, R([vdupq_n_u32(0); 2])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v42 = bsl_w(v33, mul64(v14, splat64(16u64 as u64)), v14);
						(v13, v14, v15) = (v33, v42, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ccced7ddb52ab18(cx: Cx) {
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
	i6a7e6aeb8979bee5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ce71603fb7c3757(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<2>;
	let mut v32: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v44: u64;
	let mut v48: u64;
	let mut v55: u64;
	let mut v75: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v101: u64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v124: i32;
	let mut v125: u64;
	let mut v157: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v155: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v170: u64;
	let mut v160: u64;
	let mut v181: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v284: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v297: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v195: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v304: u64;
	let mut v366: u64;
	let mut v199: u64;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: u32;
	let mut v311: u32;
	let mut v314: u64;
	let mut v318: u64;
	let mut v321: u64;
	let mut v322: u64;
	let mut v328: u64;
	let mut v329: u32;
	let mut v332: u32;
	let mut v334: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v340: u32;
	let mut v342: u32;
	let mut v344: u32;
	let mut v347: u64;
	let mut v351: u64;
	let mut v354: u64;
	let mut v355: u64;
	let mut v362: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v375: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v380: u32;
	let mut v385: u64;
	let mut v386: u64;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: u32;
	let mut v393: u32;
	let mut v396: u64;
	let mut v400: u64;
	let mut v403: u64;
	let mut v404: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v416: u32;
	let mut v418: u32;
	let mut v421: u64;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v445: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u32;
	let mut v215: u32;
	let mut v218: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v235: bool;
	let mut v204: u64;
	let mut v452: u64;
	let mut v240: u64;
	let mut v205: bool;
	let mut v454: u32;
	let mut v456: u32;
	let mut v458: u32;
	let mut v461: u64;
	let mut v465: u64;
	let mut v468: u64;
	let mut v469: u64;
	let mut v475: u64;
	let mut v477: u64;
	let mut v249: u64;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v258: u64;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: u64;
	let mut v273: u64;
	let mut v244: u64;
	let mut v245: bool;
	'b3: {
		v8 = k;
		v32 = (a2 as u64);
		v35 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v39 as u64);
		v44 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v48 = 1u64.wrapping_shl(((((v39 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v40 >= 64u64)) as i32)) != (0i64 as i32))) {
			v55 = 18446744073709551615u64;
			break 'b3;
		} else {
			v55 = v48;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v35 == 0u32)) as i32)) != (0i64 as i32))) {
			v75 = v44;
			break 'b6;
		} else {
			v61 = a1.wrapping_add(48u32);
			v64 = (((a0.wrapping_add(((v61 as u64))) as u64)) as *const u32).read_unaligned();
			v66 = (((v64 as i32)) as u32);
			v67 = (18446744073709551608u64 as u32);
			v68 = (v61 & v67);
			v70 = v68.wrapping_add(v66.wrapping_mul(8u32));
			if ((((((v35 == 1u32)) as i32)) != (0i64 as i32))) {
				v77 = v32.wrapping_mul(v40);
				v79 = (v77.wrapping_shr(6u64 as u32) as u32);
				v81 = (((v77 as u32)) & 63u32);
				v83 = v70.wrapping_add(v79.wrapping_shl(3u32 as u32));
				v86 = (((a0.wrapping_add(((v83 as u64))) as u64)) as *const u64).read_unaligned();
				v90 = (((a0.wrapping_add(((v83.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v93 = v86.wrapping_shr(((((v81 & 63u32)) as u64)) as u32);
				v94 = v90.wrapping_shl(1u64 as u32);
				v101 = v44.wrapping_add(((((v93 | v94.wrapping_shl(((((63u32.wrapping_sub(v81) & 63u32)) as u64)) as u32))) & v55)));
				v75 = v101;
				break 'b6;
			} else {
				if ((((((v35 == 3u32)) as i32)) != (0i64 as i32))) {
					'b15: {
						v110 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
						v114 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
						v117 = ((((v110 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
						v118 = (v110 & 65535u64);
						v119 = v32.wrapping_mul(v117);
						v122 = v119.wrapping_add(v32.wrapping_mul(v118).wrapping_shr(16u64 as u32));
						v124 = (((v40 == 0u64)) as i32);
						v125 = v32.wrapping_mul(v40);
						if ((v124 != (0i64 as i32))) {
							v157 = 0u64;
							break 'b15;
						} else {
							v134 = (v125.wrapping_shr(6u64 as u32) as u32);
							v136 = (((v125 as u32)) & 63u32);
							v138 = v70.wrapping_add(v134.wrapping_shl(3u32 as u32));
							v141 = (((a0.wrapping_add(((v138 as u64))) as u64)) as *const u64).read_unaligned();
							v145 = (((a0.wrapping_add(((v138.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v148 = v141.wrapping_shr(((((v136 & 63u32)) as u64)) as u32);
							v149 = v145.wrapping_shl(1u64 as u32);
							v155 = (((v148 | v149.wrapping_shl(((((63u32.wrapping_sub(v136) & 63u32)) as u64)) as u32))) & v55);
							v157 = v155;
							break 'b15;
						}
					}
					v160 = v44.wrapping_add(v122).wrapping_add(v114).wrapping_add(v157);
					v75 = v160;
					break 'b6;
				} else {
					if ((((((v35 == 2u32)) as i32)) != (0i64 as i32))) {
						'b20: {
							v165 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as u64);
							v170 = 1u64.wrapping_shl(((((v165 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
							if ((((((v166 >= 64u64)) as i32)) != (0i64 as i32))) {
								v181 = 18446744073709551615u64;
								break 'b20;
							} else {
								v181 = v170;
								break 'b20;
							}
						}
						v185 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
						v186 = (v185 as u64);
						v187 = a1.wrapping_add(56u32);
						v190 = (((a0.wrapping_add(((v187 as u64))) as u64)) as *const u32).read_unaligned();
						v192 = (((v190 as i32)) as u32);
						v193 = (v187 & v67);
						v195 = v193.wrapping_add(v192.wrapping_mul(8u32));
						(v197, v198) = (v186, 0u64);
						'l25: loop {
							'b34: {
								v199 = v197.wrapping_sub(v198);
								if ((((((v199 > 1u64)) as i32)) != (0i64 as i32))) {
									'b36: {
										v208 = v198.wrapping_add(v199.wrapping_shr(1u64 as u32));
										v209 = v208.wrapping_mul(v166);
										v211 = (v209.wrapping_shr(6u64 as u32) as u32);
										v213 = (((v209 as u32)) & 63u32);
										v215 = v195.wrapping_add(v211.wrapping_shl(3u32 as u32));
										v218 = (((a0.wrapping_add(((v215 as u64))) as u64)) as *const u64).read_unaligned();
										v222 = (((a0.wrapping_add(((v215.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v225 = v218.wrapping_shr(((((v213 & 63u32)) as u64)) as u32);
										v226 = v222.wrapping_shl(1u64 as u32);
										v235 = (((((((((v225 | v226.wrapping_shl(((((63u32.wrapping_sub(v213) & 63u32)) as u64)) as u32))) & v181)) <= v32)) as i32)) != (0i64 as i32));
										if v235 {
											v240 = v208;
											break 'b36;
										} else {
											v240 = v198;
											break 'b36;
										}
									}
									'b41: {
										if v235 {
											v244 = v197;
											break 'b41;
										} else {
											v244 = v208;
											break 'b41;
										}
									}
									v245 = any(&v8);
									if v245 {
										(v197, v198) = (v244, v240);
										continue 'l25;
									} else {
										v204 = 0u64;
										break 'b34;
									}
								} else {
									v204 = v198;
									break 'b34;
								}
							}
							v205 = any(&v8);
							if v205 {
								v249 = v204.wrapping_mul(v40);
								v251 = (v249.wrapping_shr(6u64 as u32) as u32);
								v253 = (((v249 as u32)) & 63u32);
								v255 = v70.wrapping_add(v251.wrapping_shl(3u32 as u32));
								v258 = (((a0.wrapping_add(((v255 as u64))) as u64)) as *const u64).read_unaligned();
								v262 = (((a0.wrapping_add(((v255.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v265 = v258.wrapping_shr(((((v253 & 63u32)) as u64)) as u32);
								v266 = v262.wrapping_shl(1u64 as u32);
								v273 = v44.wrapping_add(((((v265 | v266.wrapping_shl(((((63u32.wrapping_sub(v253) & 63u32)) as u64)) as u32))) & v55)));
								v75 = v273;
								break 'b6;
							} else {
								v75 = 0u64;
								break 'b6;
							}
						}
					} else {
						if ((((((v35 == 5u32)) as i32)) != (0i64 as i32))) {
							'b26: {
								v279 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v280 = (v279 as u64);
								v284 = 1u64.wrapping_shl(((((v279 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v280 >= 64u64)) as i32)) != (0i64 as i32))) {
									v304 = 18446744073709551615u64;
									break 'b26;
								} else {
									v304 = v284;
									break 'b26;
								}
							}
							v305 = v32.wrapping_mul(v280);
							v307 = (v305.wrapping_shr(6u64 as u32) as u32);
							v309 = (((v305 as u32)) & 63u32);
							v311 = v70.wrapping_add(v307.wrapping_shl(3u32 as u32));
							v314 = (((a0.wrapping_add(((v311 as u64))) as u64)) as *const u64).read_unaligned();
							v318 = (((a0.wrapping_add(((v311.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v321 = v314.wrapping_shr(((((v309 & 63u32)) as u64)) as u32);
							v322 = v318.wrapping_shl(1u64 as u32);
							v328 = (((v321 | v322.wrapping_shl(((((63u32.wrapping_sub(v309) & 63u32)) as u64)) as u32))) & v304);
							v329 = a1.wrapping_add(56u32);
							v332 = (((a0.wrapping_add(((v329 as u64))) as u64)) as *const u32).read_unaligned();
							v334 = (((v332 as i32)) as u32);
							v335 = (v329 & v67);
							v337 = v335.wrapping_add(v334.wrapping_mul(8u32));
							v338 = v328.wrapping_mul(v40);
							v340 = (v338.wrapping_shr(6u64 as u32) as u32);
							v342 = (((v338 as u32)) & 63u32);
							v344 = v337.wrapping_add(v340.wrapping_shl(3u32 as u32));
							v347 = (((a0.wrapping_add(((v344 as u64))) as u64)) as *const u64).read_unaligned();
							v351 = (((a0.wrapping_add(((v344.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v354 = v347.wrapping_shr(((((v342 & 63u32)) as u64)) as u32);
							v355 = v351.wrapping_shl(1u64 as u32);
							v362 = v44.wrapping_add(((((v354 | v355.wrapping_shl(((((63u32.wrapping_sub(v342) & 63u32)) as u64)) as u32))) & v55)));
							v75 = v362;
							break 'b6;
						} else {
							'b27: {
								v292 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v293 = (v292 as u64);
								v297 = 1u64.wrapping_shl(((((v292 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v293 >= 64u64)) as i32)) != (0i64 as i32))) {
									v366 = 18446744073709551615u64;
									break 'b27;
								} else {
									v366 = v297;
									break 'b27;
								}
							}
							'b35: {
								v370 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
								v371 = (v370 as u64);
								v372 = a1.wrapping_add(56u32);
								v375 = (((a0.wrapping_add(((v372 as u64))) as u64)) as *const u32).read_unaligned();
								v377 = (((v375 as i32)) as u32);
								v378 = (v372 & v67);
								v380 = v378.wrapping_add(v377.wrapping_mul(8u32));
								v385 = v371.wrapping_mul(v40).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
								v386 = v32.wrapping_shr(7u64 as u32);
								v387 = v386.wrapping_mul(v40);
								v389 = (v387.wrapping_shr(6u64 as u32) as u32);
								v391 = (((v387 as u32)) & 63u32);
								v393 = v380.wrapping_add(v389.wrapping_shl(3u32 as u32));
								v396 = (((a0.wrapping_add(((v393 as u64))) as u64)) as *const u64).read_unaligned();
								v400 = (((a0.wrapping_add(((v393.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v403 = v396.wrapping_shr(((((v391 & 63u32)) as u64)) as u32);
								v404 = v400.wrapping_shl(1u64 as u32);
								v410 = (((v403 | v404.wrapping_shl(((((63u32.wrapping_sub(v391) & 63u32)) as u64)) as u32))) & v55);
								v412 = v385.wrapping_add(v386.wrapping_mul(v293));
								v414 = (v412.wrapping_shr(6u64 as u32) as u32);
								v416 = (((v412 as u32)) & 63u32);
								v418 = v380.wrapping_add(v414.wrapping_shl(3u32 as u32));
								v421 = (((a0.wrapping_add(((v418 as u64))) as u64)) as *const u64).read_unaligned();
								v425 = (((a0.wrapping_add(((v418.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v428 = v421.wrapping_shr(((((v416 & 63u32)) as u64)) as u32);
								v429 = v425.wrapping_shl(1u64 as u32);
								v435 = (((v428 | v429.wrapping_shl(((((63u32.wrapping_sub(v416) & 63u32)) as u64)) as u32))) & v366);
								v436 = (v435 & 127u64);
								v437 = v435.wrapping_shr(7u64 as u32);
								v440 = v437.wrapping_add((((v32 & 127u64)).wrapping_mul(v436)));
								v445 = 1u64.wrapping_shl(((((((v436 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v436 >= 64u64)) as i32)) != (0i64 as i32))) {
									v452 = 18446744073709551615u64;
									break 'b35;
								} else {
									v452 = v445;
									break 'b35;
								}
							}
							v454 = (v440.wrapping_shr(6u64 as u32) as u32);
							v456 = (((v440 as u32)) & 63u32);
							v458 = v70.wrapping_add(v454.wrapping_shl(3u32 as u32));
							v461 = (((a0.wrapping_add(((v458 as u64))) as u64)) as *const u64).read_unaligned();
							v465 = (((a0.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v468 = v461.wrapping_shr(((((v456 & 63u32)) as u64)) as u32);
							v469 = v465.wrapping_shl(1u64 as u32);
							v475 = (((v468 | v469.wrapping_shl(((((63u32.wrapping_sub(v456) & 63u32)) as u64)) as u32))) & v452);
							v477 = v44.wrapping_add(v410).wrapping_add(v475);
							v75 = v477;
							break 'b6;
						}
					}
				}
			}
		}
	}
	return v75;
}

/// `wv_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9d3405895b4cec2d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, splat(0u32 as u32), v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, a2);
					v42 = and_r(v39, clt_r(v35, v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v59 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v59, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i4a45509ffb15e018(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

