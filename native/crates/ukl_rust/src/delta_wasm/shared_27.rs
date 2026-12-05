//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `clif_rel_group_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5e616ca17e43c856(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5e74120d9c1d36eb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v111: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			v111 = (((v68.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v111.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v117 = v65.wrapping_add(8u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, v118);
				v121 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v123 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, ((v121 as u32)));
				i49d3670a81770050(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v119, v123);
				v125 = (((v117 as u64)) as *const u32).read_unaligned();
				v126 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, v125);
				v127 = (((v51 as u64)) as *const u64).read_unaligned();
				v128 = (((v117 as u64)) as *const u32).read_unaligned();
				v129 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v127, v128);
				v131 = (((v129.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v126, v131);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_free_count`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5ed206230d679c95(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5f16e29f74b9573b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = ie82babbb818de625(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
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

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5fa8c407e0023c38(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i78836424c7e6384e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5fcb11817a58654e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<4> {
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

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5fdfbce2523a8f3b(cx: Cx) {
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
	i026a1b5b22b60600(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5ff0d0486b90c83a(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u32;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v44: bool;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = (l64(a0)[first(&v3) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			'b8: {
				v23 = (a4 as u32);
				v27 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v31 = cne_r(and_r(ne64(v27, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v32 = and_r(v3, v31);
				v33 = bic_r(v3, v31);
				v34 = any(&v32);
				if v34 {
					'b10: {
						v40 = bsl_r(v32, splat(a1 as u32), splat(0u32 as u32));
						if v34 {
							(v46, v47, v48, v49, v50, v51) = (v32, v40, splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v55 = lda_u32(add64(a0, cat_w(add_r(v47, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
									v59 = lda_u64(add64(a0, cat_w(add_r(v47, splat(144u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
									v60 = bsl_w(v46, v59, v48);
									v62 = and_r(clt_r(a2, v55), splat(1));
									v69 = cne_r(and_r(and_r(v62, and_r(ne64(v60, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v70 = and_r(v46, v69);
									v71 = bic_r(v46, v69);
									v72 = any(&v70);
									if v72 {
										v82 = lda_u32(add64(a0, cat_w(add_r(v47, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v85 = cne_r(and_r(v82, splat(64u32 as u32)), splat(0u32 as u32));
										v86 = bic_r(v70, v85);
										v87 = bsl_r(v86, v47, splat(v23 as u32));
										v89 = add_r(v87, (lo::<2, 4>(v60)));
										v93 = lda_u64(add64(a0, cat_w(add_r(v47, splat(152u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v97 = lda_u32(add64(a0, cat_w(add_r(v47, splat(160u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v99 = and_r(ne64(v93, splat64(0u64 as u64)), splat(1));
										v103 = and_r(and_r(v99, and_r(clt_r(a2, v97), splat(1))), splat(0xff));
										v105 = add_r(v47, (lo::<2, 4>(v93)));
										v108 = cne_r(v103, splat((0i64 as i32) as u32));
										v109 = bic_r(v70, v108);
										v111 = bsl_r(v70, bsl_r(v109, v89, v105), v47);
										v114 = v111;
										break 'b17;
									} else {
										v114 = v47;
										break 'b17;
									}
								}
								v115 = bsl_r(v71, v114, v49);
								v116 = bsl_r(v71, v55, v50);
								v117 = orr_r(v51, v71);
								v118 = bic_r(v46, v117);
								v119 = any(&v118);
								if v119 {
									(v46, v47, v48, v49, v50, v51) = (v118, v114, v60, v115, v116, v117);
									continue 'l9;
								} else {
									(v74, v75) = (v116, v115);
									break 'b10;
								}
							}
						} else {
							(v74, v75) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v34 {
						v123 = sub_r(a2, v74);
						v125 = i0eefeaf3cd60357e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v32, a0, add_r(v75, splat(40u32 as u32)), v123, a3);
						v126 = bsl_w(v32, v125, splat64(0u64 as u64));
						v43 = v126;
						break 'b8;
					} else {
						v43 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v43 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v44 = any(&v33);
			if v44 {
				v132 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v33);
				v133 = sub_r(a2, v132);
				v135 = i0eefeaf3cd60357e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, splat(a1.wrapping_add(40u32) as u32), v133, a3);
				v136 = bsl_w(v33, v135, v43);
				v38 = v136;
				break 'b5;
			} else {
				v38 = v43;
				break 'b5;
			}
		} else {
			v36 = i89a02264045b524f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, a1, a2, a3, a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `k0_walk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i603bbc2144e77ab2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v57: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: u64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v178: i64;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v276: i64;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v287: bool;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v314: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v374: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v347: i64;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: R<4>;
	let mut v409: i64;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v600: i64;
	let mut v601: R<4>;
	let mut v602: i64;
	let mut v604: i64;
	let mut v605: R<4>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v613: bool;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v460: bool;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: u32;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v473: i64;
	let mut v474: R<4>;
	let mut v475: i64;
	let mut v477: i64;
	let mut v478: R<4>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v583: i64;
	let mut v584: R<4>;
	let mut v585: i64;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v643: i64;
	let mut v644: R<4>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v519: i64;
	let mut v520: R<4>;
	let mut v521: i64;
	let mut v523: i64;
	let mut v524: R<4>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v532: bool;
	let mut v661: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v544: u32;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v562: i64;
	let mut v563: R<4>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v580: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v53 = i19525a376fc70ac6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if v53 {
			v55 = i351cf65fa9db5ad7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = i10f22890ddac03e1(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v1, a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v11);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = ia1b673dd59fafaa7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v66, v72, v73, v74, splat(a2 as u32));
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = iada6992b29ec8218(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v94, a0, v79);
								v103 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i94ac3d0476f28de2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v112, a0, a2, v79);
									v117 = bsl_r(v112, v116, v79);
									(v78, v79, v80, v81) = (v112, v117, v111, v109);
									continue 'l9;
								} else {
									(v84, v85) = (v111, v109);
									break 'b14;
								}
							} else {
								(v84, v85) = (v80, v81);
								break 'b14;
							}
						} else {
							(v84, v85) = (v80, v81);
							break 'b14;
						}
					}
					'b19: {
						v86 = bic_r(v66, v67);
						v88 = cne_r(v84, splat(1u32 as u32));
						v89 = and_r(v86, v88);
						v90 = any(&v89);
						if v90 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v121 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v122 = orr_r(v67, v89);
							(v125, v126) = (v122, v121);
							break 'b19;
						} else {
							(v125, v126) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v127 = bic_r(v86, v125);
					v128 = any(&v127);
					if v128 {
						'b24: {
							v130 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v127, a0, v85, 29u32);
							v132 = cne_r(v130, splat(4294967295u32 as u32));
							v133 = and_r(v127, v132);
							v134 = any(&v133);
							if v134 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(v85)[last(&v133)] as u32));
								v138 = bsl_r(v133, splat(6u32 as u32), v126);
								v139 = orr_r(v125, v133);
								(v142, v143) = (v139, v138);
								break 'b24;
							} else {
								(v142, v143) = (v125, v126);
								break 'b24;
							}
						}
						v144 = bic_r(v127, v142);
						v145 = any(&v144);
						if v145 {
							'b29: {
								v147 = i31fb2962b51155dc(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v144, a0, a2, 28u32);
								v149 = cne_r(v147, splat(4294967295u32 as u32));
								v150 = and_r(v144, v149);
								v151 = any(&v150);
								if v151 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v155 = bsl_r(v150, splat(7u32 as u32), v143);
									v156 = orr_r(v142, v150);
									(v159, v160) = (v156, v155);
									break 'b29;
								} else {
									(v159, v160) = (v142, v143);
									break 'b29;
								}
							}
							v161 = bic_r(v144, v159);
							v162 = any(&v161);
							if v162 {
								v164 = (cx.fp as u64).wrapping_add(1792);
								v165 = id6b1083ab6553545(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v161, a0, v85, v164, a3);
								v167 = cne_r(v165, splat(4294967295u32 as u32));
								v168 = and_r(v161, v167);
								v169 = bsl_r(v168, v165, v160);
								v170 = orr_r(v159, v168);
								v171 = bic_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b36: {
										v175 = a0.wrapping_add(176u64);
										v176 = (((v175 as u64)) as *const i64).read_unaligned();
										v177 = (a2 as i64);
										v178 = (((v164 as u64)) as *const i64).read_unaligned();
										ieea2415d8581206c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a1, 0u32, splat64(v176 as u64), splat64(v177 as u64), splat64(v178 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v180 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a0, v85, 30u32);
										v182 = cne_r(v180, splat(4294967295u32 as u32));
										v183 = and_r(v171, v182);
										v184 = any(&v183);
										if v184 {
											v187 = ic3ba391d408784e6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v183, a0, a1, a2, (-1i64 as i32), v180, a3);
											v189 = cne_r(v187, splat(4294967295u32 as u32));
											v190 = and_r(v183, v189);
											v191 = bsl_r(v190, v187, v169);
											v192 = orr_r(v170, v190);
											(v195, v196) = (v192, v191);
											break 'b36;
										} else {
											(v195, v196) = (v170, v169);
											break 'b36;
										}
									}
									v197 = bic_r(v171, v195);
									v198 = any(&v197);
									if v198 {
										v200 = i31fb2962b51155dc(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v197, a0, a2, 27u32);
										v202 = ceq_r(v200, splat(4294967295u32 as u32));
										v203 = and_r(v197, v202);
										v204 = bsl_r(v203, splat(4294967295u32 as u32), v196);
										v205 = orr_r(v195, v203);
										v206 = bic_r(v197, v205);
										v207 = any(&v206);
										if v207 {
											'b43: {
												v210 = iada6992b29ec8218(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v206, a0, v200);
												v213 = cne_r(and_r(v210, splat(65535u32 as u32)), splat(23u32 as u32));
												v214 = and_r(v206, v213);
												v215 = any(&v214);
												if v215 {
													(((a3 as u64)) as *mut u32).write_unaligned((words2(v200)[last(&v214)] as u32));
													v219 = bsl_r(v214, splat(8u32 as u32), v204);
													v220 = orr_r(v205, v214);
													(v223, v224) = (v220, v219);
													break 'b43;
												} else {
													(v223, v224) = (v205, v204);
													break 'b43;
												}
											}
											v225 = bic_r(v206, v223);
											v226 = any(&v225);
											if v226 {
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = (((v71 as u64)) as *const u64).read_unaligned();
												v230 = ia1b673dd59fafaa7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v225, v228, v73, v229, v200);
												(v233, v234, v235, v236, v237) = (v225, v230, v223, splat((0i64 as i32) as u32), v224);
												'l46: loop {
													'b51: {
														v238 = any(&v233);
														if v238 {
															v246 = cne_r(v234, splat(4294967295u32 as u32));
															v247 = and_r(v233, v246);
															v248 = any(&v247);
															if v248 {
																'b56: {
																	v251 = i149c42b8a462d8aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v247, a0, v234);
																	v253 = ceq_r(v251, R([vdupq_n_u32(0); 2]));
																	v254 = and_r(v247, v253);
																	v255 = bic_r(v247, v254);
																	v256 = bic_r(v255, v235);
																	v257 = any(&v256);
																	if v257 {
																		'b57: {
																			v260 = iada6992b29ec8218(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v256, a0, v234);
																			v261 = and_r(v260, splat(65535u32 as u32));
																			v263 = ceq_r(v261, splat(25u32 as u32));
																			v264 = and_r(v256, v263);
																			v265 = bic_r(v256, v263);
																			v266 = any(&v264);
																			if v266 {
																				v276 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v277 = i80b50f991fd08da0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v264, a0, a1, a2, v236, v276, v234, a3);
																				v279 = cne_r(v277, splat(4294967295u32 as u32));
																				v280 = and_r(v264, v279);
																				v281 = bsl_r(v280, v277, v237);
																				v282 = orr_r(v235, v280);
																				(v285, v286) = (v281, v282);
																				break 'b57;
																			} else {
																				(v285, v286) = (v237, v235);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v287 = any(&v265);
																			if v287 {
																				'b67: {
																					v290 = ceq_r(v261, splat(26u32 as u32));
																					v291 = and_r(v265, v290);
																					v292 = bic_r(v265, v290);
																					v293 = any(&v291);
																					if v293 {
																						'b68: {
																							v305 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v291, a0, v234, 33u32);
																							v307 = ceq_r(v305, splat(4294967295u32 as u32));
																							v308 = and_r(v291, v307);
																							v309 = any(&v308);
																							if v309 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v308)] as u32));
																								v317 = bsl_r(v308, splat(9u32 as u32), v285);
																								v318 = orr_r(v286, v308);
																								(v321, v322) = (v318, v317);
																								break 'b68;
																							} else {
																								(v321, v322) = (v286, v285);
																								break 'b68;
																							}
																						}
																						v323 = bic_r(v291, v254);
																						v324 = bic_r(v323, v321);
																						v325 = any(&v324);
																						if v325 {
																							'b80: {
																								v327 = iada6992b29ec8218(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v324, a0, v305);
																								v330 = cne_r(and_r(v327, splat(65535u32 as u32)), splat(25u32 as u32));
																								v331 = and_r(v324, v330);
																								v332 = any(&v331);
																								if v332 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v305)[last(&v331)] as u32));
																									v336 = bsl_r(v331, splat(10u32 as u32), v322);
																									v337 = orr_r(v321, v331);
																									(v340, v341) = (v337, v336);
																									break 'b80;
																								} else {
																									(v340, v341) = (v321, v322);
																									break 'b80;
																								}
																							}
																							v342 = bic_r(v324, v254);
																							v343 = bic_r(v342, v340);
																							v344 = any(&v343);
																							if v344 {
																								v347 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v348 = i80b50f991fd08da0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v343, a0, a1, a2, v236, v347, v305, a3);
																								v350 = cne_r(v348, splat(4294967295u32 as u32));
																								v351 = and_r(v343, v350);
																								v352 = bsl_r(v351, v348, v341);
																								v353 = orr_r(v340, v351);
																								(v312, v313) = (v352, v353);
																								break 'b67;
																							} else {
																								(v312, v313) = (v341, v340);
																								break 'b67;
																							}
																						} else {
																							(v312, v313) = (v322, v321);
																							break 'b67;
																						}
																					} else {
																						(v312, v313) = (v285, v286);
																						break 'b67;
																					}
																				}
																				v314 = any(&v292);
																				if v314 {
																					'b79: {
																						v357 = ceq_r(v261, splat(27u32 as u32));
																						v358 = and_r(v292, v357);
																						v359 = bic_r(v292, v357);
																						v360 = any(&v358);
																						if v360 {
																							'b81: {
																								v363 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v358, a0, v234, 35u32);
																								v365 = ceq_r(v363, splat(4294967295u32 as u32));
																								v366 = and_r(v358, v365);
																								v367 = any(&v366);
																								if v367 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v366)] as u32));
																									v377 = bsl_r(v366, splat(11u32 as u32), v312);
																									v378 = orr_r(v313, v366);
																									(v381, v382) = (v378, v377);
																									break 'b81;
																								} else {
																									(v381, v382) = (v313, v312);
																									break 'b81;
																								}
																							}
																							v383 = bic_r(v358, v254);
																							v384 = bic_r(v383, v381);
																							v385 = any(&v384);
																							if v385 {
																								'b90: {
																									v387 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v384, a0, v234, 36u32);
																									v389 = ceq_r(v387, splat(4294967295u32 as u32));
																									v390 = bic_r(v384, v389);
																									v391 = any(&v390);
																									if v391 {
																										v394 = iada6992b29ec8218(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v390, a0, v387);
																										v396 = bsl_r(v390, and_r(v394, splat(65535u32 as u32)), splat(0u32 as u32));
																										v399 = v396;
																										break 'b90;
																									} else {
																										v399 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v400 = ceq_r(v399, splat(31u32 as u32));
																									v402 = orr_r(v400, ceq_r(v399, splat(32u32 as u32)));
																									v403 = v402;
																									v404 = and_r(v384, v403);
																									v405 = any(&v404);
																									if v405 {
																										v407 = idef298d89e431975(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v404, a0, v363);
																										v409 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v411 = bsl_r(v404, eq64(v407, splat64(v409 as u64)), v402);
																										v414 = v411;
																										break 'b93;
																									} else {
																										v414 = v402;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v415 = v414;
																									v416 = and_r(v384, v415);
																									v417 = any(&v416);
																									if v417 {
																										'b99: {
																											v419 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v416, a0, v234, 34u32);
																											v421 = ceq_r(v419, splat(4294967295u32 as u32));
																											v422 = and_r(v416, v421);
																											v423 = any(&v422);
																											if v423 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v422)] as u32));
																												v435 = bsl_r(v422, splat(12u32 as u32), v382);
																												v436 = orr_r(v381, v422);
																												(v439, v440) = (v436, v435);
																												break 'b99;
																											} else {
																												(v439, v440) = (v381, v382);
																												break 'b99;
																											}
																										}
																										v441 = bic_r(v416, v254);
																										v442 = bic_r(v441, v439);
																										v443 = any(&v442);
																										if v443 {
																											'b111: {
																												v445 = v400;
																												v446 = and_r(v442, v445);
																												v447 = bic_r(v442, v445);
																												v448 = any(&v446);
																												if v448 {
																													'b114: {
																														v451 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v446, a0, v387, 39u32);
																														v453 = ceq_r(v451, splat(4294967295u32 as u32));
																														v454 = and_r(v446, v453);
																														v455 = any(&v454);
																														if v455 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v454)] as u32));
																															v463 = bsl_r(v454, splat(16u32 as u32), v440);
																															v464 = orr_r(v439, v454);
																															(v467, v468) = (v464, v463);
																															break 'b114;
																														} else {
																															(v467, v468) = (v439, v440);
																															break 'b114;
																														}
																													}
																													v469 = bic_r(v446, v254);
																													v470 = bic_r(v469, v467);
																													v471 = any(&v470);
																													if v471 {
																														v473 = (((v175 as u64)) as *const i64).read_unaligned();
																														v474 = sx64(v236);
																														v475 = ((-1i64 as i32) as i64);
																														v477 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v478 = idef298d89e431975(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v451);
																														ic26d3f949377360c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a1, 1u32, v473, v177, v474, v475, v477, v478);
																														v480 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v387, 30u32);
																														v482 = cne_r(v480, splat(4294967295u32 as u32));
																														v483 = and_r(v470, v482);
																														v484 = any(&v483);
																														if v484 {
																															v487 = ibd22e2bf199a5deb(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v483, a0, a1, a2, v236, v480, a3);
																															v489 = cne_r(v487, splat(4294967295u32 as u32));
																															v490 = and_r(v483, v489);
																															v491 = bsl_r(v490, v487, v468);
																															v492 = orr_r(v467, v490);
																															(v458, v459) = (v491, v492);
																															break 'b111;
																														} else {
																															(v458, v459) = (v468, v467);
																															break 'b111;
																														}
																													} else {
																														(v458, v459) = (v468, v467);
																														break 'b111;
																													}
																												} else {
																													(v458, v459) = (v440, v439);
																													break 'b111;
																												}
																											}
																											'b123: {
																												v460 = any(&v447);
																												if v460 {
																													'b127: {
																														v495 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v447, a0, v387, 35u32);
																														v497 = ceq_r(v495, splat(4294967295u32 as u32));
																														v498 = and_r(v447, v497);
																														v499 = any(&v498);
																														if v499 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v498)] as u32));
																															v509 = bsl_r(v498, splat(17u32 as u32), v458);
																															v510 = orr_r(v459, v498);
																															(v513, v514) = (v510, v509);
																															break 'b127;
																														} else {
																															(v513, v514) = (v459, v458);
																															break 'b127;
																														}
																													}
																													v515 = bic_r(v447, v254);
																													v516 = bic_r(v515, v513);
																													v517 = any(&v516);
																													if v517 {
																														v519 = (((v175 as u64)) as *const i64).read_unaligned();
																														v520 = sx64(v236);
																														v521 = ((-1i64 as i32) as i64);
																														v523 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v524 = idef298d89e431975(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a0, v495);
																														ic26d3f949377360c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a1, 1u32, v519, v177, v520, v521, v523, v524);
																														(v528, v529, v530, v531) = (v516, splat(0u32 as u32), v514, v513);
																														'l135: loop {
																															v532 = any(&v528);
																															if v532 {
																																v535 = clt_r(v529, splat(2u32 as u32));
																																v536 = and_r(v528, v535);
																																v537 = any(&v536);
																																if v537 {
																																	'b144: {
																																		v541 = ceq_r(v529, splat(0u32 as u32));
																																		v542 = bic_r(v536, v541);
																																		v544 = (words2(bsl_r(v542, splat(36u32 as u32), splat(34u32 as u32)))[first(&v536) & 7] as u32);
																																		v545 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v536, a0, v387, v544);
																																		v547 = ceq_r(v545, splat(4294967295u32 as u32));
																																		v548 = and_r(v536, v547);
																																		v549 = any(&v548);
																																		if v549 {
																																			(((a3 as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v548)] as u32));
																																			v553 = bsl_r(v548, splat(18u32 as u32), v530);
																																			v554 = orr_r(v531, v548);
																																			(v557, v558) = (v554, v553);
																																			break 'b144;
																																		} else {
																																			(v557, v558) = (v531, v530);
																																			break 'b144;
																																		}
																																	}
																																	'b147: {
																																		v559 = bic_r(v536, v557);
																																		v560 = any(&v559);
																																		if v560 {
																																			v562 = (((v175 as u64)) as *const i64).read_unaligned();
																																			v563 = cat_w(v529, R([vdupq_n_u32(0); 2]));
																																			i4b36d70697846903(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a1, 2u32, v562, v177, v520, v521, v563, cat_w(v545, R([vdupq_n_u32(0); 2])));
																																			v566 = i78252090dc3a3538(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a0, a1, v545, a3);
																																			v568 = cne_r(v566, splat(4294967295u32 as u32));
																																			v569 = and_r(v559, v568);
																																			v570 = bsl_r(v569, v566, v558);
																																			v571 = orr_r(v557, v569);
																																			(v574, v575) = (v571, v570);
																																			break 'b147;
																																		} else {
																																			(v574, v575) = (v557, v558);
																																			break 'b147;
																																		}
																																	}
																																	v576 = bic_r(v536, v574);
																																	v577 = any(&v576);
																																	if v577 {
																																		v580 = bsl_r(v576, add_r(v529, splat(1u32 as u32)), v529);
																																		(v528, v529, v530, v531) = (v576, v580, v575, v574);
																																		continue 'l135;
																																	} else {
																																		(v502, v503) = (v574, v575);
																																		break 'b123;
																																	}
																																} else {
																																	(v502, v503) = (v531, v530);
																																	break 'b123;
																																}
																															} else {
																																(v502, v503) = (v531, v530);
																																break 'b123;
																															}
																														}
																													} else {
																														(v502, v503) = (v513, v514);
																														break 'b123;
																													}
																												} else {
																													(v502, v503) = (v459, v458);
																													break 'b123;
																												}
																											}
																											v504 = bic_r(v442, v254);
																											v505 = bic_r(v504, v502);
																											v506 = any(&v505);
																											if v506 {
																												v583 = (((v175 as u64)) as *const i64).read_unaligned();
																												v584 = sx64(v236);
																												v585 = ((-1i64 as i32) as i64);
																												ic26d3f949377360c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a1, 2u32, v583, v177, v584, v585, v585, cat_w(v419, R([vdupq_n_u32(0); 2])));
																												v588 = i78252090dc3a3538(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a0, a1, v419, a3);
																												v590 = cne_r(v588, splat(4294967295u32 as u32));
																												v591 = and_r(v505, v590);
																												v592 = bsl_r(v591, v588, v503);
																												v593 = orr_r(v502, v591);
																												v594 = bic_r(v505, v593);
																												v596 = bsl_r(v594, add_r(v236, splat((1i64 as i32) as u32)), v236);
																												v597 = orr_r(v254, v594);
																												(v426, v427, v428, v429) = (v597, v593, v596, v592);
																												break 'b98;
																											} else {
																												(v426, v427, v428, v429) = (v254, v502, v236, v503);
																												break 'b98;
																											}
																										} else {
																											(v426, v427, v428, v429) = (v254, v439, v236, v440);
																											break 'b98;
																										}
																									} else {
																										(v426, v427, v428, v429) = (v254, v381, v236, v382);
																										break 'b98;
																									}
																								}
																								v430 = bic_r(v384, v426);
																								v431 = bic_r(v430, v427);
																								v432 = any(&v431);
																								if v432 {
																									v600 = (((v175 as u64)) as *const i64).read_unaligned();
																									v601 = sx64(v428);
																									v602 = ((-1i64 as i32) as i64);
																									v604 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v605 = idef298d89e431975(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a0, v363);
																									ic26d3f949377360c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a1, 1u32, v600, v177, v601, v602, v604, v605);
																									(v609, v610, v611, v612) = (v431, splat(0u32 as u32), v429, v427);
																									'l104: loop {
																										v613 = any(&v609);
																										if v613 {
																											v616 = clt_r(v610, splat(2u32 as u32));
																											v617 = and_r(v609, v616);
																											v618 = any(&v617);
																											if v618 {
																												'b124: {
																													v622 = ceq_r(v610, splat(0u32 as u32));
																													v623 = bic_r(v617, v622);
																													v625 = (words2(bsl_r(v623, splat(36u32 as u32), splat(34u32 as u32)))[first(&v617) & 7] as u32);
																													v626 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v617, a0, v234, v625);
																													v628 = ceq_r(v626, splat(4294967295u32 as u32));
																													v629 = and_r(v617, v628);
																													v630 = any(&v629);
																													if v630 {
																														(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v629)] as u32));
																														v634 = bsl_r(v629, splat(12u32 as u32), v611);
																														v635 = orr_r(v612, v629);
																														(v638, v639) = (v635, v634);
																														break 'b124;
																													} else {
																														(v638, v639) = (v612, v611);
																														break 'b124;
																													}
																												}
																												'b134: {
																													v640 = bic_r(v617, v638);
																													v641 = any(&v640);
																													if v641 {
																														v643 = (((v175 as u64)) as *const i64).read_unaligned();
																														v644 = cat_w(v610, R([vdupq_n_u32(0); 2]));
																														i4b36d70697846903(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a1, 2u32, v643, v177, v601, v602, v644, cat_w(v626, R([vdupq_n_u32(0); 2])));
																														v647 = i78252090dc3a3538(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a0, a1, v626, a3);
																														v649 = cne_r(v647, splat(4294967295u32 as u32));
																														v650 = and_r(v640, v649);
																														v651 = bsl_r(v650, v647, v639);
																														v652 = orr_r(v638, v650);
																														(v655, v656) = (v652, v651);
																														break 'b134;
																													} else {
																														(v655, v656) = (v638, v639);
																														break 'b134;
																													}
																												}
																												v657 = bic_r(v617, v655);
																												v658 = any(&v657);
																												if v658 {
																													v661 = bsl_r(v657, add_r(v610, splat(1u32 as u32)), v610);
																													(v609, v610, v611, v612) = (v657, v661, v656, v655);
																													continue 'l104;
																												} else {
																													(v370, v371, v372, v373) = (v426, v656, v655, v428);
																													break 'b79;
																												}
																											} else {
																												(v370, v371, v372, v373) = (v426, v611, v612, v428);
																												break 'b79;
																											}
																										} else {
																											(v370, v371, v372, v373) = (v426, v611, v612, v428);
																											break 'b79;
																										}
																									}
																								} else {
																									(v370, v371, v372, v373) = (v426, v429, v427, v428);
																									break 'b79;
																								}
																							} else {
																								(v370, v371, v372, v373) = (v254, v382, v381, v236);
																								break 'b79;
																							}
																						} else {
																							(v370, v371, v372, v373) = (v254, v312, v313, v236);
																							break 'b79;
																						}
																					}
																					v374 = any(&v359);
																					if v374 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words2(v234)[last(&v359)] as u32));
																						v665 = bsl_r(v359, splat(13u32 as u32), v371);
																						v666 = orr_r(v372, v359);
																						(v296, v297, v298, v299) = (v370, v666, v373, v665);
																						break 'b64;
																					} else {
																						(v296, v297, v298, v299) = (v370, v372, v373, v371);
																						break 'b64;
																					}
																				} else {
																					(v296, v297, v298, v299) = (v254, v313, v236, v312);
																					break 'b64;
																				}
																			} else {
																				(v296, v297, v298, v299) = (v254, v286, v236, v285);
																				break 'b64;
																			}
																		}
																		v300 = bic_r(v256, v296);
																		v301 = bic_r(v300, v297);
																		v303 = bsl_r(v301, add_r(v298, splat((1i64 as i32) as u32)), v298);
																		(v269, v270, v271) = (v297, v303, v299);
																		break 'b56;
																	} else {
																		(v269, v270, v271) = (v235, v236, v237);
																		break 'b56;
																	}
																}
																v272 = bic_r(v247, v269);
																v273 = any(&v272);
																if v273 {
																	v669 = i3805ac45364654cf(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v272, a0, v200, v234);
																	v670 = bsl_r(v272, v669, v234);
																	(v233, v234, v235, v236, v237) = (v272, v670, v269, v270, v271);
																	continue 'l46;
																} else {
																	(v240, v241) = (v269, v271);
																	break 'b51;
																}
															} else {
																(v240, v241) = (v235, v237);
																break 'b51;
															}
														} else {
															(v240, v241) = (v235, v237);
															break 'b51;
														}
													}
													v242 = bic_r(v225, v240);
													v243 = bsl_r(v242, splat(4294967295u32 as u32), v241);
													v61 = v243;
													break 'b3;
												}
											} else {
												v61 = v224;
												break 'b3;
											}
										} else {
											v61 = v204;
											break 'b3;
										}
									} else {
										v61 = v196;
										break 'b3;
									}
								} else {
									v61 = v169;
									break 'b3;
								}
							} else {
								v61 = v160;
								break 'b3;
							}
						} else {
							v61 = v143;
							break 'b3;
						}
					} else {
						v61 = v126;
						break 'b3;
					}
				}
			} else {
				v61 = splat(v68 as u32);
				break 'b3;
			}
		}
	}
	return v61;
}

/// `bloom_x`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i60641cf4445bcdf4(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v63: R<2>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(v23, v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v23, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, v23, v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v58, v63, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = i665ac8de32c8058e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `sk_register`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i608457761a0625f8(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: u8;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v23: u32;
	let mut v30: u8;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: u8;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v26: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, v10, v5);
	'l1: loop {
		'b4: {
			v16 = a0.wrapping_add(51536u64);
			v23 = (((base_on(&v12, (v16.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v13).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v23 > 0u32)) {
				v30 = if any(&v12) { ((v13 as u8)) } else { v14 };
				v31 = orr_r(v15, v12);
				(v34, v35) = (v31, v30);
				break 'b4;
			} else {
				(v34, v35) = (v15, v14);
				break 'b4;
			}
		}
		'b9: {
			v36 = bic_r(v12, v34);
			v37 = any(&v36);
			if v37 {
				v40 = if any(&v36) { v13.wrapping_sub(1u32) } else { v13 };
				if v37 {
					if ((v40 > 0u32)) {
						(v12, v13, v14, v15) = (v36, v40, v35, v34);
						continue 'l1;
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
		v26 = bic_r(v1, v34);
		return (if any(&v26) { 0u8 } else { v35 });
	}
}

/// `member_kills`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i60d365cd1f4104c2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = id9acb3c14e09afaa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, a0, a1, a3);
					v32 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = i55e79cee3cdc6b6b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 2]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = i346d26bcf42c8987(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `ch_is_test`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i616991279677524e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v18: R<2>;
	let mut v20: bool;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v40: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v79: R<2>;
	let mut v86: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v169: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v155: R<2>;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v200: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v209: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v218: R<2>;
	let mut v225: R<2>;
	'b5: {
		v5 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v20 = false;
		v26 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v27 = i6617463adf54605e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v5, a0, a6);
		v28 = id3896f58612c2134(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v5, a0, a6);
		v29 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v5, a0, v26, a6);
		v30 = fla((cx.fp as u64).wrapping_add(19200), 80);
		i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v5, a0, v29);
		v32 = fla((cx.fp as u64).wrapping_add(31232), 80);
		cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v5, 80);
		v34 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v5, v30, a6, splat(4u32 as u32));
		v35 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v5, a0, v26, a6);
		i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v5, a0, v35);
		cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v5, 80);
		v38 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v5, v30, a6, splat(5u32 as u32));
		v40 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
		v43 = eq64(v34, splat64(((v40 as i64)) as u64));
		v44 = and_r(v5, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i51f9ed9cd25605f1(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v44, a0, a4, a5, v27, v28);
			v48 = fla((cx.fp as u64).wrapping_add(10496), 4);
			v49 = fla((cx.fp as u64).wrapping_add(10752), 4);
			v50 = i21ff8bb4c3544404(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v44, splat64(a0 as u64), splat64(a1 as u64), a2, a3, a4, a5, a6, v47, v48, v49);
			v52 = ceq_r(v50, R([vdupq_n_u32(0); 2]));
			v53 = and_r(v44, v52);
			v54 = bic_r(v44, v53);
			v55 = any(&v54);
			if v55 {
				v63 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(4 * r))));
				v64 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
				v65 = fla((cx.fp as u64).wrapping_add(11008), 4);
				v66 = i61b3f5405dc11e8e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v54, splat64(a1 as u64), v38, v47, v63, v64, v65);
				v68 = bsl_r(v54, cne_r(v66, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
				v69 = orr_r(v53, v54);
				(v58, v59) = (v69, v68);
				break 'b5;
			} else {
				(v58, v59) = (v53, splat(if false { u32::MAX } else { 0 }));
				break 'b5;
			}
		} else {
			(v58, v59) = (v18, splat(if v20 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b9: {
		v60 = bic_r(v5, v58);
		v61 = any(&v60);
		if v61 {
			v72 = fla((cx.fp as u64).wrapping_add(10752), 4);
			{ let i = words2(iota(0)); stj_u32(v60, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v74 = fla((cx.fp as u64).wrapping_add(11008), 4);
			v75 = i51f9ed9cd25605f1(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v60, a0, a4, a5, v27, v28);
			{ let i = words2(iota(0)); stj_u32(v60, v75, |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v81, v82, v83, v84, v85) = (v60, v59, v58, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			'l8: loop {
				'b14: {
					v86 = any(&v81);
					if v86 {
						v95 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
						v96 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11008)) as *const u32).add(4 * r))));
						v98 = clt_r(v95, v96);
						v99 = and_r(v81, v98);
						v100 = any(&v99);
						if v100 {
							'b21: {
								v103 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
								v105 = i433fd8201b04d061(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v99, a0, a4, a5, v27, v28, cat_w(v103, R([vdupq_n_u32(0); 2])));
								v107 = ceq_r(v105, splat(4294967295u32 as u32));
								v108 = and_r(v99, v107);
								v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v82);
								v110 = orr_r(v83, v108);
								v111 = bic_r(v99, v110);
								v112 = any(&v111);
								if v112 {
									v115 = cat_w(v105, R([vdupq_n_u32(0); 2]));
									v116 = fla((cx.fp as u64).wrapping_add(11520), 8);
									v117 = i11632f8288114900(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v111, splat64(a0 as u64), a4, v115, v116);
									v119 = ceq_r(v117, splat(0u32 as u32));
									v120 = and_r(v111, v119);
									v121 = bsl_r(v120, splat(if false { u32::MAX } else { 0 }), v109);
									v122 = orr_r(v110, v120);
									v123 = bic_r(v111, v122);
									v124 = any(&v123);
									if v124 {
										'b30: {
											v134 = ceq_r(v117, splat(1u32 as u32));
											v135 = v134;
											v136 = and_r(v123, v135);
											v137 = any(&v136);
											if v137 {
												v140 = ld64n((cx.fp as u64).wrapping_add(11520) as u64);
												v141 = if5a4f0beba826477(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v136, a1, a2, a3, v140);
												v143 = bsl_r(v136, ceq_r(v141, splat(4294967295u32 as u32)), v134);
												v146 = v143;
												break 'b30;
											} else {
												v146 = v134;
												break 'b30;
											}
										}
										v147 = v146;
										v148 = and_r(v123, v147);
										v149 = bsl_r(v148, splat(if true { u32::MAX } else { 0 }), v84);
										v151 = ceq_r(v117, splat(6u32 as u32));
										v152 = and_r(v123, v151);
										v153 = bsl_r(v152, splat(if true { u32::MAX } else { 0 }), v85);
										(v127, v128, v129, v130) = (v122, v121, v149, v153);
										break 'b21;
									} else {
										(v127, v128, v129, v130) = (v122, v121, v84, v85);
										break 'b21;
									}
								} else {
									(v127, v128, v129, v130) = (v110, v109, v84, v85);
									break 'b21;
								}
							}
							v131 = bic_r(v99, v127);
							v132 = any(&v131);
							if v132 {
								v155 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
								{ let i = words2(iota(0)); stj_u32(v131, add_r(v155, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v81, v82, v83, v84, v85) = (v131, v128, v127, v129, v130);
								continue 'l8;
							} else {
								(v88, v89, v90, v91) = (v127, v129, v128, v130);
								break 'b14;
							}
						} else {
							(v88, v89, v90, v91) = (v83, v84, v82, v85);
							break 'b14;
						}
					} else {
						(v88, v89, v90, v91) = (v83, v84, v82, v85);
						break 'b14;
					}
				}
				v92 = bic_r(v60, v88);
				v93 = any(&v92);
				if v93 {
					v160 = v89;
					v161 = and_r(v92, v160);
					v162 = bsl_r(v161, splat(if false { u32::MAX } else { 0 }), v90);
					v163 = orr_r(v88, v161);
					v164 = bic_r(v92, v163);
					v165 = any(&v164);
					if v165 {
						v169 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
						v172 = eq64(v34, splat64(((v169 as i64)) as u64));
						v173 = and_r(v164, v172);
						v175 = bsl_r(v173, ceq_r(v91, R([vdupq_n_u32(0); 2])), v162);
						v176 = orr_r(v163, v173);
						v177 = bic_r(v164, v176);
						v178 = any(&v177);
						if v178 {
							'b35: {
								v182 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
								v184 = eq64(v34, splat64(((v182 as i64)) as u64));
								v185 = v184;
								v186 = bic_r(v177, v185);
								v187 = any(&v186);
								if v187 {
									'b38: {
										v190 = ceq_r(a7, R([vdupq_n_u32(0); 2]));
										v191 = and_r(v91, v190);
										v193 = and_r(v191, ceq_r(a8, R([vdupq_n_u32(0); 2])));
										v194 = v193;
										v195 = bic_r(v186, v194);
										v196 = any(&v195);
										if v196 {
											'b41: {
												v202 = v190;
												v203 = and_r(v195, v202);
												v204 = any(&v203);
												if v204 {
													'b42: {
														v211 = eq64(v38, a9);
														v212 = v211;
														v213 = bic_r(v203, v212);
														v214 = any(&v213);
														if v214 {
															v220 = i3f60f137b95290d6(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v213, a0, v38);
															v221 = bsl_r(v213, v220, v211);
															v224 = v221;
															break 'b42;
														} else {
															v224 = v211;
															break 'b42;
														}
													}
													v225 = bsl_r(v203, v224, v190);
													v217 = v225;
													break 'b41;
												} else {
													v217 = v190;
													break 'b41;
												}
											}
											v218 = bsl_r(v195, v217, v193);
											v207 = v218;
											break 'b38;
										} else {
											v207 = v193;
											break 'b38;
										}
									}
									v209 = bsl_r(v186, ceq_r(v207, R([vdupq_n_u32(0); 2])), v184);
									v199 = v209;
									break 'b35;
								} else {
									v199 = v184;
									break 'b35;
								}
							}
							v200 = bsl_r(v177, v199, v175);
							v79 = v200;
							break 'b9;
						} else {
							v79 = v175;
							break 'b9;
						}
					} else {
						v79 = v162;
						break 'b9;
					}
				} else {
					v79 = v90;
					break 'b9;
				}
			}
		} else {
			v79 = v59;
			break 'b9;
		}
	}
	return v79;
}

/// `wv_count_before`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i61769583817333a9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = ica42df77ac243432(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, a0, v19, v20);
			v27 = fla((cx.fp as u64).wrapping_add(14592), 80);
			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(26624), 80);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v23, 80);
			v31 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, v27, v20, a4);
			v32 = bsl_w(v23, v31, splat64((0i64 as i64) as u64));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v35;
}

