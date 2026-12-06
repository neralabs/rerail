//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `order_fences_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic170ecdcb10a1a58(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v41: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v69: R<4>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v126: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<2>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v151: u64;
	let mut v153: u64;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: bool;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v175: u32;
	let mut v171: u32;
	let mut v177: u32;
	v6 = k;
	v41 = false;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7680);
	v55 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v6, v61);
	v63 = bic_r(v6, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v47 == 0u32)) {
				v69 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v54 as u64); 8], &v63, 176);
				v71 = (l64(v69)[first(&v63) & 7] as u64);
				v72 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v63, v71);
				if ((v72 != 0u64)) {
					(((v72.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v49)) {
					(v85, v86, v87) = (0u32, splat(v46 as u32), splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v63, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v63, ceq_r(v126, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v63, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v63, v116);
							if v118 {
								v144 = a1.wrapping_add((((v85.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v85.wrapping_mul(v53) as u64)));
								v148 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v54 as u64); 8], &v117, 176);
								v150 = fla((cx.fp as u64).wrapping_add(32512), 144);
								v151 = (l64(v148)[first(&v117) & 7] as u64);
								ic7ca046f2a9ad411(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v117, v151, v144, v147);
								v153 = (cx.fp as u64).wrapping_add(52224);
								cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 144), [(v153 as u64); 8], &v117, 144);
								v156 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(112u64)) as *const u8, iota(0), 144);
								v158 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32512).wrapping_add(136u64)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
								v159 = bsl_r(v117, v156, v86);
								v160 = bsl_r(v117, v158, v87);
								v162 = (((v144.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v163 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v117, v151, v162);
								v164 = (words2(v160)[first(&v117) & 7] != 0);
								if v164 {
									(v167, v168, v169) = (0u32, v159, v160);
									break 'b27;
								} else {
									v175 = (words2(v159)[first(&v117) & 7] as u32);
									(v167, v168, v169) = (v175, v159, v160);
									break 'b27;
								}
							} else {
								(v167, v168, v169) = (v46, v86, v87);
								break 'b27;
							}
						}
						v171 = (words2(bsl_r(v139, splat(0u32 as u32), splat(v167 as u32)))[first(&v63) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v63, v94, a3, v171);
						if v64 {
							v177 = v85.wrapping_add(1u32);
							if v64 {
								if ((v177 < v49)) {
									(v85, v86, v87) = (v177, v168, v169);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v63, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encplan_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic180ebc44dccd528(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		i631850ca9559c62b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v46 = (((v34 as u64)) as *const u64).read_unaligned();
		v48 = (((v46.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v48 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			if ((v44 != 0u32)) {
				v54 = 1u32;
				break 'b3;
			} else {
				v54 = 0u32;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1833e64f41c2fb8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v34: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: u64;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v97: u32;
	v3 = k;
	v15 = and_r(a1, splat(7));
	v16 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v17 = a2.checked_div(8u32).unwrap_or(0);
	(v19, v20) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v21 = if8fed270a270e67e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v19, v20);
			v23 = cge_r(v15, splat(v20 as u32));
			v24 = and_r(v3, v23);
			v26 = bsl_w(v24, add64(v19, v21), v19);
			v27 = any(&v3);
			if v27 {
				v34 = v20.wrapping_shl(1u32 as u32);
				if v27 {
					if ((v34 < 8u32)) {
						(v19, v20) = (v26, v34);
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
		'b11: {
			v30 = ceq_r(v15, splat(7u32 as u32));
			v31 = and_r(v3, v30);
			v32 = any(&v31);
			if v32 {
				v42 = mul_r(splat(2u32 as u32), v16);
				v45 = add64(splat64(a3 as u64), mul64(cat_w(v42, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v42); stj_u32(v31, (lo::<2, 4>(v26)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v48 = add_r(v42, splat(1u32 as u32));
				v51 = add64(splat64(a3 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v48); stj_u32(v31, (lo::<2, 4>(shr64(v26, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v17)) {
				(v60, v61, v62) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v60);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v60 as u32), v16);
					v79 = bic_r(v3, v78);
					v81 = add64(v61, bsl_w(v79, splat64(0u64 as u64), splat64(v76 as u64)));
					v82 = v62.wrapping_add(v76);
					if v27 {
						v97 = v60.wrapping_add(1u32);
						if v27 {
							if ((v97 < v17)) {
								(v60, v61, v62) = (v97, v81, v82);
								continue 'l14;
							} else {
								(v84, v85) = (v81, v82);
								break 'b15;
							}
						} else {
							(v84, v85) = (v81, v82);
							break 'b15;
						}
					} else {
						(v84, v85) = (v81, v82);
						break 'b15;
					}
				}
			} else {
				(v84, v85) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v88 = sub64(add64(v84, v26), a0);
		v89 = fla((cx.fp as u64).wrapping_add(3072), 16);
		{ let i = words2(iota(0)); stj_u64(v3, v88, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v3, splat64(v85 as u64), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		return ;
	}
}

/// `plan_order_order_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1edcede5022a4d6(cx: Cx) {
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
	i2ba20bf9d198c37d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `intern_made_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic23a025b92030af8(cx: Cx) {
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
	ib825beaa62e912cd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_view`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2440c71df356882(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v24: R<2>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v200: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v198: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v239: R<4>;
	let mut v244: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: u32;
	v24 = k;
	v38 = 0u32;
	v49 = (l64(a0)[first(&v24) & 7] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24) & 7] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
						v171 = orr_r(v169, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))))));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							v235 = 0u32;
							'l33: loop {
								v239 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v244 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								sta_u32(v239, v112, v244);
								if v157 {
									v257 = v235.wrapping_add(1u32);
									if v157 {
										if ((v257 < 8u32)) {
											v235 = v257;
											continue 'l33;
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
					}
					v247 = add64(a2, splat64(96u64 as u64));
					v249 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v247, v112, v249);
					v252 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v253 = bsl_r(v112, v252, v156);
					v179 = v253;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 2])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v267 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
					v270 = v267;
					break 'b30;
				} else {
					v270 = splat(v38 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v270));
			return ;
		}
	} else {
		i6372270d1f2aff54(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v49, a1, v53);
		return ;
	}
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic27173e3ff54de5f(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v17 = v16;
	v18 = and_r(v2, v17);
	v19 = bic_r(v2, v18);
	v20 = mul64(splat64(v7 as u64), v10);
	v22 = add64(v20, mul64(splat64(v8 as u64), v9));
	v24 = lt64(splat64(4294967295u64 as u64), v22);
	v25 = and_r(v19, v24);
	v26 = orr_r(v18, v25);
	v27 = bic_r(v19, v26);
	v28 = mul64(splat64(v8 as u64), v10);
	v30 = add64(v28, shl64(v22, (32u64 as u32) % 64));
	v32 = lt64(v30, v28);
	v33 = bic_r(v27, v32);
	return bsl_w(v27, bsl_w(v33, v30, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `probe_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic29f3c02a7cf5da7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v36: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v101: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v111: u32;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v142: R<4>;
	let mut v129: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v143: bool;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v169: u32;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v145: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v166: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v23 = ib422d85650ff4e46(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(splat(v29 as u32), v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v50 = lda_u32(add64(v24, splat64(((v46.wrapping_add(4u32) as u64)) as u64)), v41);
					v55 = lda_u64(add64(v23, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64)) as u64)), v41);
					v58 = lda_u32(add64(v24, splat64(((v46 as u64)) as u64)), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = add64(a0, splat64(304u64 as u64));
					v64 = lda_u32(v63, v62);
					v66 = and_r(v60, ceq_r(v50, v64));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, 0u32, v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(splat(v72 as u32), v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, splat64(((v46.wrapping_add(8u32).wrapping_add(v72) as u64)) as u64)), v88);
									v97 = v96;
									v99 = lda_u64(add64(a0, splat64(280u64 as u64)), v88);
									v101 = (4u32.wrapping_mul(v72) as u64);
									v106 = bsl_r(v88, ceq_r(v97, and_r((lo::<2, 4>(shr64(v99, (v101 as u32) % 64))), splat(15u32 as u32))), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v111 = v72.wrapping_add(1u32);
										(v71, v72, v73) = (v107, v111, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b21: {
									v114 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v115 = lda_u32(v63, v82);
									v117 = cgt_r(v115, splat(1u32 as u32));
									v118 = and_r(v82, v117);
									v119 = any(&v118);
									if v119 {
										(v140, v141, v142) = (v118, 0u32, splat64(2611923443488327891u64 as u64));
										'l20: loop {
											'b28: {
												v143 = any(&v140);
												if v143 {
													v151 = lda_u32(v63, v140);
													v153 = clt_r(splat(v141 as u32), v151);
													v154 = and_r(v140, v153);
													v155 = any(&v154);
													if v155 {
														v158 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v154, a0, v141);
														v160 = i6707d5b2d76dc0e7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v154, 0u64, 0u32, v142, v158);
														v161 = bsl_w(v154, v160, v142);
														v162 = bic_r(v154, v30);
														v163 = any(&v162);
														if v163 {
															v166 = v141.wrapping_add(1u32);
															(v140, v141, v142) = (v162, v166, v161);
															continue 'l20;
														} else {
															v145 = v161;
															break 'b28;
														}
													} else {
														v145 = v142;
														break 'b28;
													}
												} else {
													v145 = v142;
													break 'b28;
												}
											}
											v146 = bic_r(v118, v30);
											v147 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v146, 0u64, 0u32, v145, 24301u64);
											v149 = bsl_w(v146, v147, v114);
											v129 = v149;
											break 'b21;
										}
									} else {
										v129 = v114;
										break 'b21;
									}
								}
								v130 = lo::<2, 4>(v55);
								v132 = iac931384489f5fc6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v129);
								v133 = i47ac5759187fb97f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v130, v132);
								v135 = ceq_r(v133, splat(0u32 as u32));
								v136 = and_r(v82, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v31);
								v138 = orr_r(v30, v136);
								(v122, v123) = (v138, v137);
								break 'b19;
							} else {
								(v122, v123) = (v30, v31);
								break 'b19;
							}
						}
						v124 = bic_r(v41, v122);
						v125 = any(&v124);
						if v125 {
							v169 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31) = (v124, v169, v122, v123);
							continue 'l1;
						} else {
							(v34, v35) = (v122, v123);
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
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2b08ea100c89809(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i6dd94a9b041f6797(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `reach`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2f5eafc92fb50b9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic315b529c26cb313(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v26: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v9 = (v8 == 4294967295u32);
		if v9 {
			v13 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b8: {
				if v9 {
					v26 = splat(0u32 as u32);
					break 'b8;
				} else {
					v19 = fla((cx.fp as u64).wrapping_add(13568), 80);
					i7a6bc6221df391f6(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v8);
					v21 = fla((cx.fp as u64).wrapping_add(25600), 80);
					cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(25600), &v0, 80);
					v24 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v26 = v24;
					break 'b8;
				}
			}
			v27 = cge_r(a1, v26);
			v13 = v27;
			break 'b3;
		}
	}
	'b9: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v29 = ia2bb7743ab0dd616(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v8, a1);
			v31 = bsl_r(v15, ceq_r(v29, R([vdupq_n_u32(0); 2])), v13);
			v34 = v31;
			break 'b9;
		} else {
			v34 = v13;
			break 'b9;
		}
	}
	v35 = v34;
	v36 = and_r(v0, v35);
	v37 = bic_r(v0, v36);
	return bsl_r(v37, a1, splat(4294967295u32 as u32));
}

/// `refs_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic3203bd5d03fcace(cx: Cx) {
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
	i9e37043feab7be31(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic3303a9196824a96(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = 0u32;
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v64 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v57.wrapping_mul(a1).wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, splat(v66 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v44 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
	{ let i = words2(v34); stj_u32(v2, mul_r(splat(((v44 as i32)) as u32), a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic37771ac5859612c(cx: Cx) {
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
	i662b6788ec4b89b5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic3e9a9d54db8e9a8(cx: Cx) {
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
	i0889f026a659d73f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `names_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic3fd450e5aa9dad3(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: u64;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v79: R<2>;
	'b5: {
		v1 = k;
		v14 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v15 = a0.wrapping_add(8u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v17 = a0.wrapping_add(40u64);
		v18 = (((v15 as u64)) as *const u64).read_unaligned();
		v19 = ice38525a99021318(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v1, v16, v17, v18, a1);
		v21 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v19));
		v24 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v1, v21), 1);
		v25 = and_r(v24, splat(65535u32 as u32));
		v26 = fla((cx.fp as u64).wrapping_add(768), 56);
		v27 = fla((cx.fp as u64).wrapping_add(6144), 24);
		zrob((cx.fp as u64).wrapping_add(6144), &v1, 24);
		v29 = (((a0 as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v1, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v31 = fla((cx.fp as u64).wrapping_add(6152), 24);
		v32 = (((v15 as u64)) as *const u64).read_unaligned();
		v33 = (((v15 as u64)) as *const u64).read_unaligned();
		v34 = ib82a2f60989276a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v32, v17, v33, a1);
		{ let i = words2(iota(0)); stj_u32(v1, v34, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(6156), 24);
		v37 = (((v15 as u64)) as *const u64).read_unaligned();
		v38 = (((v15 as u64)) as *const u64).read_unaligned();
		v39 = ibab55ca5b5d3b5fc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v37, v17, v38, a1);
		{ let i = words2(iota(0)); stj_u32(v1, v39, |j| (((cx.fp as u64).wrapping_add(6156)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(6160), 24);
		{ let i = words2(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(6144), &v1, 24);
		v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v48 = fla((cx.fp as u64).wrapping_add(817), 56);
		v49 = ceq_r(v25, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v1, and_r(orr_r(v49, ceq_r(v25, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v53 = fla((cx.fp as u64).wrapping_add(816), 56);
		v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v55 = v54;
		v56 = bic_r(v1, v55);
		v57 = any(&v56);
		if v57 {
			'b6: {
				v59 = cge_r(v25, splat(51u32 as u32));
				v60 = v59;
				v61 = and_r(v56, v60);
				v62 = any(&v61);
				if v62 {
					v74 = i0c3a624ff550cfc1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v61, splat64(a0 as u64), a1);
					v75 = bsl_r(v61, v74, v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = bsl_r(v56, v78, v54);
			v65 = v79;
			break 'b5;
		} else {
			v65 = v54;
			break 'b5;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v1, and_r(v65, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(818), 56);
	v69 = i2bacd24b4b731e73(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, splat64(a0 as u64), a1, add64(v26, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v1, and_r(v69, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v71 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic41e6efc46d7b9c3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v27: R<2>;
	let mut v58: R<2>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<2>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v144: R<2>;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: u64;
	let mut v157: u64;
	let mut v160: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v171: R<2>;
	let mut v172: u32;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v182: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v193: u32;
	let mut v194: bool;
	let mut v245: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v295: R<2>;
	let mut v296: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v260: bool;
	let mut v297: bool;
	let mut v210: u32;
	let mut v214: u32;
	let mut v215: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<2>;
	let mut v265: u32;
	let mut v270: u32;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v345: R<2>;
	let mut v346: u32;
	let mut v233: bool;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v224: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v306: u32;
	let mut v310: u32;
	let mut v311: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v317: u32;
	let mut v319: bool;
	let mut v347: bool;
	let mut v238: R<2>;
	let mut v240: u32;
	let mut v284: u32;
	let mut v322: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v356: u32;
	let mut v360: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v387: bool;
	let mut v292: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v402: u32;
	let mut v405: u32;
	let mut v409: u32;
	let mut v413: u32;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v342: u32;
	let mut v377: u32;
	let mut v422: bool;
	let mut v433: R<2>;
	let mut v434: u32;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v562: u32;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v440: bool;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v575: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v550: u32;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v453: u32;
	let mut v457: u32;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v471: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v477: u32;
	let mut v592: u32;
	let mut v595: u32;
	let mut v599: u32;
	let mut v603: u32;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v611: R<2>;
	let mut v612: i64;
	let mut v613: i32;
	let mut v614: i64;
	let mut v615: u32;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v920: u64;
	let mut v921: u32;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v639: bool;
	let mut v653: R<2>;
	let mut v654: u32;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v962: u64;
	let mut v964: u32;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: bool;
	let mut v547: u32;
	let mut v498: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v663: bool;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v972: u64;
	let mut v506: bool;
	let mut v509: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v917: u32;
	let mut v523: u32;
	let mut v527: u32;
	let mut v528: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v534: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v671: u32;
	let mut v676: u32;
	let mut v680: u32;
	let mut v681: u32;
	let mut v685: u32;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v699: u32;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v705: u32;
	let mut v540: bool;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v545: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v727: u64;
	let mut v728: u32;
	let mut v731: R<2>;
	let mut v732: u32;
	let mut v733: R<2>;
	let mut v914: u32;
	let mut v734: bool;
	let mut v762: bool;
	let mut v736: R<2>;
	let mut v766: R<2>;
	let mut v769: R<2>;
	let mut v737: R<2>;
	let mut v742: R<2>;
	let mut v743: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v751: u64;
	let mut v752: u32;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: u32;
	let mut v757: R<2>;
	let mut v758: u32;
	let mut v760: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v774: bool;
	let mut v877: R<2>;
	let mut v878: u32;
	let mut v879: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v821: bool;
	let mut v782: u32;
	let mut v784: R<2>;
	let mut v787: R<2>;
	let mut v880: bool;
	let mut v826: u32;
	let mut v827: u32;
	let mut v828: bool;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v834: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: bool;
	let mut v882: R<2>;
	let mut v840: bool;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: bool;
	let mut v794: u32;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v845: R<2>;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v856: R<2>;
	let mut v903: u32;
	let mut v906: R<2>;
	let mut v908: R<4>;
	let mut v909: R<2>;
	let mut v857: bool;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (cx.fp as u64).wrapping_add(7936);
	v89 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v91 = (cx.fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v121 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v116, splat(v121 as u32));
			v123 = v122;
			v124 = bic_r(v27, v123);
			v125 = any(&v124);
			if v125 {
				'b8: {
					v128 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v129 = (v128 != 0u32);
					if v129 {
						v144 = splat(if v129 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v140 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v124, splat(if ((v140 != 0u32)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v144 = v142;
						break 'b8;
					}
				}
				v145 = bsl_r(v124, v144, v122);
				v132 = v145;
				break 'b7;
			} else {
				v132 = v122;
				break 'b7;
			}
		}
		v133 = v132;
		v134 = and_r(v27, v133);
		v135 = bic_r(v27, v134);
		v136 = any(&v135);
		if v136 {
			v148 = cne_r(v116, splat(0u32 as u32));
			v149 = and_r(v135, v148);
			v150 = orr_r(v134, v149);
			v151 = bic_r(v135, v150);
			v152 = any(&v151);
			if v152 {
				v155 = (cx.fp as u64).wrapping_add(26880);
				idca692cf6ee881ee(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v157 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v157 as u64) as *const u8, (v155 as u64) as *mut u8, 216);
				v160 = (((v155.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v162 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v163 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v162);
				v164 = i22776404fd3a6361(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v166 = (((v163.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v167 = v163.wrapping_add(504u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				(v171, v172) = (v151, 0u32);
				'l13: loop {
					'b18: {
						v173 = any(&v171);
						if v173 {
							v176 = splat(if ((v172 < v164)) { u32::MAX } else { 0 });
							v177 = and_r(v171, v176);
							v178 = any(&v177);
							if v178 {
								'b23: {
									v182 = 2784u32.wrapping_add(16u32.wrapping_mul(v172));
									v185 = (((v163.wrapping_add(((v182 as u64))) as u64)) as *const u32).read_unaligned();
									v189 = (((v163.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v193 = (((v163.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (v193 == 0u32);
									if v194 {
										v198 = bsl_r(v177, splat(if ((v189 > 0u32)) { u32::MAX } else { 0 }), splat(if v194 { u32::MAX } else { 0 }));
										v201 = v198;
										break 'b23;
									} else {
										v201 = splat(if v194 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v202 = v201;
									v203 = and_r(v177, v202);
									v204 = any(&v203);
									if v204 {
										'b40: {
											v210 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
											v214 = (((v163.wrapping_add(((v210.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = (v214 != 0u32);
											v216 = splat(if v215 { u32::MAX } else { 0 });
											v217 = and_r(v203, v216);
											v218 = any(&v217);
											if v218 {
												v233 = i82956a2cc830246d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v217, v163, v210);
												v234 = bsl_r(v217, splat(if v233 { u32::MAX } else { 0 }), splat(if v215 { u32::MAX } else { 0 }));
												v237 = v234;
												break 'b40;
											} else {
												v237 = splat(if v215 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v238 = bsl_r(v203, v237, splat(if false { u32::MAX } else { 0 }));
										v221 = v238;
										break 'b35;
									} else {
										v221 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v224 = v163.wrapping_add(((v182.wrapping_add(8u32) as u64)));
								v225 = v221;
								v226 = bic_r(v177, v225);
								v228 = (words2(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[first(&v177) & 7] as u32);
								(((v224 as u64)) as *mut u32).write_unaligned(v228);
								v230 = bic_r(v177, v150);
								v231 = any(&v230);
								if v231 {
									v240 = v172.wrapping_add(1u32);
									(v171, v172) = (v230, v240);
									continue 'l13;
								} else {
									(v243, v244) = (v151, 0u32);
									break 'b18;
								}
							} else {
								(v243, v244) = (v151, 0u32);
								break 'b18;
							}
						} else {
							(v243, v244) = (v151, 0u32);
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v245 = any(&v243);
							if v245 {
								v248 = splat(if ((v244 < v164)) { u32::MAX } else { 0 });
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									'b36: {
										v254 = 2784u32.wrapping_add(16u32.wrapping_mul(v244));
										v257 = v163.wrapping_add(((v254.wrapping_add(8u32) as u64)));
										v258 = (((v257 as u64)) as *const u32).read_unaligned();
										v260 = (((v258 & 1u32)) != 0u32);
										if v260 {
											v265 = (((v163.wrapping_add(((v254 as u64))) as u64)) as *const u32).read_unaligned();
											v270 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v265)) as u64))) as u64)) as *const u32).read_unaligned();
											v274 = (((v163.wrapping_add(((v270.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v275 = i7f8808af1332058f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v249, v163, v164, v166, v274, v274);
											v276 = bsl_r(v249, splat(if v275 { u32::MAX } else { 0 }), splat(if v260 { u32::MAX } else { 0 }));
											v279 = v276;
											break 'b36;
										} else {
											v279 = splat(if v260 { u32::MAX } else { 0 });
											break 'b36;
										}
									}
									'b49: {
										v280 = v279;
										v281 = and_r(v249, v280);
										v282 = any(&v281);
										if v282 {
											v284 = (((v257 as u64)) as *const u32).read_unaligned();
											(((v257 as u64)) as *mut u32).write_unaligned(((v284 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v289 = bic_r(v249, v150);
									v290 = any(&v289);
									if v290 {
										v292 = v244.wrapping_add(1u32);
										(v243, v244) = (v289, v292);
										continue 'l18;
									} else {
										(v295, v296) = (v151, 0u32);
										break 'b26;
									}
								} else {
									(v295, v296) = (v151, 0u32);
									break 'b26;
								}
							} else {
								(v295, v296) = (v151, 0u32);
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v297 = any(&v295);
								if v297 {
									v300 = splat(if ((v296 < v164)) { u32::MAX } else { 0 });
									v301 = and_r(v295, v300);
									v302 = any(&v301);
									if v302 {
										'b50: {
											v306 = 2784u32.wrapping_add(16u32.wrapping_mul(v296));
											v310 = (((v163.wrapping_add(((v306.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v311 = (v310 == 0u32);
											v312 = splat(if v311 { u32::MAX } else { 0 });
											v313 = and_r(v301, v312);
											v317 = (((base_on(&v313, (v163.wrapping_add(((v306.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v319 = (v311 & ((v317 > 0u32)));
											if v319 {
												v322 = ieb31bae5a8fe2545(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v301, v163, v164, v166, v296);
												v323 = bsl_r(v301, splat(if v322 { u32::MAX } else { 0 }), splat(if v319 { u32::MAX } else { 0 }));
												v326 = v323;
												break 'b50;
											} else {
												v326 = splat(if v319 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v327 = v326;
											v328 = and_r(v301, v327);
											v329 = any(&v328);
											if v329 {
												v333 = v163.wrapping_add(((v306.wrapping_add(8u32) as u64)));
												v334 = (((v333 as u64)) as *const u32).read_unaligned();
												(((v333 as u64)) as *mut u32).write_unaligned(((v334 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v339 = bic_r(v301, v150);
										v340 = any(&v339);
										if v340 {
											v342 = v296.wrapping_add(1u32);
											(v295, v296) = (v339, v342);
											continue 'l26;
										} else {
											(v345, v346) = (v151, 0u32);
											break 'b39;
										}
									} else {
										(v345, v346) = (v151, 0u32);
										break 'b39;
									}
								} else {
									(v345, v346) = (v151, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v347 = any(&v345);
									if v347 {
										v350 = splat(if ((v346 < v164)) { u32::MAX } else { 0 });
										v351 = and_r(v345, v350);
										v352 = any(&v351);
										if v352 {
											'b63: {
												v356 = 2784u32.wrapping_add(16u32.wrapping_mul(v346));
												v360 = (((v163.wrapping_add(((v356.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v363 = splat(if ((((v360 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v364 = and_r(v351, v363);
												v365 = any(&v364);
												if v365 {
													(((v163.wrapping_add(((v356.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v374 = bic_r(v351, v150);
											v375 = any(&v374);
											if v375 {
												v377 = v346.wrapping_add(1u32);
												(v345, v346) = (v374, v377);
												continue 'l39;
											} else {
												(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v387 = any(&v380);
										if v387 {
											v396 = splat(if ((v381 < v164)) { u32::MAX } else { 0 });
											v397 = and_r(v380, v396);
											v398 = any(&v397);
											if v398 {
												'b76: {
													v402 = 2784u32.wrapping_add(16u32.wrapping_mul(v381));
													v405 = (((v163.wrapping_add(((v402 as u64))) as u64)) as *const u32).read_unaligned();
													v409 = (((v163.wrapping_add(((v402.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v413 = (((v163.wrapping_add(((v402.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v415 = splat(if ((v413 != 0u32)) { u32::MAX } else { 0 });
													v416 = and_r(v397, v415);
													v417 = bic_r(v397, v416);
													v418 = bic_r(v417, v150);
													v419 = any(&v418);
													if v419 {
														v422 = i2515cbbca9e2199f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v418, v163, v164, v166, v381);
														(v433, v434, v435, v436, v437, v438, v439) = (v418, 0u32, v382, v383, v384, v385, v386);
														'l75: loop {
															v440 = any(&v433);
															if v440 {
																v443 = splat(if ((v434 < v409)) { u32::MAX } else { 0 });
																v444 = and_r(v433, v443);
																v445 = any(&v444);
																if v445 {
																	'b101: {
																		'b97: {
																			v453 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v405.wrapping_add(v434))) as u64))) as u64)) as *const u32).read_unaligned();
																			v457 = (((v163.wrapping_add(((v453.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v459 = splat(if ((v457 == 0u32)) { u32::MAX } else { 0 });
																			v460 = and_r(v444, v459);
																			v461 = bic_r(v444, v460);
																			v463 = splat(if ((v457 == 2u32)) { u32::MAX } else { 0 });
																			v464 = and_r(v461, v463);
																			v465 = bsl_r(v464, splat(3u32 as u32), splat(0u32 as u32));
																			v466 = orr_r(v460, v464);
																			v467 = bic_r(v461, v466);
																			v471 = (((base_on(&v467, (v163.wrapping_add(((v453.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v473 = splat(if ((v471 == 4294967295u32)) { u32::MAX } else { 0 });
																			v474 = bic_r(v467, v473);
																			v477 = (words2(bsl_r(v467, bsl_r(v474, splat(2u32 as u32), splat(1u32 as u32)), v465))[first(&v444) & 7] as u32);
																			if v422 {
																				if ((v477 == 3u32)) {
																					(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v445 {
																			'b115: {
																				if ((v477 == 0u32)) {
																					v498 = bsl_r(v444, add_r(v435, splat(1u32 as u32)), v435);
																					(v502, v503, v504, v505) = (v498, v436, v437, v438);
																					break 'b115;
																				} else {
																					if ((v477 == 1u32)) {
																						v509 = bsl_r(v444, add_r(v436, splat(1u32 as u32)), v436);
																						(v502, v503, v504, v505) = (v435, v509, v437, v438);
																						break 'b115;
																					} else {
																						if ((v477 == 2u32)) {
																							v514 = bsl_r(v444, add_r(v437, splat(1u32 as u32)), v437);
																							(v502, v503, v504, v505) = (v435, v436, v514, v438);
																							break 'b115;
																						} else {
																							v517 = bsl_r(v444, add_r(v438, splat(1u32 as u32)), v438);
																							(v502, v503, v504, v505) = (v435, v436, v437, v517);
																							break 'b115;
																						}
																					}
																				}
																			}
																			'b130: {
																				v506 = (v477 == 2u32);
																				if v506 {
																					'b133: {
																						v523 = (((v163.wrapping_add(((v453.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v527 = (((v163.wrapping_add(((v453.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v528 = (v523 == v527);
																						v529 = splat(if v528 { u32::MAX } else { 0 });
																						v530 = bic_r(v444, v529);
																						v531 = any(&v530);
																						if v531 {
																							v540 = i7f8808af1332058f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v530, v163, v164, v166, v523, v527);
																							v541 = bsl_r(v530, splat(if v540 { u32::MAX } else { 0 }), splat(if v528 { u32::MAX } else { 0 }));
																							v544 = v541;
																							break 'b133;
																						} else {
																							v544 = splat(if v528 { u32::MAX } else { 0 });
																							break 'b133;
																						}
																					}
																					v545 = bsl_r(v444, v544, splat(if v506 { u32::MAX } else { 0 }));
																					v534 = v545;
																					break 'b130;
																				} else {
																					v534 = splat(if v506 { u32::MAX } else { 0 });
																					break 'b130;
																				}
																			}
																			v535 = v534;
																			v536 = and_r(v444, v535);
																			v538 = bsl_r(v536, add_r(v439, splat(1u32 as u32)), v439);
																			(v486, v487, v488, v489, v490) = (v502, v503, v504, v505, v538);
																			break 'b101;
																		} else {
																			(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																			break 'b101;
																		}
																	}
																	v491 = bic_r(v444, v150);
																	v492 = any(&v491);
																	if v492 {
																		v547 = v434.wrapping_add(1u32);
																		(v433, v434, v435, v436, v437, v438, v439) = (v491, v547, v486, v487, v488, v489, v490);
																		continue 'l75;
																	} else {
																		(v425, v426, v427, v428, v429) = (v486, v487, v488, v489, v490);
																		break 'b76;
																	}
																} else {
																	(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																	break 'b76;
																}
															} else {
																(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																break 'b76;
															}
														}
													} else {
														(v425, v426, v427, v428, v429) = (v382, v383, v384, v385, v386);
														break 'b76;
													}
												}
												v430 = bic_r(v397, v150);
												v431 = any(&v430);
												if v431 {
													v550 = v381.wrapping_add(1u32);
													(v380, v381, v382, v383, v384, v385, v386) = (v430, v550, v425, v426, v427, v428, v429);
													continue 'l53;
												} else {
													(v389, v390, v391, v392, v393) = (v425, v426, v427, v429, v428);
													break 'b66;
												}
											} else {
												(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
												break 'b66;
											}
										} else {
											(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
											break 'b66;
										}
									}
									if v152 {
										v554 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v389));
										v556 = add_r(v554, mul_r(splat(4u32 as u32), v390));
										v558 = add_r(v556, mul_r(splat(4u32 as u32), v391));
										(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v392, splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v575 = any(&v561);
												if v575 {
													v586 = splat(if ((v562 < v164)) { u32::MAX } else { 0 });
													v587 = and_r(v561, v586);
													v588 = any(&v587);
													if v588 {
														'b98: {
															v592 = 2784u32.wrapping_add(16u32.wrapping_mul(v562));
															v595 = (((v163.wrapping_add(((v592 as u64))) as u64)) as *const u32).read_unaligned();
															v599 = (((v163.wrapping_add(((v592.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v603 = (((v163.wrapping_add(((v592.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v605 = splat(if ((v603 != 0u32)) { u32::MAX } else { 0 });
															v606 = and_r(v587, v605);
															v607 = any(&v606);
															if v607 {
																v611 = bsl_r(v606, add_r(v563, splat(1u32 as u32)), v563);
																v612 = idf929132b5cfe741(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v606, v88, v160, v562, 0u32);
																v613 = (v612 as i32);
																v614 = idf929132b5cfe741(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v606, v88, v160, v562, 1u32);
																v615 = (v614 as u32);
																v616 = ceq_r(v564, splat(0u32 as u32));
																v618 = orr_r(v616, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v613 as u32).0[r]), vreinterpretq_s32_u32(v565.0[r])))));
																v619 = ceq_r(splat(v613 as u32), v565);
																v623 = orr_r(v618, and_r(v619, clt_r(splat(v615 as u32), v566)));
																v624 = and_r(v606, v623);
																v625 = bsl_r(v624, splat(v613 as u32), v565);
																v626 = bsl_r(v624, splat(v615 as u32), v566);
																v627 = bsl_r(v624, splat(v603 as u32), v564);
																(v630, v631, v632, v633, v634) = (v606, v611, v627, v625, v626);
																break 'b98;
															} else {
																(v630, v631, v632, v633, v634) = (v58, v563, v564, v565, v566);
																break 'b98;
															}
														}
														'b112: {
															v635 = bic_r(v587, v630);
															v636 = bic_r(v635, v150);
															v637 = any(&v636);
															if v637 {
																v639 = i2515cbbca9e2199f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v636, v163, v164, v166, v562);
																(v653, v654, v655, v656, v657, v658, v659, v660, v661, v662) = (v636, 0u32, v567, v568, v569, v570, v571, v572, v573, v574);
																'l111: loop {
																	v663 = any(&v653);
																	if v663 {
																		v666 = splat(if ((v654 < v599)) { u32::MAX } else { 0 });
																		v667 = and_r(v653, v666);
																		v668 = any(&v667);
																		if v668 {
																			'b137: {
																				'b136: {
																					v671 = v595.wrapping_add(v654);
																					v676 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v671)) as u64))) as u64)) as *const u32).read_unaligned();
																					v680 = (((v163.wrapping_add(((v676.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v681 = v676.wrapping_add(48u32);
																					v685 = (((v163.wrapping_add(((v676.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v687 = splat(if ((v685 == 0u32)) { u32::MAX } else { 0 });
																					v688 = and_r(v667, v687);
																					v689 = bic_r(v667, v688);
																					v691 = splat(if ((v685 == 2u32)) { u32::MAX } else { 0 });
																					v692 = and_r(v689, v691);
																					v693 = bsl_r(v692, splat(3u32 as u32), splat(0u32 as u32));
																					v694 = orr_r(v688, v692);
																					v695 = bic_r(v689, v694);
																					v699 = (((base_on(&v695, (v163.wrapping_add(((v676.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v701 = splat(if ((v699 == 4294967295u32)) { u32::MAX } else { 0 });
																					v702 = bic_r(v695, v701);
																					v705 = (words2(bsl_r(v695, bsl_r(v702, splat(2u32 as u32), splat(1u32 as u32)), v693))[first(&v667) & 7] as u32);
																					if v639 {
																						if ((v705 == 3u32)) {
																							(v714, v715, v716, v717, v718, v719, v720, v721) = (v655, v656, v657, v658, v659, v660, v661, v662);
																							break 'b137;
																						} else {
																							break 'b136;
																						}
																					} else {
																						break 'b136;
																					}
																				}
																				if v668 {
																					v727 = v163.wrapping_add(((v676.wrapping_add(8u32) as u64)));
																					v728 = (((v727 as u64)) as *const u32).read_unaligned();
																					(v731, v732, v733) = (v667, 0u32, splat(4294967295u32 as u32));
																					'l142: loop {
																						'b147: {
																							v734 = any(&v731);
																							if v734 {
																								'b148: {
																									v762 = (v732 < 8u32);
																									if v762 {
																										v766 = bsl_r(v731, ceq_r(v733, splat(4294967295u32 as u32)), splat(if v762 { u32::MAX } else { 0 }));
																										v769 = v766;
																										break 'b148;
																									} else {
																										v769 = splat(if v762 { u32::MAX } else { 0 });
																										break 'b148;
																									}
																								}
																								v770 = v769;
																								v771 = and_r(v731, v770);
																								v772 = any(&v771);
																								if v772 {
																									'b161: {
																										v774 = (v728 != 0u32);
																										if v774 {
																											v782 = (((v163.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v732))) as u64))) as u64)) as *const u32).read_unaligned();
																											v784 = bsl_r(v771, splat(if ((v782 == v728)) { u32::MAX } else { 0 }), splat(if v774 { u32::MAX } else { 0 }));
																											v787 = v784;
																											break 'b161;
																										} else {
																											v787 = splat(if v774 { u32::MAX } else { 0 });
																											break 'b161;
																										}
																									}
																									v788 = v787;
																									v789 = and_r(v771, v788);
																									v790 = bsl_r(v789, splat(v732 as u32), v733);
																									v791 = bic_r(v771, v150);
																									v792 = any(&v791);
																									if v792 {
																										v794 = v732.wrapping_add(1u32);
																										(v731, v732, v733) = (v791, v794, v790);
																										continue 'l142;
																									} else {
																										v736 = v790;
																										break 'b147;
																									}
																								} else {
																									v736 = v733;
																									break 'b147;
																								}
																							} else {
																								v736 = v733;
																								break 'b147;
																							}
																						}
																						'b153: {
																							v737 = bic_r(v667, v150);
																							if any(&v737) { (((v163.wrapping_add(((v676.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v736)[last(&v737)] as u32)); }
																							v742 = ceq_r(v736, splat(4294967295u32 as u32));
																							v743 = (v705 == 0u32);
																							v745 = and_r(v742, splat(if v743 { u32::MAX } else { 0 }));
																							v746 = and_r(v737, v745);
																							v748 = bsl_r(v746, add_r(v655, splat(1u32 as u32)), v655);
																							v751 = v163.wrapping_add(((v676.wrapping_add(28u32) as u64)));
																							v752 = (((base_on(&v737, (v751 as u64)) as u64)) as *const u32).read_unaligned();
																							v754 = cgt_r(splat(v752 as u32), v656);
																							v755 = and_r(v737, v754);
																							v756 = (((base_on(&v755, (v751 as u64)) as u64)) as *const u32).read_unaligned();
																							v757 = bsl_r(v755, splat(v756 as u32), v656);
																							v758 = if081202b281e0fbc(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v737, v163, v676);
																							v760 = bsl_r(v737, add_r(v657, splat(v758 as u32)), v657);
																							if v743 {
																								v798 = bsl_r(v737, add_r(v658, splat(1u32 as u32)), v658);
																								v800 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v658));
																								{ let i = words2(v800); stj_u32(v737, splat(v671 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v807, v808, v809, v810, v811) = (v798, v659, v660, v661, v662);
																								break 'b153;
																							} else {
																								if ((v705 == 1u32)) {
																									v814 = bsl_r(v737, add_r(v659, splat(1u32 as u32)), v659);
																									v816 = add_r(v554, mul_r(splat(4u32 as u32), v659));
																									{ let i = words2(v816); stj_u32(v737, splat(v671 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v807, v808, v809, v810, v811) = (v658, v814, v660, v661, v662);
																									break 'b153;
																								} else {
																									'b166: {
																										v821 = (v705 == 2u32);
																										if v821 {
																											'b172: {
																												v826 = (((base_on(&v737, (v163.wrapping_add(((v681.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v827 = (((base_on(&v737, (v727 as u64)) as u64)) as *const u32).read_unaligned();
																												v828 = (v826 == v827);
																												v829 = splat(if v828 { u32::MAX } else { 0 });
																												v830 = bic_r(v737, v829);
																												v831 = any(&v830);
																												if v831 {
																													v840 = i7f8808af1332058f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v830, v163, v164, v166, v826, v827);
																													v841 = bsl_r(v830, splat(if v840 { u32::MAX } else { 0 }), splat(if v828 { u32::MAX } else { 0 }));
																													v844 = v841;
																													break 'b172;
																												} else {
																													v844 = splat(if v828 { u32::MAX } else { 0 });
																													break 'b172;
																												}
																											}
																											v845 = bsl_r(v737, v844, splat(if v821 { u32::MAX } else { 0 }));
																											v834 = v845;
																											break 'b166;
																										} else {
																											v834 = splat(if v821 { u32::MAX } else { 0 });
																											break 'b166;
																										}
																									}
																									'b179: {
																										v835 = v834;
																										v836 = and_r(v737, v835);
																										v837 = bic_r(v737, v835);
																										v838 = any(&v836);
																										if v838 {
																											v848 = bsl_r(v836, add_r(v660, splat(1u32 as u32)), v660);
																											v850 = add_r(v556, mul_r(splat(4u32 as u32), v660));
																											{ let i = words2(v850); stj_u32(v836, splat(v671 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v856 = v848;
																											break 'b179;
																										} else {
																											v856 = v660;
																											break 'b179;
																										}
																									}
																									v857 = any(&v837);
																									if v857 {
																										if v821 {
																											v862 = bsl_r(v837, add_r(v661, splat(1u32 as u32)), v661);
																											v864 = add_r(v556, mul_r(splat(4u32 as u32), v661));
																											{ let i = words2(v864); stj_u32(v837, splat(v671 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v807, v808, v809, v810, v811) = (v658, v659, v856, v862, v662);
																											break 'b153;
																										} else {
																											v870 = bsl_r(v837, add_r(v662, splat(1u32 as u32)), v662);
																											v872 = add_r(v558, mul_r(splat(4u32 as u32), v662));
																											{ let i = words2(v872); stj_u32(v837, splat(v671 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v807, v808, v809, v810, v811) = (v658, v659, v856, v661, v870);
																											break 'b153;
																										}
																									} else {
																										(v807, v808, v809, v810, v811) = (v658, v659, v856, v661, v662);
																										break 'b153;
																									}
																								}
																							}
																						}
																						(v877, v878, v879) = (v737, 0u32, splat(v681 as u32));
																						'l158: loop {
																							'b171: {
																								v880 = any(&v877);
																								if v880 {
																									v885 = splat(if ((v878 < v680)) { u32::MAX } else { 0 });
																									v886 = and_r(v877, v885);
																									v887 = any(&v886);
																									if v887 {
																										v890 = add_r(v879, splat(8u32 as u32));
																										v893 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v886, v890), 1);
																										v898 = bsl_r(v886, add_r(v879, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v893)))), v879);
																										v899 = bic_r(v886, v150);
																										v900 = any(&v899);
																										if v900 {
																											v903 = v878.wrapping_add(1u32);
																											(v877, v878, v879) = (v899, v903, v898);
																											continue 'l158;
																										} else {
																											v882 = v898;
																											break 'b171;
																										}
																									} else {
																										v882 = v879;
																										break 'b171;
																									}
																								} else {
																									v882 = v879;
																									break 'b171;
																								}
																							}
																							if v639 {
																								v906 = add_r(v882, splat(12u32 as u32));
																								v908 = add64(splat64(v163 as u64), cat_w(v906, R([vdupq_n_u32(0); 2])));
																								v909 = ld_u32(base_on(&v737, 0u64.wrapping_add((v163 as u64))), ix_on(v737, v906), 1);
																								{ let i = words2(v906); stj_u32(v737, orr_r(v909, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v714, v715, v716, v717, v718, v719, v720, v721) = (v748, v757, v760, v807, v808, v809, v810, v811);
																								break 'b137;
																							} else {
																								(v714, v715, v716, v717, v718, v719, v720, v721) = (v748, v757, v760, v807, v808, v809, v810, v811);
																								break 'b137;
																							}
																						}
																					}
																				} else {
																					(v714, v715, v716, v717, v718, v719, v720, v721) = (v655, v656, v657, v658, v659, v660, v661, v662);
																					break 'b137;
																				}
																			}
																			v722 = bic_r(v667, v150);
																			v723 = any(&v722);
																			if v723 {
																				v914 = v654.wrapping_add(1u32);
																				(v653, v654, v655, v656, v657, v658, v659, v660, v661, v662) = (v722, v914, v714, v715, v716, v717, v718, v719, v720, v721);
																				continue 'l111;
																			} else {
																				(v642, v643, v644, v645, v646, v647, v648, v649) = (v714, v715, v716, v717, v718, v719, v720, v721);
																				break 'b112;
																			}
																		} else {
																			(v642, v643, v644, v645, v646, v647, v648, v649) = (v655, v656, v657, v658, v659, v660, v661, v662);
																			break 'b112;
																		}
																	} else {
																		(v642, v643, v644, v645, v646, v647, v648, v649) = (v655, v656, v657, v658, v659, v660, v661, v662);
																		break 'b112;
																	}
																}
															} else {
																(v642, v643, v644, v645, v646, v647, v648, v649) = (v567, v568, v569, v570, v571, v572, v573, v574);
																break 'b112;
															}
														}
														v650 = bic_r(v587, v150);
														v651 = any(&v650);
														if v651 {
															v917 = v562.wrapping_add(1u32);
															(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v650, v917, v631, v632, v633, v634, v642, v643, v644, v645, v646, v647, v648, v649);
															continue 'l77;
														} else {
															(v577, v578, v579, v580, v581, v582, v583) = (v631, v643, v642, v644, v632, v633, v634);
															break 'b88;
														}
													} else {
														(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
														break 'b88;
													}
												} else {
													(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
													break 'b88;
												}
											}
											if v152 {
												'b106: {
													v920 = v163.wrapping_add(476u64);
													v921 = id55172bcdb7215b7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v163, v164);
													(((v920 as u64)) as *mut u32).write_unaligned(v921);
													(((v163.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v577)[last(&v151)] as u32));
													(((v163.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v578)[last(&v151)] as u32));
													(((v163.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v389)[last(&v151)] as u32));
													(((v167 as u64)) as *mut u32).write_unaligned(v168);
													(((v163.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v390)[last(&v151)] as u32));
													(((v163.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v554)[last(&v151)] as u32));
													(((v163.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v391)[last(&v151)] as u32));
													(((v163.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v556)[last(&v151)] as u32));
													(((v163.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v393)[last(&v151)] as u32));
													(((v163.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v558)[last(&v151)] as u32));
													(((v163.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v579)[last(&v151)] as u32));
													(((v163.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v392)[last(&v151)] as u32));
													(((v163.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v580)[last(&v151)] as u32));
													v949 = cne_r(v581, splat(0u32 as u32));
													v950 = and_r(v151, v949);
													v951 = any(&v950);
													if v951 {
														(((v163.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v581)[last(&v950)] as u32));
														(((v163.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v582)[last(&v950)] as i32));
														(((v163.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v583)[last(&v950)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v962 = v113.wrapping_add(412u64);
												v964 = (((v163.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v962 as u64)) as *mut u32).write_unaligned(v964.wrapping_sub(320u32));
												v968 = cne_r(v577, splat(0u32 as u32));
												v969 = and_r(v151, v968);
												v970 = any(&v969);
												if v970 {
													v972 = v113.wrapping_add(360u64);
													(((v972 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v581))[last(&v969)] as u32));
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
								}
							}
						}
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

