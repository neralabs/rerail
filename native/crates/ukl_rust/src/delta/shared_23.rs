//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_semi_scan_items_inner`, called.
pub(super) unsafe extern "C" fn i484d9671079a0da7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `packed_get`, called.
pub(super) unsafe extern "C" fn i484da4262ba3fe88(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v69: R<4>;
	let mut v73: R<4>;
	'b5: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i57b0c8c4a34f60d0(cx, fp.wrapping_add(2560), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
				v21 = lda_u32(add64(v19, splat64(4u64 as u64)), v4);
				v23 = ceq_r(v21, splat(0u32 as u32));
				v24 = and_r(v4, v23);
				v25 = any(&v24);
				if v25 {
					v31 = i254f2fcce67e4031(cx, fp.wrapping_add(2560), v24[0], v24[1], v19[0], v19[1], v19[2], v19[3], a1[0], a1[1]);
					(v34, v35) = (v24, v31);
					break 'b6;
				} else {
					(v34, v35) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v36 = bic_r(v4, v34);
			v37 = any(&v36);
			if v37 {
				v39 = { let c0: R<2> = splat(0u32 as u32); i57b0c8c4a34f60d0(cx, fp.wrapping_add(2560), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1]) };
				v40 = i254f2fcce67e4031(cx, fp.wrapping_add(2560), v36[0], v36[1], v39[0], v39[1], v39[2], v39[3], a1[0], a1[1]);
				v42 = { let c0: R<4> = add64(v19, splat64(8u64 as u64)); i90fb35fa7aeb0594(cx, fp.wrapping_add(2560), v36[0], v36[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1]) };
				v44 = lda_u32(add64(v19, splat64(0u64 as u64)), v36);
				v45 = ceq_r(v44, splat(0u32 as u32));
				v48 = orr_r(v45, cge_r(v44, splat(63u32 as u32)));
				v49 = and_r(v36, v48);
				v51 = bsl_w(v49, add64(v42, v40), v35);
				v52 = orr_r(v34, v49);
				v53 = bic_r(v36, v52);
				v54 = any(&v53);
				if v54 {
					v58 = { let c0: R<4> = add64(v19, splat64(72u64 as u64)); i90fb35fa7aeb0594(cx, fp.wrapping_add(2560), v53[0], v53[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1]) };
					v59 = cat_w(v44, R([vdupq_n_u32(0); 2]));
					v64 = add64(v58, and_r(v40, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v59), splat(63))), splat64(1u64 as u64))));
					v69 = shlv64(add64(v42, sarv64(v40, and_r(lo::<2, 4>(cat_w(v44, R([vdupq_n_u32(0); 2]))), splat(63)))), and_r(lo::<2, 4>(v59), splat(63)));
					v73 = bsl_w(v53, orr_r(v69, v64), v51);
					v29 = v73;
					break 'b5;
				} else {
					v29 = v51;
					break 'b5;
				}
			} else {
				v29 = v35;
				break 'b5;
			}
		} else {
			v27 = i45d9958c7fff08e6(cx, fp.wrapping_add(0), v4[0], v4[1], v13, a1[0], a1[1], a2[0], a2[1]);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wv_gclaim`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i486a13527d85f44b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v32: u32;
	let mut v49: u32;
	let mut v37: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v52: u32;
	let mut v53: bool;
	let mut v55: bool;
	let mut v58: bool;
	let mut v60: bool;
	let mut v63: bool;
	let mut v65: bool;
	let mut v68: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: bool;
	let mut v82: u32;
	let mut v84: bool;
	let mut v87: bool;
	'b3: {
		v1 = k;
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v32.wrapping_shr(28u32 as u32) != 6u32)) {
			v49 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v24 as u64)) as *const u32).read_unaligned();
			v44 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = ib7895ca422e7f5ad(cx, fp.wrapping_add(10752), v1[0], v1[1], a1, v44, a9);
			v46 = iba7d5b6a6325eb48(cx, fp.wrapping_add(10752), v1[0], v1[1], a1, v45);
			if ((!v46)) {
				v49 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v52 = i37db14fe5962d767(cx, fp.wrapping_add(10752), v1[0], v1[1], a1, a4, a6, a8, a9, a10);
					v53 = (v52 != 4294967295u32);
					if v53 {
						v55 = (v52 != 4294967294u32);
						v58 = v55;
						break 'b8;
					} else {
						v58 = v53;
						break 'b8;
					}
				}
				'b11: {
					if v58 {
						v60 = (v52 != 4294967293u32);
						v63 = v60;
						break 'b11;
					} else {
						v63 = v58;
						break 'b11;
					}
				}
				'b14: {
					if v63 {
						v65 = (v52 != 4294967292u32);
						v68 = v65;
						break 'b14;
					} else {
						v68 = v63;
						break 'b14;
					}
				}
				if ((!v68)) {
					v49 = 4294967295u32;
					break 'b3;
				} else {
					'b19: {
						v72 = i029a98eef3d2741b(cx, fp.wrapping_add(10752), v1[0], v1[1], a1, a4, a6, a8, a9, a10);
						v73 = i2c75e97ebebff760(cx, fp.wrapping_add(10752), v1[0], v1[1], a0, a1, a2, a3, a4, a5, a6, a7, a8, v45, v72, a9, a10);
						v74 = (v73 != 4294967295u32);
						if v74 {
							v82 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v73).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v84 = (v82 == a8.wrapping_add(1u32));
							v87 = v84;
							break 'b19;
						} else {
							v87 = v74;
							break 'b19;
						}
					}
					if v87 {
						v49 = v73;
						break 'b3;
					} else {
						v49 = 4294967295u32;
						break 'b3;
					}
				}
			}
		}
	}
	return v49;
}

/// `merge_encwords_items_n`, called.
pub(super) unsafe extern "C" fn i48a36300c7b61e5a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		ie04decce2bc13ff0(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32768), v2[0], v2[1], v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		ieb1dad3b55a1a739(cx, fp.wrapping_add(32768), v2[0], v2[1], v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `cache_find`, called.
pub(super) unsafe extern "C" fn i48aebce3fde90ed3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v41: R<2>;
	let mut v29: u32;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	let mut v82: R<2>;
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
			v41 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = v25.wrapping_sub(1u32);
			if ((((v25 & v29)) != 0u32)) {
				v41 = splat(4294967295u32 as u32);
				break 'b6;
			} else {
				'b12: {
					v34 = (((v14 as u64)) as *const u64).read_unaligned();
					v36 = ((v34 as u32)).wrapping_add(32u32);
					v37 = id8b520fa8fea28e1(cx, fp.wrapping_add(3072), v1[0], v1[1], a1[0], a1[1], a2, a3);
					v38 = and_r(v37, splat(v29 as u32));
					if ((0u32 < v25)) {
						(v43, v44, v45, v46, v47) = (v1, v38, splat(v13 as u32), v6, 0u32);
						'l11: loop {
							'b15: {
								v49 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v44));
								v52 = ld_u32(base_on(&v43, 0u64.wrapping_add((a0 as u64))), ix_on(v43, v49), 1);
								v54 = ceq_r(v52, splat(0u32 as u32));
								v55 = and_r(v43, v54);
								v56 = bsl_r(v55, splat(4294967295u32 as u32), v45);
								v57 = orr_r(v46, v55);
								v58 = bic_r(v43, v57);
								v59 = any(&v58);
								if v59 {
									v68 = ife49506a2a947d4b(cx, fp.wrapping_add(3072), v58[0], v58[1], a0, v52[0], v52[1], a1[0], a1[1], a2, a3);
									v69 = v68;
									v70 = and_r(v58, v69);
									v71 = bsl_r(v70, v52, v56);
									v72 = orr_r(v57, v70);
									(v75, v76) = (v72, v71);
									break 'b15;
								} else {
									(v75, v76) = (v57, v56);
									break 'b15;
								}
							}
							v77 = bic_r(v43, v75);
							v78 = any(&v77);
							if v78 {
								v80 = v47.wrapping_add(1u32);
								v82 = and_r(add_r(v44, splat(1u32 as u32)), splat(v29 as u32));
								if v78 {
									if ((v80 < v25)) {
										(v43, v44, v45, v46, v47) = (v77, v82, v76, v75, v80);
										continue 'l11;
									} else {
										(v61, v62) = (v75, v76);
										break 'b12;
									}
								} else {
									(v61, v62) = (v75, v76);
									break 'b12;
								}
							} else {
								(v61, v62) = (v75, v76);
								break 'b12;
							}
						}
					} else {
						(v61, v62) = (v6, splat(v13 as u32));
						break 'b12;
					}
				}
				v63 = bic_r(v1, v61);
				v64 = bsl_r(v63, splat(4294967295u32 as u32), v62);
				v41 = v64;
				break 'b6;
			}
		}
	}
	return v41;
}

/// `ord_of`, called.
pub(super) unsafe extern "C" fn i48b5b51420496c9e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: bool;
	let mut v116: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: u64;
	let mut v67: u32;
	let mut v72: u64;
	let mut v74: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v101: u64;
	v2 = k;
	v19 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ifb64803d849ff25c(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v22);
	v24 = (fp as u64).wrapping_add(6912);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (fp as u64).wrapping_add(11520);
	i03f375d68c48174a(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v26);
	v29 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
	core::ptr::copy((v27 as u64) as *const u8, (v24 as u64) as *mut u8, 80);
	v32 = (fp as u64).wrapping_add(7008);
	v33 = (fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	(((v32 as u64)) as *mut u32).write_unaligned(v34);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = v24.wrapping_add(80u64);
			v41 = v38.wrapping_add((((v37 as u64)).wrapping_mul(4u64)));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v104 = (((v19 as u64)) as *const u64).read_unaligned();
				v109 = (((v104.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v112 = v109;
				break 'b4;
			} else {
				v112 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v41 as u64)) as *mut u32).write_unaligned(v112);
			v114 = any(&v2);
			if v114 {
				v116 = v37.wrapping_add(1u32);
				if v114 {
					if ((v116 < 4u32)) {
						v37 = v116;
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
		v45 = (fp as u64).wrapping_add(7016);
		v46 = (fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(v47);
		v49 = (fp as u64).wrapping_add(7048);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v24 as u64) as *const u8, (v51 as u64) as *mut u8, 104);
		v53 = (fp as u64).wrapping_add(19552);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		v56 = i051ff05b060bf234(cx, fp.wrapping_add(23552), v2[0], v2[1], v23, v50, v54, v51.wrapping_add(80u64));
		(((v49 as u64)) as *mut u8).write_unaligned((((v56 != 4294967295u32)) as u8));
		v59 = (fp as u64).wrapping_add(7020);
		v60 = (fp as u64).wrapping_add(6960);
		v61 = (((v60 as u64)) as *const u32).read_unaligned();
		v62 = (fp as u64).wrapping_add(6956);
		v63 = (((v62 as u64)) as *const u32).read_unaligned();
		(((v59 as u64)) as *mut u32).write_unaligned(v61.wrapping_sub(v63));
		v66 = (fp as u64).wrapping_add(7024);
		v67 = (((v59 as u64)) as *const u32).read_unaligned();
		(((v66 as u64)) as *mut u32).write_unaligned(v67.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v72 = (fp as u64).wrapping_add(7028);
		v74 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v72 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v74 as u32))));
		v78 = (fp as u64).wrapping_add(7032);
		v79 = (((v72 as u64)) as *const u32).read_unaligned();
		(((v78 as u64)) as *mut u32).write_unaligned(v79.wrapping_add(32u32));
		v82 = (fp as u64).wrapping_add(7036);
		v83 = (((v78 as u64)) as *const u32).read_unaligned();
		v84 = (((v59 as u64)) as *const u32).read_unaligned();
		v86 = 4u32.wrapping_mul(v84).wrapping_add(7u32);
		(((v82 as u64)) as *mut u32).write_unaligned(v83.wrapping_add(((v86 & ((!7u32))))));
		v91 = (fp as u64).wrapping_add(7040);
		v92 = (((v82 as u64)) as *const u32).read_unaligned();
		v93 = (((v66 as u64)) as *const u32).read_unaligned();
		(((v91 as u64)) as *mut u32).write_unaligned(v92.wrapping_add(8u32.wrapping_mul(v93)));
		v97 = (fp as u64).wrapping_add(7044);
		v98 = (((v91 as u64)) as *const u32).read_unaligned();
		(((v97 as u64)) as *mut u32).write_unaligned(v98.wrapping_add(16u32));
		v101 = (fp as u64).wrapping_add(14336);
		core::ptr::copy((v24 as u64) as *const u8, (v101 as u64) as *mut u8, 144);
		return ;
	}
}

/// `merge_encwords_items`'s chunk of every lane.
pub(super) unsafe fn i48de0aaa98cf8648(cx: Cx) {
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
	ibb5002962cb96c18(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_put`, called.
pub(super) unsafe extern "C" fn i48eb38a36077d764(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v72: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v53: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v86: R<2>;
	let mut v77: R<2>;
	let mut v84: R<2>;
	let mut v89: u32;
	v2 = k;
	v17 = (l64(a0)[first(&v2) & 7] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v2, v19);
	v21 = (l64(a2)[first(&v2) & 7] as u64);
	v23 = eq64(a2, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = orr_r(v20, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add64(a0, splat64(324u64 as u64));
		v29 = lda_u32(v28, v2);
		v31 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
		v35 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a3), splat(0u32 as u32))));
		(v39, v40) = (v2, 0u32);
		'l3: loop {
			'b8: {
				v41 = any(&v39);
				if v41 {
					v64 = clt_r(splat(v40 as u32), v29);
					v65 = and_r(v39, v64);
					v66 = any(&v65);
					if v66 {
						'b13: {
							v72 = add64(a2, cat_w(add_r(v35, splat(4u32.wrapping_mul(v40) as u32)), R([vdupq_n_u32(0); 2])));
							if ((v40 == 3u32)) {
								v86 = splat(0u32 as u32);
								break 'b13;
							} else {
								v77 = lda_u32(v28, v65);
								v84 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, a1), splat(v40 as u32)))), R([vdupq_n_u32(0); 2]))), v65);
								v86 = v84;
								break 'b13;
							}
						}
						sta_u32(v72, v65, v86);
						if v66 {
							v89 = v40.wrapping_add(1u32);
							(v39, v40) = (v65, v89);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add64(a2, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v46 = lda_u32(v28, v2);
			v53 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			sta_u32_o(v45, v2, mul_r(v53, a4));
			v59 = cne_r(a5, splat(4294967295u32 as u32));
			v60 = and_r(v2, v59);
			v61 = any(&v60);
			if v61 {
				sta_u32_o(add64(a2, cat_w(add_r(v35, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 2]))), v60, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i5f6287f5ee350f73(cx, fp.wrapping_add(0), v2[0], v2[1], v17, a1[0], a1[1], v21, a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], a6[0], a6[1]);
		return ;
	}
}

/// `po_kind`, called.
pub(super) unsafe extern "C" fn i48fa437ea51e59ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	v0 = k;
	v5 = lda_u64(a1, v0);
	v6 = add64(a1, splat64(72u64 as u64));
	v7 = lda_u64(a1, v0);
	v8 = i6b7262bd3e717b37(cx, fp.wrapping_add(11776), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], v7[0], v7[1], v7[2], v7[3], v6[0], v6[1], v6[2], v6[3], a2[0], a2[1]);
	v9 = ib6a33efe45504bcf(cx, fp.wrapping_add(11776), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], v5[0], v5[1], v5[2], v5[3], v6[0], v6[1], v6[2], v6[3], v8[0], v8[1]);
	return v9;
}

/// `rl_find`, called.
pub(super) unsafe extern "C" fn i493c5b8bad199850(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `plan_lines_list`'s chunk of every lane.
pub(super) unsafe fn i4951123a7df2fc9f(cx: Cx) {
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
	if053afceebb43752(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_retract_scan_inner`, called.
pub(super) unsafe extern "C" fn i49830b6428304b39(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v10: R<2>;
	let mut v41: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v142: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v154: u32;
	let mut v148: bool;
	let mut v150: R<2>;
	let mut v160: u32;
	let mut v162: u32;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v234: R<4>;
	let mut v237: R<4>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v165: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v461: u64;
	let mut v462: u64;
	let mut v166: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v247: u32;
	let mut v315: R<4>;
	let mut v198: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v266: bool;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v274: u32;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v453: u32;
	let mut v209: u32;
	let mut v305: u32;
	let mut v280: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v222: u32;
	let mut v281: bool;
	let mut v345: R<2>;
	let mut v346: u32;
	let mut v347: R<2>;
	let mut v348: R<4>;
	let mut v287: R<2>;
	let mut v285: R<2>;
	let mut v349: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v360: R<2>;
	let mut v361: R<4>;
	let mut v299: R<2>;
	let mut v297: R<2>;
	let mut v353: R<2>;
	let mut v354: u32;
	let mut v355: R<2>;
	let mut v356: R<4>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v357: u32;
	let mut v445: u32;
	let mut v370: R<2>;
	let mut v371: R<4>;
	let mut v376: bool;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v378: u32;
	let mut v384: u32;
	let mut v385: bool;
	let mut v386: bool;
	let mut v437: u32;
	let mut v393: R<2>;
	let mut v391: R<2>;
	let mut v394: bool;
	let mut v397: R<2>;
	let mut v402: R<2>;
	let mut v400: i32;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v435: R<4>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 2]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(24576), v10[0], v10[1]);
	v69 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i21caf6f2fed31640(cx, fp.wrapping_add(24576), v10[0], v10[1], a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24576), v10[0], v10[1], v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				v119 = cne_r(v106, splat(0u32 as u32));
				v120 = and_r(v115, v119);
				v121 = orr_r(v114, v120);
				v122 = bic_r(v115, v121);
				v123 = any(&v122);
				if v123 {
					'b16: {
						v127 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v128 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v122[0], v122[1], v66, v127);
						v130 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v131 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v122[0], v122[1], v66, v130);
						v133 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v135 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v131.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v138 = (v135 == 4u32);
						if v138 {
							'b17: {
								v142 = (((v131.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v142 == 0u32)) {
									break 'b17;
								} else {
									v154 = (((v131.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v154 != 0u32)) {
										break 'b17;
									} else {
										if v123 {
											v160 = (((v131.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v162 = (((v131.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v123 {
												if ((0u32 < v137)) {
													v165 = 0u32;
													'l36: loop {
														'b67: {
															'b47: {
																v166 = 8u32.wrapping_mul(v165);
																v171 = v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(5u32))) as u64)));
																v172 = (((v171 as u64)) as *const u32).read_unaligned();
																v178 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v179 = (v178 != 0u32);
																if ((v160 == 1u32)) {
																	if ((v172 == 1u32)) {
																		v198 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v198 == v162)) {
																			'b76: {
																				if ((!v179)) {
																					v209 = 5u32;
																					break 'b76;
																				} else {
																					if ((4294967295u32.wrapping_sub(v178) <= v162)) {
																						v209 = 2u32;
																						break 'b76;
																					} else {
																						v209 = 7u32;
																						break 'b76;
																					}
																				}
																			}
																			(((v171 as u64)) as *mut u32).write_unaligned(v209);
																			break 'b67;
																		} else {
																			break 'b47;
																		}
																	} else {
																		break 'b47;
																	}
																} else {
																	break 'b47;
																}
															}
															if ((v160 == 2u32)) {
																if ((v172 == 3u32)) {
																	if v179 {
																		(((v171 as u64)) as *mut u32).write_unaligned(6u32);
																		break 'b67;
																	} else {
																		break 'b67;
																	}
																} else {
																	break 'b67;
																}
															} else {
																break 'b67;
															}
														}
														if v123 {
															v222 = v165.wrapping_add(1u32);
															if v123 {
																if ((v222 < v137)) {
																	v165 = v222;
																	continue 'l36;
																} else {
																	(v146, v147) = (v122, v121);
																	break 'b16;
																}
															} else {
																(v146, v147) = (v122, v121);
																break 'b16;
															}
														} else {
															(v146, v147) = (v122, v121);
															break 'b16;
														}
													}
												} else {
													(v146, v147) = (v122, v121);
													break 'b16;
												}
											} else {
												(v146, v147) = (v122, v121);
												break 'b16;
											}
										} else {
											(v146, v147) = (v122, v121);
											break 'b16;
										}
									}
								}
							}
							v150 = orr_r(v121, v122);
							(v146, v147) = (v41, v150);
							break 'b16;
						} else {
							(v146, v147) = (v122, v121);
							break 'b16;
						}
					}
					v148 = any(&v146);
					if v148 {
						'b29: {
							if v148 {
								(v232, v233, v234) = (v146, 0u32, splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v235 = any(&v232);
										if v235 {
											if ((0u32 < v137)) {
												(v243, v244, v245, v246) = (v232, 0u32, splat(0u32 as u32), splat(0u32 as u32));
												'l42: loop {
													'b57: {
														v247 = i1ac6d749bc3da1c4(cx, fp.wrapping_add(24576), v243[0], v243[1], v128, v131, v244, v133, v135);
														if ((v247 != v233)) {
															(v260, v261) = (v245, v246);
															break 'b57;
														} else {
															v266 = any(&v243);
															if v266 {
																'b85: {
																	v274 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v244).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v274 != 6u32)) {
																		v280 = 1u32;
																		break 'b85;
																	} else {
																		v280 = 0u32;
																		break 'b85;
																	}
																}
																'b99: {
																	v281 = (v274 == 6u32);
																	if v281 {
																		v287 = splat(if v281 { u32::MAX } else { 0 });
																		break 'b99;
																	} else {
																		v285 = bsl_r(v243, splat(if ((v274 == 7u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
																		v287 = v285;
																		break 'b99;
																	}
																}
																'b107: {
																	v288 = v287;
																	v289 = bic_r(v243, v288);
																	v293 = bsl_r(v243, add_r(v245, add_r(splat(v280 as u32), bsl_r(v289, splat(0u32 as u32), splat(1u32 as u32)))), v245);
																	if v281 {
																		v299 = splat(if v281 { u32::MAX } else { 0 });
																		break 'b107;
																	} else {
																		v297 = bsl_r(v243, splat(if ((v274 == 7u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
																		v299 = v297;
																		break 'b107;
																	}
																}
																v300 = v299;
																v301 = and_r(v243, v300);
																v303 = bsl_r(v301, add_r(v246, splat(1u32 as u32)), v246);
																(v260, v261) = (v293, v303);
																break 'b57;
															} else {
																(v260, v261) = (v245, v246);
																break 'b57;
															}
														}
													}
													v262 = bic_r(v243, v147);
													v263 = any(&v262);
													if v263 {
														v305 = v244.wrapping_add(1u32);
														if v263 {
															if ((v305 < v137)) {
																(v243, v244, v245, v246) = (v262, v305, v260, v261);
																continue 'l42;
															} else {
																(v250, v251) = (v261, v260);
																break 'b39;
															}
														} else {
															(v250, v251) = (v261, v260);
															break 'b39;
														}
													} else {
														(v250, v251) = (v261, v260);
														break 'b39;
													}
												}
											} else {
												(v250, v251) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v250, v251) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v252 = bic_r(v232, v147);
										v253 = any(&v252);
										if v253 {
											'b60: {
												if v138 {
													(((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v233)) as u64))) as u64)) as *mut u32).write_unaligned((words2(v250)[last(&v252)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v325 = ceq_r(v251, splat(0u32 as u32));
											v326 = and_r(v252, v325);
											v327 = bic_r(v252, v326);
											v328 = bic_r(v327, v147);
											v329 = any(&v328);
											if v329 {
												v335 = (((v80.wrapping_add((((2u32.wrapping_add(v233) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v336 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v328[0], v328[1], v66, v335);
												v337 = (words2(v251)[first(&v328) & 7] as u32);
												v338 = i6199b5fa881817f1(cx, fp.wrapping_add(24576), v328[0], v328[1], v336, v337);
												v340 = ceq_r(v338, splat(4294967295u32 as u32));
												v341 = bic_r(v328, v340);
												v342 = bsl_r(v341, v338, splat(268435455u32 as u32));
												if v329 {
													(v345, v346, v347, v348) = (v328, 0u32, v342, v234);
													'l96: loop {
														'b106: {
															v349 = any(&v345);
															if v349 {
																if ((0u32 < v137)) {
																	(v353, v354, v355, v356) = (v345, 0u32, v347, v348);
																	'l108: loop {
																		'b115: {
																			v357 = i1ac6d749bc3da1c4(cx, fp.wrapping_add(24576), v353[0], v353[1], v128, v131, v354, v133, v135);
																			if ((v357 != v233)) {
																				(v370, v371) = (v355, v356);
																				break 'b115;
																			} else {
																				v376 = any(&v353);
																				if v376 {
																					'b126: {
																						v378 = 8u32.wrapping_mul(v354);
																						v384 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v378.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v385 = (v384 != 6u32);
																						v386 = (v384 == 6u32);
																						if v386 {
																							v393 = splat(if v386 { u32::MAX } else { 0 });
																							break 'b126;
																						} else {
																							v391 = bsl_r(v353, splat(if ((v384 == 7u32)) { u32::MAX } else { 0 }), splat(if v386 { u32::MAX } else { 0 }));
																							v393 = v391;
																							break 'b126;
																						}
																					}
																					'b131: {
																						v394 = (v346 != 0u32);
																						if v394 {
																							v397 = and_r(ceq_r(v393, R([vdupq_n_u32(0); 2])), splat(1));
																							v402 = v397;
																							break 'b131;
																						} else {
																							v400 = (((!v385)) as i32);
																							v402 = splat(v400 as u32);
																							break 'b131;
																						}
																					}
																					v404 = cne_r(v402, R([vdupq_n_u32(0); 2]));
																					v405 = and_r(v353, v404);
																					v406 = bic_r(v353, v405);
																					v407 = bic_r(v406, v147);
																					v408 = any(&v407);
																					if v408 {
																						'b139: {
																							'b138: {
																								if v394 {
																									if v385 {
																										(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v378.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v355)[last(&v407)] as u32));
																										break 'b139;
																									} else {
																										break 'b138;
																									}
																								} else {
																									break 'b138;
																								}
																							}
																							(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v378.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v355)[last(&v407)] as u32));
																							break 'b139;
																						}
																						v430 = cne_r(v355, splat(268435455u32 as u32));
																						v431 = and_r(v407, v430);
																						v433 = bsl_r(v431, add_r(v355, splat(1u32 as u32)), v355);
																						v435 = bsl_w(v431, add64(v356, splat64(1u64 as u64)), v356);
																						(v370, v371) = (v433, v435);
																						break 'b115;
																					} else {
																						(v370, v371) = (v355, v356);
																						break 'b115;
																					}
																				} else {
																					(v370, v371) = (v355, v356);
																					break 'b115;
																				}
																			}
																		}
																		v372 = bic_r(v353, v147);
																		v373 = any(&v372);
																		if v373 {
																			v437 = v354.wrapping_add(1u32);
																			if v373 {
																				if ((v437 < v137)) {
																					(v353, v354, v355, v356) = (v372, v437, v370, v371);
																					continue 'l108;
																				} else {
																					(v360, v361) = (v370, v371);
																					break 'b106;
																				}
																			} else {
																				(v360, v361) = (v370, v371);
																				break 'b106;
																			}
																		} else {
																			(v360, v361) = (v370, v371);
																			break 'b106;
																		}
																	}
																} else {
																	(v360, v361) = (v347, v348);
																	break 'b106;
																}
															} else {
																(v360, v361) = (v347, v348);
																break 'b106;
															}
														}
														v362 = bic_r(v345, v147);
														v363 = any(&v362);
														if v363 {
															v445 = v346.wrapping_add(1u32);
															if v363 {
																if ((v445 < 2u32)) {
																	(v345, v346, v347, v348) = (v362, v445, v360, v361);
																	continue 'l96;
																} else {
																	v315 = v361;
																	break 'b52;
																}
															} else {
																v315 = v361;
																break 'b52;
															}
														} else {
															v315 = v361;
															break 'b52;
														}
													}
												} else {
													v315 = v234;
													break 'b52;
												}
											} else {
												v315 = v234;
												break 'b52;
											}
										} else {
											v315 = v234;
											break 'b52;
										}
									}
									if v253 {
										v453 = v233.wrapping_add(1u32);
										if v253 {
											if ((v453 < 8u32)) {
												(v232, v233, v234) = (v252, v453, v315);
												continue 'l28;
											} else {
												v237 = v315;
												break 'b29;
											}
										} else {
											v237 = v315;
											break 'b29;
										}
									} else {
										v237 = v315;
										break 'b29;
									}
								}
							} else {
								v237 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v238 = bic_r(v146, v147);
						v239 = any(&v238);
						if v239 {
							v461 = v131.wrapping_add(344u64);
							v462 = (((v461 as u64)) as *const u64).read_unaligned();
							(((v461 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v462 as u64), v237))[last(&v238)] as u64));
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
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn i499880d26d9933fa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v6: R<2>;
	let mut v13: R<2>;
	let mut v21: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v55: u32;
	let mut v59: u64;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v73: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v69: bool;
	let mut v87: u32;
	let mut v90: u64;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v167: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v219: R<4>;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v172: u32;
	let mut v176: u32;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v246: R<2>;
	let mut v249: u64;
	let mut v256: u64;
	let mut v254: u64;
	let mut v258: R<4>;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v23 = 0u64;
		v31 = 4u32.wrapping_mul(a3);
		v37 = (((a1.wrapping_add((((44u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add((((60u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v44 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v45 = mul_r(v44, splat(4u32 as u32));
		v46 = i8c21009365bc61f4(cx, fp.wrapping_add(10240), v6[0], v6[1], a0, v43, v45[0], v45[1], 4u32);
		v47 = lo::<2, 4>(v46);
		v49 = { let c0: R<2> = add_r(v45, splat(4u32 as u32)); i8c21009365bc61f4(cx, fp.wrapping_add(10240), v6[0], v6[1], a0, v43, c0[0], c0[1], 4u32) };
		v50 = lo::<2, 4>(v49);
		v55 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v55 != 0u32)) {
			v59 = ((v37 as u64)).wrapping_add(8u64);
			if ((v59 > ((v55 as u64)))) {
				(v64, v65, v66, v67, v68) = (v13, 0u64, v6, v47, v50);
				break 'b5;
			} else {
				v73 = v55.wrapping_sub(v37).wrapping_sub(8u32);
				v75 = clt_r(v50, splat(v73 as u32));
				v76 = bic_r(v6, v75);
				v77 = bsl_r(v76, splat(v73 as u32), v50);
				v79 = clt_r(v47, v77);
				v80 = bic_r(v6, v79);
				v81 = bsl_r(v80, v77, v47);
				(v64, v65, v66, v67, v68) = (v6, v23, v13, v81, v77);
				break 'b5;
			}
		} else {
			(v64, v65, v66, v67, v68) = (v6, v23, v13, v47, v50);
			break 'b5;
		}
	}
	'b10: {
		v69 = any(&v64);
		if v69 {
			'b11: {
				v87 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v90 = (((v87 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v92 = mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v94 = lt64(v92, splat64(v90 as u64));
				v95 = and_r(v64, v94);
				v96 = bic_r(v64, v94);
				v97 = any(&v95);
				if v97 {
					v102 = sub64(splat64(v90 as u64), v92);
					v104 = lt64(splat64(4u64 as u64), v102);
					v105 = bic_r(v95, v104);
					v107 = lo::<2, 4>(bsl_w(v105, v102, splat64(4u64 as u64)));
					v110 = v107;
					break 'b11;
				} else {
					v110 = splat(v21 as u32);
					break 'b11;
				}
			}
			v111 = bsl_r(v96, splat(0u32 as u32), v110);
			v113 = ceq_r(v111, splat(0u32 as u32));
			v114 = and_r(v64, v113);
			v115 = bsl_w(v114, splat64(0u64 as u64), splat64(v65 as u64));
			v116 = orr_r(v66, v114);
			v117 = bic_r(v64, v116);
			v118 = any(&v117);
			if v118 {
				'b16: {
					v120 = cat_w(v67, R([vdupq_n_u32(0); 2]));
					v121 = cat_w(v68, R([vdupq_n_u32(0); 2]));
					v123 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
					v125 = ceq_r(v123, splat(0u32 as u32));
					v126 = bic_r(v117, v125);
					v127 = any(&v126);
					if v127 {
						v133 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v123, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
						v135 = lt64(v133, v121);
						v136 = bic_r(v126, v135);
						v139 = { let c0: R<2> = (lo::<2, 4>(bsl_w(v136, v121, v133))); i8c21009365bc61f4(cx, fp.wrapping_add(10240), v126[0], v126[1], a0, v37, c0[0], c0[1], 2u32) };
						v141 = bsl_r(v126, (lo::<2, 4>(v139)), splat(0u32 as u32));
						v144 = v141;
						break 'b16;
					} else {
						v144 = splat(0u32 as u32);
						break 'b16;
					}
				}
				v147 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v123, R([vdupq_n_u32(0); 2]))));
				v149 = lt64(v147, v121);
				v150 = bic_r(v117, v149);
				v153 = { let c0: R<2> = (lo::<2, 4>(bsl_w(v150, v121, v147))); i8c21009365bc61f4(cx, fp.wrapping_add(10240), v117[0], v117[1], a0, v37, c0[0], c0[1], 2u32) };
				v154 = lo::<2, 4>(v153);
				v157 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v111, R([vdupq_n_u32(0); 2]))));
				v160 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
				(v162, v163, v164) = (v117, v144, v144);
				'l17: loop {
					'b22: {
						v165 = any(&v162);
						if v165 {
							v203 = clt_r(v163, v154);
							v204 = and_r(v162, v203);
							v205 = any(&v204);
							if v205 {
								v209 = add64(v157, cat_w(v163, R([vdupq_n_u32(0); 2])));
								v211 = lt64(v209, v121);
								v212 = bic_r(v204, v211);
								v215 = { let c0: R<2> = (lo::<2, 4>(bsl_w(v212, v121, v209))); i8c21009365bc61f4(cx, fp.wrapping_add(10240), v204[0], v204[1], a0, v37, c0[0], c0[1], 8u32) };
								v216 = orr_r(v215, splat64(9259542123273814144u64 as u64));
								v219 = sub64(v216, and_r(v160, splat64(((!9259542123273814144u64)) as u64)));
								v221 = and_r(mvn_r(v215), v160);
								v223 = mvn_r(eor_r(v215, v160));
								v227 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v221, and_r(v223, mvn_r(v219))));
								v228 = sub_r(v154, v163);
								v230 = cge_r(v228, splat(8u32 as u32));
								v231 = bic_r(v204, v230);
								v237 = bsl_w(v231, and_r(v227, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v228), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v227);
								v238 = { let w0 = l64(v237); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
								v241 = bsl_r(v204, add_r(v164, (lo::<2, 4>(v238))), v164);
								v242 = bic_r(v204, v116);
								v243 = any(&v242);
								if v243 {
									v246 = add_r(v163, splat(8u32 as u32));
									(v162, v163, v164) = (v242, v246, v241);
									continue 'l17;
								} else {
									v167 = v241;
									break 'b22;
								}
							} else {
								v167 = v164;
								break 'b22;
							}
						} else {
							v167 = v164;
							break 'b22;
						}
					}
					'b27: {
						v172 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v176 = (v172.wrapping_shr(((v31.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
						v180 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v111, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
						v182 = lt64(v180, v121);
						v183 = bic_r(v117, v182);
						v186 = { let c0: R<2> = (lo::<2, 4>(bsl_w(v183, v121, v180))); i8c21009365bc61f4(cx, fp.wrapping_add(10240), v117[0], v117[1], a0, v37, c0[0], c0[1], 2u32) };
						v189 = add64(v157, cat_w((lo::<2, 4>(v186)), R([vdupq_n_u32(0); 2])));
						v190 = cat_w(v167, R([vdupq_n_u32(0); 2]));
						v193 = add64(v189, mul64(v190, splat64(((v176 as u64)) as u64)));
						v195 = lt64(v193, v121);
						v196 = bic_r(v117, v195);
						v199 = { let c0: R<2> = (lo::<2, 4>(bsl_w(v196, v121, v193))); i8c21009365bc61f4(cx, fp.wrapping_add(10240), v117[0], v117[1], a0, v37, c0[0], c0[1], 8u32) };
						if ((v176 >= 8u32)) {
							v249 = (!0u64);
							v256 = v249;
							break 'b27;
						} else {
							v254 = 1u64.wrapping_shl(((v176.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
							v256 = v254;
							break 'b27;
						}
					}
					v258 = bsl_w(v117, and_r(v199, splat64(v256 as u64)), v115);
					v100 = v258;
					break 'b10;
				}
			} else {
				v100 = v115;
				break 'b10;
			}
		} else {
			v100 = splat64(v65 as u64);
			break 'b10;
		}
	}
	return v100;
}

/// `ord_place_pass`, called.
pub(super) unsafe extern "C" fn i49b0017de511ad6e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7_0: uint32x4_t, a7_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = ic8376fd13e475240(cx, fp.wrapping_add(6144), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a3, v19, a6, v28, a7[0], a7[1]);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `span_set`, called.
pub(super) unsafe extern "C" fn i49f9e3465676186b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `wave_head_write_inner`, called.
pub(super) unsafe extern "C" fn i4a1dfdbaf4f1f028(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v16: R<2>;
	let mut v59: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v99: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: bool;
	let mut v117: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v122: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: u32;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v220: u32;
	let mut v222: R<2>;
	let mut v224: u32;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v258: u32;
	let mut v260: u32;
	let mut v262: u32;
	let mut v263: u32;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v298: u32;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v385: R<2>;
	let mut v309: R<4>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v396: R<4>;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v405: R<4>;
	let mut v406: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v414: R<2>;
	let mut v418: R<2>;
	let mut v419: R<4>;
	let mut v420: R<4>;
	let mut v438: R<2>;
	let mut v439: u32;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v321: R<2>;
	let mut v322: u32;
	let mut v319: R<2>;
	let mut v440: bool;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v593: u32;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v323: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v483: R<2>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v496: R<2>;
	let mut v497: R<4>;
	let mut v498: R<4>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v612: R<4>;
	let mut v613: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v361: u32;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v513: R<2>;
	let mut v514: u32;
	let mut v507: R<2>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v333: u32;
	let mut v334: R<2>;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v460: u32;
	let mut v463: R<4>;
	let mut v464: R<4>;
	let mut v515: bool;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v622: u32;
	let mut v623: u64;
	let mut v624: u64;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v643: R<2>;
	let mut v649: R<2>;
	let mut v655: R<2>;
	let mut v661: R<2>;
	let mut v663: R<4>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v669: R<2>;
	let mut v343: u32;
	let mut v348: i32;
	let mut v468: R<4>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v474: R<4>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v552: R<2>;
	let mut v553: u32;
	let mut v673: R<2>;
	let mut v676: R<2>;
	let mut v679: R<2>;
	let mut v681: R<4>;
	let mut v682: R<2>;
	let mut v685: R<2>;
	let mut v670: R<2>;
	let mut v671: bool;
	let mut v350: R<4>;
	let mut v359: R<2>;
	let mut v538: R<4>;
	let mut v539: R<4>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v517: R<2>;
	let mut v518: R<4>;
	let mut v521: R<4>;
	let mut v530: R<2>;
	let mut v554: bool;
	let mut v550: R<2>;
	let mut v690: R<2>;
	let mut v692: R<4>;
	let mut v697: R<2>;
	let mut v703: R<2>;
	let mut v720: R<2>;
	let mut v724: R<2>;
	let mut v725: R<4>;
	let mut v728: R<2>;
	let mut v729: u32;
	let mut v545: u32;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v708: u32;
	let mut v709: u64;
	let mut v710: R<4>;
	let mut v712: R<2>;
	let mut v730: bool;
	let mut v575: R<4>;
	let mut v576: R<4>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v556: R<2>;
	let mut v557: R<4>;
	let mut v560: R<4>;
	let mut v718: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v582: u32;
	let mut v742: R<4>;
	let mut v744: R<2>;
	let mut v745: bool;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v748: u32;
	let mut v754: R<2>;
	let mut v757: R<2>;
	let mut v764: R<4>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v775: u32;
	let mut v776: u64;
	let mut v777: R<4>;
	let mut v778: u64;
	let mut v783: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: bool;
	let mut v801: u32;
	let mut v802: u64;
	let mut v803: u32;
	let mut v804: u64;
	let mut v806: u32;
	v16 = k;
	v59 = 0u32;
	v78 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v81 = (((a3 as u64)) as *const u32).read_unaligned();
	v82 = (fp as u64).wrapping_add(7936);
	v83 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(33280), v16[0], v16[1]);
	v85 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v85 as u64) as *const u8, (v83 as u64) as *mut u8, 176);
	core::ptr::copy((v83 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	v88 = i21caf6f2fed31640(cx, fp.wrapping_add(33280), v16[0], v16[1], a27);
	if ((v88 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v92 = i7ae4700ab417ae6a(cx, fp.wrapping_add(33280), v16[0], v16[1], v88);
			v96 = a1.wrapping_add((((v88.wrapping_mul(v78) as u64)).wrapping_mul(4u64)));
			v99 = a2.wrapping_add(((v88.wrapping_mul(v80) as u64)));
			v105 = ((v88.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v106 = a4.wrapping_add(v105);
			v107 = a5.wrapping_add(v105);
			v109 = (((v107.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v110 = (v109 != 0u32);
			if v110 {
				v117 = v110;
				break 'b5;
			} else {
				v114 = (((v107.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v115 = (v114 != 0u32);
				v117 = v115;
				break 'b5;
			}
		}
		if v117 {
			return ;
		} else {
			v122 = add_r(splat(a27.wrapping_sub(v92).wrapping_mul(8u32) as u32), a28);
			v127 = (((v106.wrapping_add((((0u32.wrapping_add(v81) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v129 = cge_r(v122, splat(v127 as u32));
			v130 = and_r(v16, v129);
			v131 = bic_r(v16, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (((v96.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v131[0], v131[1], v82, v135);
				v138 = (((v96.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v131[0], v131[1], v82, v138);
				v141 = (((v96.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v131[0], v131[1], v82, v141);
				v144 = (((v96.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v145 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v131[0], v131[1], v82, v144);
				v147 = (((v96.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v148 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v131[0], v131[1], v82, v147);
				v150 = (((v96.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v151 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v131[0], v131[1], v82, v150);
				v152 = v148.wrapping_add(324u64);
				v153 = (((v152 as u64)) as *const u32).read_unaligned();
				v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v122), splat(3u32 as u32))));
				v160 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v131, v157), 1);
				v163 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v164 = and_r(v131, v163);
				v165 = orr_r(v130, v164);
				v166 = bic_r(v131, v165);
				v167 = any(&v166);
				if v167 {
					v170 = (((v99 as u64)) as *const u32).read_unaligned();
					v172 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v173 = ia1142b67eae2be0c(cx, fp.wrapping_add(33280), v166[0], v166[1], v136, v145, v148, v122[0], v122[1], v170);
					v174 = iad3e74c528eba1b1(cx, fp.wrapping_add(33280), v166[0], v166[1], v136, v145, v148, v122[0], v122[1], v170, v172);
					v175 = cne_r(v174, splat(4294967295u32 as u32));
					v177 = and_r(v175, cne_r(v174, splat(4294967294u32 as u32)));
					v179 = and_r(v177, cne_r(v174, splat(4294967293u32 as u32)));
					v183 = ceq_r(and_r(v179, cne_r(v174, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v184 = and_r(v166, v183);
					v185 = orr_r(v165, v184);
					v186 = bic_r(v166, v185);
					v187 = any(&v186);
					if v187 {
						'b18: {
							v190 = (((v152 as u64)) as *const u32).read_unaligned();
							v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v190 as u32), v122), splat(0u32 as u32))));
							v197 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v186, v194), 1);
							v198 = if74594e327578f6f(cx, fp.wrapping_add(33280), v186[0], v186[1], v136, v197[0], v197[1], v170);
							v199 = and_r(v160, splat(268435455u32 as u32));
							v200 = add_r(v198, splat(8u32 as u32));
							v203 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v186, v200), 1);
							v204 = (fp as u64).wrapping_add(23552);
							v205 = v96.wrapping_add(56u64);
							v206 = (((v205 as u64)) as *const u32).read_unaligned();
							v207 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v186[0], v186[1], v82, v206);
							v208 = v96.wrapping_add(60u64);
							v209 = (((v208 as u64)) as *const u32).read_unaligned();
							v210 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v186[0], v186[1], v82, v209);
							v212 = (((v96.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v213 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v186[0], v186[1], v82, v212);
							v214 = (fp as u64).wrapping_add(25344);
							i18dec6e21a19207b(cx, fp.wrapping_add(33280), v186[0], v186[1], v96, v207, v210, 5u32, v172, 2u32, v213);
							v216 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 56);
							core::ptr::copy((v214 as u64) as *const u8, (v204 as u64) as *mut u8, 56);
							v220 = (((v214.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v222 = add_r(splat(v172.wrapping_mul(8u32) as u32), v174);
							v224 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v227 = add_r(add_r(splat(v224 as u32), mul_r(splat(128u32 as u32), v222)), splat(8u32 as u32));
							v230 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v186, v227), 1);
							v231 = cne_r(v230, splat(0u32 as u32));
							v232 = if106d533df51d3ab(cx, fp.wrapping_add(33280), v186[0], v186[1], v136, v198[0], v198[1]);
							v233 = v232;
							v234 = and_r(v186, v233);
							v235 = any(&v234);
							if v235 {
								v238 = i30e6893eaa0aadf2(cx, fp.wrapping_add(33280), v234[0], v234[1], v82, v136, v139, v142, v145, v204, v148, v151, v122[0], v122[1], v170, v172);
								v239 = sub_r(v203, splat(1u32 as u32));
								v240 = ceq_r(v238, splat(4294967295u32 as u32));
								v242 = orr_r(v240, ceq_r(v199, splat(268435455u32 as u32)));
								v245 = orr_r(v242, ceq_r(v199, splat(268435454u32 as u32)));
								v246 = and_r(v234, v245);
								v247 = orr_r(v185, v246);
								v248 = bic_r(v234, v247);
								v249 = any(&v248);
								if v249 {
									'b24: {
										v258 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v260 = 384u32.wrapping_add(16u32.wrapping_mul(v258));
										v262 = (((v151.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v263 = 8u32.wrapping_mul(v262);
										v265 = add_r(splat(v260 as u32), mul_r(splat(v263 as u32), v238));
										v267 = add_r(v265, mul_r(splat(8u32 as u32), v239));
										v270 = ldg_u64_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v248, v267), 1);
										v271 = mul_r(splat(4u32 as u32), v238);
										v274 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v271, splat(1u32 as u32))));
										v277 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v248, v274), 1);
										v278 = cat_w(v277, R([vdupq_n_u32(0); 2]));
										v281 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v271, splat(2u32 as u32))));
										v284 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v248, v281), 1);
										v289 = add64(v270, orr_r(v278, shl64(cat_w(v284, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)));
										v290 = add_r(splat(5u32 as u32), v174);
										v294 = ldg_u32_o((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v248, v290), 4);
										v295 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v248[0], v248[1], v82, v294[0], v294[1]);
										if v249 {
											(v298, v299) = (0u32, v199);
											'l23: loop {
												'b32: {
													v300 = (v298 == 0u32);
													if v300 {
														v309 = v270;
														break 'b32;
													} else {
														v309 = v289;
														break 'b32;
													}
												}
												'b44: {
													v311 = eq64(v309, splat64((0i64 as i64) as u64));
													v312 = and_r(v248, v311);
													v313 = bic_r(v248, v312);
													v314 = bic_r(v313, v247);
													v315 = any(&v314);
													if v315 {
														(v321, v322) = (v314, 0u32);
														'l43: loop {
															'b63: {
																v323 = any(&v321);
																if v323 {
																	v328 = clt_r(splat(v322 as u32), v239);
																	v329 = and_r(v321, v328);
																	v330 = any(&v329);
																	if v330 {
																		v333 = 8u32.wrapping_mul(v322);
																		v334 = add_r(v265, splat(v333 as u32));
																		v337 = ld_u64((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v329, v334), 1);
																		{ let c0: R<2> = splat(v322 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(33280), v329[0], v329[1], v295[0], v295[1], v295[2], v295[3], v299[0], v299[1], c0[0], c0[1], v337[0], v337[1], v337[2], v337[3]) };
																		v339 = bic_r(v329, v247);
																		v340 = any(&v339);
																		if v340 {
																			v343 = v322.wrapping_add(1u32);
																			(v321, v322) = (v339, v343);
																			continue 'l43;
																		} else {
																			break 'b63;
																		}
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															'b88: {
																if9cf7d82670453b4(cx, fp.wrapping_add(33280), v314[0], v314[1], v295[0], v295[1], v295[2], v295[3], v299[0], v299[1], v239[0], v239[1], v309[0], v309[1], v309[2], v309[3]);
																if v300 {
																	v348 = (-1i64 as i32);
																	break 'b88;
																} else {
																	v348 = (1i64 as i32);
																	break 'b88;
																}
															}
															v350 = lda_u64(add64(v295, splat64(600u64 as u64)), v314);
															sta_u32(add64(v295, add64(v350, mul64(splat64(4u64 as u64), cat_w(v299, R([vdupq_n_u32(0); 2]))))), v314, splat(v348 as u32));
															{ let c0: R<2> = splat(v348 as u32); i089cef7ceae86991(cx, fp.wrapping_add(34816), v314[0], v314[1], v295[0], v295[1], v295[2], v295[3], v299[0], v299[1], c0[0], c0[1]) };
															v359 = bsl_r(v314, add_r(v299, splat(1u32 as u32)), v299);
															v319 = v359;
															break 'b44;
														}
													} else {
														v319 = v299;
														break 'b44;
													}
												}
												if v249 {
													v361 = v298.wrapping_add(1u32);
													if v249 {
														if ((v361 < 2u32)) {
															(v298, v299) = (v361, v319);
															continue 'l23;
														} else {
															v302 = v319;
															break 'b24;
														}
													} else {
														v302 = v319;
														break 'b24;
													}
												} else {
													v302 = v319;
													break 'b24;
												}
											}
										} else {
											v302 = v199;
											break 'b24;
										}
									}
									v303 = orr_r(v247, v248);
									(v252, v253) = (v303, v302);
									break 'b18;
								} else {
									(v252, v253) = (v247, v199);
									break 'b18;
								}
							} else {
								(v252, v253) = (v185, v199);
								break 'b18;
							}
						}
						v254 = bic_r(v186, v252);
						v255 = any(&v254);
						if v255 {
							'b31: {
								v369 = { let c0: R<4> = splat64(v136 as u64); let c1: R<4> = splat64(v148 as u64); i25c57a7fea01d3b2(cx, fp.wrapping_add(33280), v254[0], v254[1], c0[0], c0[1], c0[2], c0[3], v145, c1[0], c1[1], c1[2], c1[3], v122[0], v122[1], v170) };
								v371 = cne_r(v369, splat(4294967295u32 as u32));
								v372 = and_r(v254, v371);
								v373 = any(&v372);
								if v373 {
									v376 = { let c0: R<4> = splat64(v82 as u64); iff2b122b64559f73(cx, fp.wrapping_add(33280), v372[0], v372[1], c0[0], c0[1], c0[2], c0[3], v136, v139, v142, v145, v204, v148, v151, v122[0], v122[1], v170, v172) };
									v378 = ceq_r(v376, splat(4294967295u32 as u32));
									v379 = and_r(v372, v378);
									v380 = orr_r(v252, v379);
									v381 = bic_r(v372, v380);
									v382 = any(&v381);
									if v382 {
										'b40: {
											v389 = mul_r(splat(4u32 as u32), v376);
											v392 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v389, splat(2u32 as u32))));
											v395 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v381, v392), 1);
											v396 = cat_w(v395, R([vdupq_n_u32(0); 2]));
											v399 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v389, splat(1u32 as u32))));
											v402 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v381, v399), 1);
											v405 = add64(v396, sx64(v402));
											v406 = cne_r(v253, splat(268435455u32 as u32));
											v409 = and_r(v406, cne_r(v253, splat(268435454u32 as u32)));
											v410 = and_r(v381, v409);
											v411 = any(&v410);
											if v411 {
												v414 = add_r(splat(5u32 as u32), v174);
												v418 = ldg_u32_o((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v410, v414), 4);
												v419 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v410[0], v410[1], v82, v418[0], v418[1]);
												v420 = v419;
												(v438, v439) = (v410, 0u32);
												'l39: loop {
													'b57: {
														v440 = any(&v438);
														if v440 {
															v448 = clt_r(splat(v439 as u32), v203);
															v449 = and_r(v438, v448);
															v450 = any(&v449);
															if v450 {
																v453 = v420;
																v454 = ibd40fdf91a46598e(cx, fp.wrapping_add(33280), v449[0], v449[1], v82, v136, v139, v142, v145, v204, v148, v122[0], v122[1], v198[0], v198[1], v439);
																{ let c0: R<2> = splat(v439 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(33280), v449[0], v449[1], v453[0], v453[1], v453[2], v453[3], v253[0], v253[1], c0[0], c0[1], v454[0], v454[1], v454[2], v454[3]) };
																v456 = bic_r(v449, v380);
																v457 = any(&v456);
																if v457 {
																	v460 = v439.wrapping_add(1u32);
																	(v438, v439) = (v456, v460);
																	continue 'l39;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													'b80: {
														v442 = bic_r(v410, v380);
														v443 = v231;
														v444 = and_r(v442, v443);
														v445 = any(&v444);
														if v445 {
															v463 = v420;
															v464 = i8bda8e818e9bf8d0(cx, fp.wrapping_add(33280), v444[0], v444[1], v82, v136, v145, v204, v148, v122[0], v122[1]);
															if9cf7d82670453b4(cx, fp.wrapping_add(33280), v444[0], v444[1], v463[0], v463[1], v463[2], v463[3], v253[0], v253[1], v203[0], v203[1], v464[0], v464[1], v464[2], v464[3]);
															break 'b80;
														} else {
															break 'b80;
														}
													}
													v468 = v420;
													v470 = eq64(v396, splat64((0i64 as i64) as u64));
													v471 = bic_r(v442, v470);
													v472 = bsl_r(v471, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
													v474 = lda_u64_o(add64(v468, splat64(600u64 as u64)), v442);
													sta_u32_o(add64(v468, add64(v474, mul64(splat64(4u64 as u64), cat_w(v253, R([vdupq_n_u32(0); 2]))))), v442, v472);
													i089cef7ceae86991(cx, fp.wrapping_add(34816), v442[0], v442[1], v468[0], v468[1], v468[2], v468[3], v253[0], v253[1], v472[0], v472[1]);
													break 'b40;
												}
											} else {
												break 'b40;
											}
										}
										v425 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v389, splat(3u32 as u32))));
										v428 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v381, v425), 1);
										v429 = eq64(v396, v405);
										v432 = orr_r(v429, ceq_r(v428, splat(268435455u32 as u32)));
										v433 = and_r(v381, v432);
										v434 = orr_r(v380, v433);
										v435 = bic_r(v381, v434);
										v436 = any(&v435);
										if v436 {
											'b71: {
												v483 = { let c0: R<4> = splat64(v136 as u64); let c1: R<4> = splat64(v148 as u64); i25c57a7fea01d3b2(cx, fp.wrapping_add(35328), v435[0], v435[1], c0[0], c0[1], c0[2], c0[3], v145, c1[0], c1[1], c1[2], c1[3], v122[0], v122[1], v170) };
												v487 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v483), splat(4u32 as u32))));
												v490 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v435, v487), 1);
												v492 = add_r(splat(5u32 as u32), and_r(v490, splat(7)));
												v496 = ldg_u32_o((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v435, v492), 4);
												v497 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v435[0], v435[1], v82, v496[0], v496[1]);
												v498 = v497;
												v500 = lt64s(splat64((0i64 as i64) as u64), v396);
												v501 = and_r(v435, v500);
												v502 = any(&v501);
												if v502 {
													(v513, v514) = (v501, 0u32);
													'l70: loop {
														'b91: {
															v515 = any(&v513);
															if v515 {
																v533 = clt_r(splat(v514 as u32), v203);
																v534 = and_r(v513, v533);
																v535 = any(&v534);
																if v535 {
																	v538 = v498;
																	v539 = ibd40fdf91a46598e(cx, fp.wrapping_add(33280), v534[0], v534[1], v82, v136, v139, v142, v145, v204, v148, v122[0], v122[1], v198[0], v198[1], v514);
																	{ let c0: R<2> = splat(v514 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(33280), v534[0], v534[1], v538[0], v538[1], v538[2], v538[3], v428[0], v428[1], c0[0], c0[1], v539[0], v539[1], v539[2], v539[3]) };
																	v541 = bic_r(v534, v434);
																	v542 = any(&v541);
																	if v542 {
																		v545 = v514.wrapping_add(1u32);
																		(v513, v514) = (v541, v545);
																		continue 'l70;
																	} else {
																		break 'b91;
																	}
																} else {
																	break 'b91;
																}
															} else {
																break 'b91;
															}
														}
														v517 = bic_r(v501, v434);
														v518 = v498;
														if9cf7d82670453b4(cx, fp.wrapping_add(33280), v517[0], v517[1], v518[0], v518[1], v518[2], v518[3], v428[0], v428[1], v203[0], v203[1], v396[0], v396[1], v396[2], v396[3]);
														v521 = lda_u64_o(add64(v518, splat64(600u64 as u64)), v517);
														sta_u32_o(add64(v518, add64(v521, mul64(splat64(4u64 as u64), cat_w(v428, R([vdupq_n_u32(0); 2]))))), v517, splat((-1i64 as i32) as u32));
														{ let c0: R<2> = splat((-1i64 as i32) as u32); i089cef7ceae86991(cx, fp.wrapping_add(34816), v517[0], v517[1], v518[0], v518[1], v518[2], v518[3], v428[0], v428[1], c0[0], c0[1]) };
														v530 = bsl_r(v517, add_r(v428, splat(1u32 as u32)), v428);
														v507 = v530;
														break 'b71;
													}
												} else {
													v507 = v428;
													break 'b71;
												}
											}
											'b93: {
												v509 = lt64s(splat64((0i64 as i64) as u64), v405);
												v510 = and_r(v435, v509);
												v511 = any(&v510);
												if v511 {
													(v552, v553) = (v510, 0u32);
													'l92: loop {
														'b106: {
															v554 = any(&v552);
															if v554 {
																v570 = clt_r(splat(v553 as u32), v203);
																v571 = and_r(v552, v570);
																v572 = any(&v571);
																if v572 {
																	v575 = v498;
																	v576 = ibd40fdf91a46598e(cx, fp.wrapping_add(33280), v571[0], v571[1], v82, v136, v139, v142, v145, v204, v148, v122[0], v122[1], v198[0], v198[1], v553);
																	{ let c0: R<2> = splat(v553 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(33280), v571[0], v571[1], v575[0], v575[1], v575[2], v575[3], v507[0], v507[1], c0[0], c0[1], v576[0], v576[1], v576[2], v576[3]) };
																	v578 = bic_r(v571, v434);
																	v579 = any(&v578);
																	if v579 {
																		v582 = v553.wrapping_add(1u32);
																		(v552, v553) = (v578, v582);
																		continue 'l92;
																	} else {
																		break 'b106;
																	}
																} else {
																	break 'b106;
																}
															} else {
																break 'b106;
															}
														}
														v556 = bic_r(v510, v434);
														v557 = v498;
														if9cf7d82670453b4(cx, fp.wrapping_add(33280), v556[0], v556[1], v557[0], v557[1], v557[2], v557[3], v507[0], v507[1], v203[0], v203[1], v405[0], v405[1], v405[2], v405[3]);
														v560 = lda_u64_o(add64(v557, splat64(600u64 as u64)), v556);
														sta_u32_o(add64(v557, add64(v560, mul64(splat64(4u64 as u64), cat_w(v507, R([vdupq_n_u32(0); 2]))))), v556, splat((1i64 as i32) as u32));
														{ let c0: R<2> = splat((1i64 as i32) as u32); i089cef7ceae86991(cx, fp.wrapping_add(34816), v556[0], v556[1], v557[0], v557[1], v557[2], v557[3], v507[0], v507[1], c0[0], c0[1]) };
														break 'b93;
													}
												} else {
													break 'b93;
												}
											}
											v550 = orr_r(v434, v435);
											v385 = v550;
											break 'b31;
										} else {
											v385 = v434;
											break 'b31;
										}
									} else {
										v385 = v380;
										break 'b31;
									}
								} else {
									v385 = v252;
									break 'b31;
								}
							}
							v386 = bic_r(v254, v385);
							v387 = any(&v386);
							if v387 {
								v586 = ceq_r(v253, splat(268435455u32 as u32));
								v587 = and_r(v386, v586);
								v588 = orr_r(v385, v587);
								v589 = bic_r(v386, v588);
								v590 = any(&v589);
								if v590 {
									'b60: {
										v593 = (((v152 as u64)) as *const u32).read_unaligned();
										v597 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v593 as u32), v122), splat(2u32 as u32))));
										v600 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v589, v597), 1);
										v602 = v600;
										v603 = ia611c04c60a3ec92(cx, fp.wrapping_add(33280), v589[0], v589[1], v136, v145, v148, v122[0], v122[1], v170, v172);
										v604 = i580017a0c4e4844f(cx, fp.wrapping_add(33280), v589[0], v589[1], v82, v136, v139, v142, v145, v204, v148, v151, v122[0], v122[1], v198[0], v198[1], v603[0], v603[1], v170, v172);
										v606 = and_r(v231, splat(if ((v220 != 0u32)) { u32::MAX } else { 0 }));
										v607 = v606;
										v608 = and_r(v589, v607);
										v609 = any(&v608);
										if v609 {
											v612 = fla((fp as u64).wrapping_add(28160), 128);
											v613 = { let c0: R<4> = splat64(v82 as u64); let c1: R<4> = splat64(v136 as u64); let c2: R<4> = splat64(v139 as u64); let c3: R<4> = splat64(v142 as u64); let c4: R<4> = splat64(v145 as u64); let c5: R<4> = splat64(v204 as u64); let c6: R<4> = splat64(v148 as u64); i3039badc159f425b(cx, fp.wrapping_add(33280), v608[0], v608[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], v122[0], v122[1], v198[0], v198[1], v612[0], v612[1], v612[2], v612[3]) };
											break 'b60;
										} else {
											break 'b60;
										}
									}
									'b87: {
										v616 = v602;
										v618 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v616.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
										v619 = and_r(v589, v618);
										v620 = any(&v619);
										if v620 {
											'b94: {
												v622 = (((v205 as u64)) as *const u32).read_unaligned();
												v623 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v619[0], v619[1], v82, v622);
												v624 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v82 as u64) as *const u8, (v624 as u64) as *mut u8, 176);
												v626 = mul_r(splat(8u32 as u32), v173);
												v629 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v626, splat(2u32 as u32))));
												v631 = add64(splat64(v145 as u64), cat_w(v629, R([vdupq_n_u32(0); 2])));
												v632 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v619, v629), 1);
												v633 = i7bd1eca3785f35bf(cx, fp.wrapping_add(40960), v619[0], v619[1], v624, v151, v604[0], v604[1], v203[0], v203[1], v632[0], v632[1]);
												v634 = mul_r(splat(8u32 as u32), v253);
												v637 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(0u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v637, 1, v619, v173);
												v643 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(1u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v643, 1, v619, v633);
												v649 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(2u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v649, 1, v619, splat(0u32 as u32));
												v655 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(3u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v655, 1, v619, splat(268435455u32 as u32));
												v661 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(4u32 as u32))));
												v663 = add64(splat64(v623 as u64), cat_w(v661, R([vdupq_n_u32(0); 2])));
												v664 = and_r(v619, v607);
												v665 = bic_r(v619, v607);
												v666 = any(&v664);
												if v666 {
													v673 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v664, v629), 1);
													v676 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v626, splat(1u32 as u32))));
													v679 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v664, v676), 1);
													v681 = { let c0: R<2> = sub_r(v679, splat(1u32 as u32)); ib1bfd41682c3cedf(cx, fp.wrapping_add(33280), v664[0], v664[1], v82, v673[0], v673[1], v633[0], v633[1], c0[0], c0[1]) };
													v682 = lo::<2, 4>(v681);
													v685 = v682;
													break 'b94;
												} else {
													v685 = splat(v59 as u32);
													break 'b94;
												}
											}
											'b107: {
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v661, 1, v619, bsl_r(v665, splat(0u32 as u32), v685));
												v690 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(5u32 as u32))));
												v692 = add64(splat64(v623 as u64), cat_w(v690, R([vdupq_n_u32(0); 2])));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v690, 1, v619, bsl_r(v665, splat(0u32 as u32), splat(1u32 as u32)));
												v697 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(6u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v697, 1, v619, splat(0u32 as u32));
												v703 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v634, splat(7u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v623 as u64))) as *mut u8, v703, 1, v619, splat(0u32 as u32));
												if v666 {
													v708 = (((v208 as u64)) as *const u32).read_unaligned();
													v709 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v664[0], v664[1], v82, v708);
													v710 = fla((fp as u64).wrapping_add(28160), 128);
													v712 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v174.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
													{ let c0: R<4> = splat64(v82 as u64); let c1: R<4> = splat64(v145 as u64); let c2: R<4> = splat64(v204 as u64); let c3: R<4> = splat64(v709 as u64); let c4: R<2> = splat(if false { u32::MAX } else { 0 }); let c5: R<2> = orr_r(v712, add_r(v253, splat(1u32 as u32))); i92e3e32a76fbcd5e(cx, fp.wrapping_add(33280), v664[0], v664[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v174[0], v174[1], v710[0], v710[1], v710[2], v710[3], v203[0], v203[1], c4[0], c4[1], c5[0], c5[1]) };
													break 'b107;
												} else {
													break 'b107;
												}
											}
											v718 = orr_r(v588, v619);
											v669 = v718;
											break 'b87;
										} else {
											v669 = v588;
											break 'b87;
										}
									}
									v670 = bic_r(v589, v669);
									v671 = any(&v670);
									if v671 {
										v720 = add_r(splat(5u32 as u32), v174);
										v724 = ldg_u32_o((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v670, v720), 4);
										v725 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v670[0], v670[1], v82, v724[0], v724[1]);
										(v728, v729) = (v670, 0u32);
										'l103: loop {
											'b114: {
												v730 = any(&v728);
												if v730 {
													v737 = clt_r(splat(v729 as u32), v203);
													v738 = and_r(v728, v737);
													v739 = any(&v738);
													if v739 {
														v742 = ibd40fdf91a46598e(cx, fp.wrapping_add(33280), v738[0], v738[1], v82, v136, v139, v142, v145, v204, v148, v122[0], v122[1], v198[0], v198[1], v729);
														{ let c0: R<2> = splat(v729 as u32); if9cf7d82670453b4(cx, fp.wrapping_add(33280), v738[0], v738[1], v725[0], v725[1], v725[2], v725[3], v253[0], v253[1], c0[0], c0[1], v742[0], v742[1], v742[2], v742[3]) };
														v744 = bic_r(v738, v669);
														v745 = any(&v744);
														if v745 {
															v748 = v729.wrapping_add(1u32);
															(v728, v729) = (v744, v748);
															continue 'l103;
														} else {
															break 'b114;
														}
													} else {
														break 'b114;
													}
												} else {
													break 'b114;
												}
											}
											'b119: {
												v732 = v231;
												v733 = and_r(v670, v732);
												v734 = any(&v733);
												if v734 {
													v754 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v604), splat(2u32 as u32))));
													v757 = ldg_u32_o((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v733, v754), 1);
													{ let c0: R<4> = cat_w(sub_r(splat(4294967295u32 as u32), v757), R([vdupq_n_u32(0); 2])); if9cf7d82670453b4(cx, fp.wrapping_add(33280), v733[0], v733[1], v725[0], v725[1], v725[2], v725[3], v253[0], v253[1], v203[0], v203[1], c0[0], c0[1], c0[2], c0[3]) };
													break 'b119;
												} else {
													break 'b119;
												}
											}
											'b122: {
												v764 = lda_u64_o(add64(v725, splat64(600u64 as u64)), v670);
												sta_u32_o(add64(v725, add64(v764, mul64(splat64(4u64 as u64), cat_w(v253, R([vdupq_n_u32(0); 2]))))), v670, v616);
												i089cef7ceae86991(cx, fp.wrapping_add(34816), v670[0], v670[1], v725[0], v725[1], v725[2], v725[3], v253[0], v253[1], v616[0], v616[1]);
												v772 = and_r(v670, v607);
												v773 = any(&v772);
												if v773 {
													v775 = (((v208 as u64)) as *const u32).read_unaligned();
													v776 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v772[0], v772[1], v82, v775);
													v777 = fla((fp as u64).wrapping_add(28160), 128);
													v778 = (fp as u64).wrapping_add(33280);
													core::ptr::copy((v82 as u64) as *const u8, (v778 as u64) as *mut u8, 176);
													v783 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(2u32 as u32))));
													v786 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v772, v783), 1);
													v787 = i7bd1eca3785f35bf(cx, fp.wrapping_add(40960), v772[0], v772[1], v778, v151, v604[0], v604[1], v203[0], v203[1], v786[0], v786[1]);
													v788 = cne_r(v787, splat(4294967295u32 as u32));
													v789 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v174.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													{ let c0: R<4> = splat64(v82 as u64); let c1: R<4> = splat64(v145 as u64); let c2: R<4> = splat64(v204 as u64); let c3: R<4> = splat64(v776 as u64); let c4: R<2> = orr_r(v789, add_r(v253, splat(1u32 as u32))); i92e3e32a76fbcd5e(cx, fp.wrapping_add(33280), v772[0], v772[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v174[0], v174[1], v777[0], v777[1], v777[2], v777[3], v203[0], v203[1], v788[0], v788[1], c4[0], c4[1]) };
													break 'b122;
												} else {
													break 'b122;
												}
											}
											v797 = and_r(v606, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v616.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v798 = and_r(v670, v797);
											v799 = any(&v798);
											if v799 {
												v801 = (((v208 as u64)) as *const u32).read_unaligned();
												v802 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v798[0], v798[1], v82, v801);
												v803 = (((v205 as u64)) as *const u32).read_unaligned();
												v804 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v798[0], v798[1], v82, v803);
												v806 = (((v804.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
												{ let c0: R<4> = splat64(v802 as u64); let c1: R<2> = splat(v806 as u32); ie219542852171c18(cx, fp.wrapping_add(33280), v798[0], v798[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v174[0], v174[1], v725[0], v725[1], v725[2], v725[3], v253[0], v253[1]) };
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
						} else {
							return ;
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
}

