//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_semi_scan_items`'s chunk of every lane.
pub(super) unsafe fn icd44602346eeb669(cx: Cx) {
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
	i73f26f3dda3876e5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_header_items_inner`, called.
pub(super) unsafe fn icd6337361402ac55(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_join_write_items`'s chunk of every lane.
pub(super) unsafe fn icddaa056eb7a0ded(cx: Cx) {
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
	i0f07e027f28b3b1e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe fn icdee3a18d9d7fb09(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = ieda640e9c86ea1a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i90e7d84e5feaf9aa(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i48c0afecfec187ea(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = ia71d1fc95383b66e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `wv_put`, called.
pub(super) unsafe fn ice1c1b2e54a1ef2a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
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

/// `k0_pass_docs`'s chunk of every lane.
pub(super) unsafe fn ice7a7766d9ab37af(cx: Cx) {
	let mut v10: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: u64;
	let mut v130: u32;
	let mut v131: bool;
	let mut v145: R<2>;
	let mut v142: u32;
	let mut v143: bool;
	let mut v136: u32;
	let mut v137: bool;
	let mut v146: bool;
	let mut v154: R<2>;
	let mut v150: u32;
	let mut v152: R<2>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v184: bool;
	let mut v162: u32;
	let mut v156: i32;
	let mut v158: R<2>;
	let mut v188: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v196: R<4>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<4>;
	let mut v203: R<4>;
	let mut v205: u32;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v222: u32;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v217: R<4>;
	let mut v220: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v223: R<4>;
	let mut v225: u32;
	let mut v227: u32;
	let mut v228: R<4>;
	let mut v230: u64;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v240: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v260: bool;
	let mut v249: u32;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v262: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: u64;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: u64;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v311: u32;
	let mut v318: u32;
	let mut v313: u32;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v331: bool;
	let mut v308: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v333: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v334: u32;
	let mut v352: R<2>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v57 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v81 >= v86)) {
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
	v91 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v92 = iota(cx.lid0);
	v93 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v94 = (cx.fp as u64 + 16896);
	v95 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v97 = (cx.fp as u64 + 59392);
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v16, v14, v91);
	if ((v100 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v104 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v16, v14, v100);
			v108 = v12.wrapping_add((((v100.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v111 = v13.wrapping_add(((v100.wrapping_mul(v59) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = v15.wrapping_add(v117);
			v119 = v16.wrapping_add(v117);
			v120 = v91.wrapping_sub(v104);
			v121 = ceq_r(v92, splat(0u32 as u32));
			v122 = v121;
			v123 = any(&v122);
			if v123 {
				'b17: {
					v125 = v43.wrapping_add(0u64);
					v130 = (((v118.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = (v120 >= v130);
					if v131 {
						v145 = splat(if v131 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v142 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v143 = (v142 != 0u32);
							if v143 {
								v154 = splat(if v143 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v150 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v152 = bsl_r(v122, splat(if ((v150 != 0u32)) { u32::MAX } else { 0 }), splat(if v143 { u32::MAX } else { 0 }));
								v154 = v152;
								break 'b24;
							}
						}
						v156 = (words2(and_r(v154, splat(1)))[first(&v122)] as i32);
						v158 = bsl_r(v122, splat(if ((v156 != 0)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
						v145 = v158;
						break 'b17;
					}
				}
				'b27: {
					v146 = (words2(v145)[first(&v122)] != 0);
					if v146 {
						v162 = 1u32;
						break 'b27;
					} else {
						v162 = 0u32;
						break 'b27;
					}
				}
				(((v125 as u64)) as *mut u32).write_unaligned(v162);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v136 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v137 = (v136 != 0u32);
		if v137 {
			return;
		} else {
			v167 = (((v108.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v167);
			v169 = (cx.fp as u64 + 42496);
			{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v169 as u64) as *mut u8, 176); }
			v171 = (((v111 as u64)) as *const u64).read_unaligned();
			v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v10, v169, ((v171 as u32)));
			v175 = (((v108.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v175);
			v178 = (((v173.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v184 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v119, 2u32, ((420u32.wrapping_add(4u32.wrapping_mul((((v178 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v184)) {
				return;
			} else {
				'b30: {
					v188 = (v120 == 0u32);
					if v188 {
						v192 = v121;
						break 'b30;
					} else {
						v192 = splat(if v188 { u32::MAX } else { 0 });
						break 'b30;
					}
				}
				'b35: {
					v193 = v192;
					v194 = any(&v193);
					if v194 {
						v196 = fla(cx.fp as u64 + 30208, 16);
						v198 = (((v108.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v94, v198);
						v200 = fla(cx.fp as u64 + 42752, 16);
						zro(at((cx.fp as u64 + 42752), iota(0), 16), &v193, 16);
						{ let i = words2(iota(0)); stj_u64(v193, splat64(v199 as u64), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v203 = fla(cx.fp as u64 + 42760, 16);
						v205 = (((v199.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words2(iota(0)); stj_u32(v193, splat(v205 as u32), |j| (((cx.fp as u64 + 42760)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v207 = fla(cx.fp as u64 + 43520, 16);
						cpy(at((cx.fp as u64 + 43520), iota(0), 16), at((cx.fp as u64 + 42752), iota(0), 16), &v193, 16);
						v209 = fla(cx.fp as u64 + 30720, 16);
						cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 43520), iota(0), 16), &v193, 16);
						cpy(at((cx.fp as u64 + 30208), iota(0), 16), at((cx.fp as u64 + 30720), iota(0), 16), &v193, 16);
						if v194 {
							v222 = 0u32;
							'l36: loop {
								v223 = fla(cx.fp as u64 + 31488, 24);
								v225 = (((v176.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v227 = v225.wrapping_sub(6u32).wrapping_add(v222);
								v228 = fla(cx.fp as u64 + 32256, 24);
								ic55b694ab6f8e8f0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v176, v227);
								v230 = (cx.fp as u64 + 45056);
								cpy(at((cx.fp as u64 + 32256), iota(0), 24), [(v230 as u64); 8], &v193, 24);
								cpy(at((cx.fp as u64 + 31488), iota(0), 24), at((cx.fp as u64 + 32256), iota(0), 24), &v193, 24);
								v233 = ia5e6c8ef1a9c7c19(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v223);
								v234 = i6f05525d0fe411d6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v196, v223, v233);
								v240 = v168.wrapping_add(((388u32.wrapping_add(4u32.wrapping_mul(v222.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0))) as u64)));
								v242 = ceq_r(v234, splat(4294967295u32 as u32));
								v243 = bic_r(v193, v242);
								(((v240 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v243, v234, splat(0u32 as u32)))[last(&v193)] as u32));
								if v194 {
									v249 = v222.wrapping_add(1u32);
									if v194 {
										if ((v249 < 6u32)) {
											v222 = v249;
											continue 'l36;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				v214 = fla(cx.fp as u64 + 30208, 168);
				v215 = fla(cx.fp as u64 + 35584, 168);
				i860be3477c541cf9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v173, v176, v120);
				v217 = fla(cx.fp as u64 + 54272, 168);
				cpy(at((cx.fp as u64 + 35584), iota(0), 168), at((cx.fp as u64 + 54272), iota(0), 168), &v10, 168);
				cpy(at((cx.fp as u64 + 30208), iota(0), 168), at((cx.fp as u64 + 35584), iota(0), 168), &v10, 168);
				v220 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v173, v120);
				(v257, v258, v259) = (v10, v92, splat(0u32 as u32));
				'l37: loop {
					'b46: {
						v260 = any(&v257);
						if v260 {
							v269 = clt_r(v258, splat(v220 as u32));
							v270 = and_r(v257, v269);
							v271 = any(&v270);
							if v271 {
								'b53: {
									v274 = cne_r(v258, splat(0u32 as u32));
									v275 = v274;
									v276 = and_r(v270, v275);
									v277 = any(&v276);
									if v277 {
										v280 = add64(v214, splat64(8u64 as u64));
										v281 = ld_u64(((cx.fp as u64 + 30208).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v282 = (((cx.fp as u64 + 30208).wrapping_add(8u64).wrapping_add(first(&v276) as u64 * 168)) as *const u64).read_unaligned();
										v283 = add64(v214, splat64(32u64 as u64));
										v284 = ld_u64(((cx.fp as u64 + 30208).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v285 = (((cx.fp as u64 + 30208).wrapping_add(8u64).wrapping_add(first(&v276) as u64 * 168)) as *const u64).read_unaligned();
										v286 = i9f4af8ec21d9c9d5(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v276, splat64(v282 as u64), v283, splat64(v285 as u64), v258);
										v288 = bsl_r(v276, ceq_r(v286, splat(0u32 as u32)), v274);
										v291 = v288;
										break 'b53;
									} else {
										v291 = v274;
										break 'b53;
									}
								}
								'b62: {
									v292 = v291;
									v293 = and_r(v270, v292);
									v294 = any(&v293);
									if v294 {
										v296 = i9b0116bb0d215c2e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v293, v214, v258);
										v297 = bsl_r(v293, v296, v291);
										v300 = v297;
										break 'b62;
									} else {
										v300 = v291;
										break 'b62;
									}
								}
								v301 = v300;
								v302 = bic_r(v270, v301);
								v305 = bsl_r(v270, add_r(v259, bsl_r(v302, splat(0u32 as u32), splat(1u32 as u32))), v259);
								if v271 {
									v308 = bsl_r(v270, add_r(v258, splat(v93 as u32)), v258);
									(v257, v258, v259) = (v270, v308, v305);
									continue 'l37;
								} else {
									v262 = v305;
									break 'b46;
								}
							} else {
								v262 = v259;
								break 'b46;
							}
						} else {
							v262 = v259;
							break 'b46;
						}
					}
					'b54: {
						v263 = and_r(v92, splat(7));
						v264 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-3))));
						v265 = v93.checked_div(8u32).unwrap_or(0);
						if ((v265 <= 1u32)) {
							v311 = { let v = words2(v262); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v318 = v311;
							break 'b54;
						} else {
							'b61: {
								v313 = { let v = words2(v262); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v315 = ceq_r(v263, splat(0u32 as u32));
								v316 = any(&v315);
								if v316 {
									{ let i = words2(v264); stj_u32(v315, splat(v313 as u32), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b61;
								} else {
									break 'b61;
								}
							}
							(v328, v329, v330) = (v10, v263, splat(0u32 as u32));
							'l63: loop {
								'b70: {
									v331 = any(&v328);
									if v331 {
										v338 = clt_r(v329, splat(v265 as u32));
										v339 = and_r(v328, v338);
										v340 = any(&v339);
										if v340 {
											v346 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v339, v329), 4);
											v348 = bsl_r(v339, add_r(v330, v346), v330);
											if v340 {
												v352 = bsl_r(v339, add_r(v329, splat(8u32 as u32)), v329);
												(v328, v329, v330) = (v339, v352, v348);
												continue 'l63;
											} else {
												v333 = v348;
												break 'b70;
											}
										} else {
											v333 = v330;
											break 'b70;
										}
									} else {
										v333 = v330;
										break 'b70;
									}
								}
								v334 = { let v = words2(v333); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v318 = v334;
								break 'b54;
							}
						}
					}
					if v123 {
						(((v168.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v120)) as u64))) as u64)) as *mut u32).write_unaligned(v318);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `consolidate_pscan_items_inner`, called.
pub(super) unsafe fn ice8dab42b8d68daa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v145 = ie2e9196f711790c1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_header_items_inner`, called.
pub(super) unsafe fn ice90e7edf674f305(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ic_runs`, called.
pub(super) unsafe fn ice94b55fcad2b447(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `merge_encsum`'s chunk of every lane.
pub(super) unsafe fn icebd13cead154ac9(cx: Cx) {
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
	i48f0d6a18b068a8d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_segments_items_inner`, called.
pub(super) unsafe fn icef248b379c7ef9f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v163: R<4>;
	let mut v167: R<4>;
	let mut v159: u32;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v197: u32;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v193: u32;
	let mut v194: R<4>;
	let mut v195: R<2>;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
									v148 = fla(cx.fp as u64 + 27904, 216);
									v149 = fla(cx.fp as u64 + 34816, 216);
									v150 = (l64(v146)[first(&v115)] as u64);
									v152 = eq64(v146, splat64(v150 as u64));
									v153 = bic_r(v115, v152);
									v154 = any(&v153);
									if v154 {
										i80d631c273def7ab(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, false);
										v163 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									} else {
										i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v150, v142, v145, false);
										v167 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									}
								}
								'b35: {
									cpy(at((cx.fp as u64 + 27904), iota(0), 216), at((cx.fp as u64 + 34816), iota(0), 216), &v115, 216);
									v171 = fla(cx.fp as u64 + 41728, 64);
									v172 = v142.wrapping_add(4u64);
									v173 = (((v172 as u64)) as *const u32).read_unaligned();
									v174 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v173 as u32));
									v175 = fla(cx.fp as u64 + 28116, 216);
									v176 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
									v177 = fla(cx.fp as u64 + 43776, 64);
									v178 = (l64(v174)[first(&v115)] as u64);
									v180 = eq64(v174, splat64(v178 as u64));
									v181 = bic_r(v115, v180);
									v182 = any(&v181);
									if v182 {
										ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v174, v176);
										v185 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									} else {
										i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v178, v176);
										v189 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									}
								}
								cpy(at((cx.fp as u64 + 41728), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v115, 64);
								v193 = (((v172 as u64)) as *const u32).read_unaligned();
								v194 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v193 as u32));
								v195 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
								v157 = v195;
								break 'b27;
							} else {
								v157 = splat(v44 as u32);
								break 'b27;
							}
						}
						v159 = (words2(bsl_r(v137, splat(0u32 as u32), v157))[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v159);
						if v62 {
							v197 = v85.wrapping_add(1u32);
							if v62 {
								if ((v197 < v47)) {
									v85 = v197;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_run_start`, called.
pub(super) unsafe fn icf1382c90065ed77(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: bool;
	let mut v92: R<2>;
	let mut v121: R<2>;
	v1 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v15 = 0u32;
	v16 = 0i64;
	v18 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v22 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v27 = v20.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
	(v29, v30, v31) = (v1, splat(v27 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v54 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v55 = and_r(v29, v54);
				v56 = any(&v55);
				if v56 {
					v60 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v63 = add_r(add_r(splat(v22 as u32), mul_r(v60, splat(v24 as u32))), splat(60u32 as u32));
					v66 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v55, v63), 1);
					v68 = cle_r(v66, a2);
					v69 = and_r(v55, v68);
					v70 = bic_r(v55, v68);
					v71 = bsl_r(v69, v60, v31);
					v72 = bsl_r(v70, v60, v30);
					(v29, v30, v31) = (v55, v72, v71);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = mul_r(v31, splat(128u32 as u32));
			v35 = add_r(v34, splat(128u32 as u32));
			v37 = clt_r(splat(v20 as u32), v35);
			v38 = bic_r(v1, v37);
			v39 = bsl_r(v38, v35, splat(v20 as u32));
			v42 = add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v24 as u32))), splat(60u32 as u32));
			v45 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v1, v42), 1);
			v47 = cgt_r(v34, splat(0u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v47);
			v50 = any(&v48);
			if v50 {
				v76 = i74972958469558eb(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v48, a0, a1, sub_r(v34, splat(1u32 as u32)));
				v79 = v76;
				break 'b9;
			} else {
				v79 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v80 = bsl_w(v49, splat64((0i64 as i64) as u64), v79);
		(v82, v83, v84, v85, v86, v87) = (v1, v34, v80, v45, splat(v15 as u32), v10);
		'l10: loop {
			'b15: {
				v88 = any(&v82);
				if v88 {
					v96 = clt_r(v83, v39);
					v97 = and_r(v82, v96);
					v98 = any(&v97);
					if v98 {
						v101 = i74972958469558eb(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v97, a0, a1, v83);
						v102 = ceq_r(v83, splat(0u32 as u32));
						v105 = orr_r(v102, ne64(v101, v84));
						v106 = and_r(v97, v105);
						v108 = ceq_r(v85, a2);
						v109 = and_r(v106, v108);
						v110 = bsl_r(v109, v83, v86);
						v111 = orr_r(v87, v109);
						v112 = bic_r(v106, v111);
						v114 = bsl_r(v112, add_r(v85, splat(1u32 as u32)), v85);
						v115 = bic_r(v97, v111);
						v116 = bsl_w(v115, v101, v84);
						v117 = any(&v115);
						if v117 {
							v121 = bsl_r(v115, add_r(v83, splat(1u32 as u32)), v83);
							(v82, v83, v84, v85, v86, v87) = (v115, v121, v116, v114, v110, v111);
							continue 'l10;
						} else {
							(v90, v91) = (v111, v110);
							break 'b15;
						}
					} else {
						(v90, v91) = (v87, v86);
						break 'b15;
					}
				} else {
					(v90, v91) = (v87, v86);
					break 'b15;
				}
			}
			v92 = bic_r(v1, v90);
			return bsl_r(v92, v39, v91);
		}
	}
}

/// `wv_present`, called.
pub(super) unsafe fn icf773872722f1c5e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v165: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v185: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = i110c633054a673a9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, a1, a3, a5, a6, v48);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v72 = bsl_r(v64, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v50 { u32::MAX } else { 0 }));
					v75 = v72;
					break 'b12;
				} else {
					v75 = splat(if v50 { u32::MAX } else { 0 });
					break 'b12;
				}
			}
			v78 = and_r(v75, eq64(v49, splat64(((v33 as i64)) as u64)));
			(v80, v81) = (v64, splat(0u32 as u32));
			'l13: loop {
				'b18: {
					v82 = any(&v80);
					if v82 {
						v95 = clt_r(v81, v48);
						v96 = and_r(v80, v95);
						v97 = any(&v96);
						if v97 {
							v100 = fla(cx.fp as u64 + 9472, 128);
							v103 = add64(v100, mul64(cat_w(v81, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
							v104 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v96, splat64(a0 as u64), splat64(a1 as u64), a3, a5, a6, v81);
							sta_u64(v103, v96, v104);
							v106 = bic_r(v96, v63);
							v107 = any(&v106);
							if v107 {
								v111 = bsl_r(v106, add_r(v81, splat(1u32 as u32)), v81);
								(v80, v81) = (v106, v111);
								continue 'l13;
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v84 = fla(cx.fp as u64 + 9472, 128);
				v85 = i4281fbcffc0ebb7f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v64, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v84, v48);
				v87 = ceq_r(v85, splat(0u32 as u32));
				v88 = and_r(v64, v87);
				v89 = bsl_r(v88, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v90 = orr_r(v63, v88);
				v91 = bic_r(v64, v90);
				v92 = any(&v91);
				if v92 {
					v116 = cne_r(and_r(v85, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v117 = and_r(v91, v116);
					v119 = bsl_r(v117, ceq_r(v78, R([vdupq_n_u32(0); 2])), v89);
					v120 = orr_r(v90, v117);
					v121 = bic_r(v91, v120);
					v122 = any(&v121);
					if v122 {
						'b27: {
							v126 = sub_r(and_r(v85, splat(268435455u32 as u32)), splat(1u32 as u32));
							v127 = a7;
							v128 = and_r(v121, v127);
							v129 = any(&v128);
							if v129 {
								v133 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v136 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v128, v133), 1);
								v138 = bsl_r(v128, cge_r(v126, v136), a7);
								v141 = v138;
								break 'b27;
							} else {
								v141 = a7;
								break 'b27;
							}
						}
						'b30: {
							v142 = v141;
							v143 = and_r(v121, v142);
							v144 = any(&v143);
							if v144 {
								v148 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v151 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v143, v148), 1);
								v153 = bsl_r(v143, clt_r(v126, v151), v141);
								v156 = v153;
								break 'b30;
							} else {
								v156 = v141;
								break 'b30;
							}
						}
						'b35: {
							v157 = v156;
							v158 = and_r(v121, v157);
							v159 = any(&v158);
							if v159 {
								'b36: {
									v161 = (v29 == 2u32);
									if v161 {
										v168 = bsl_r(v158, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v161 { u32::MAX } else { 0 }));
										v171 = v168;
										break 'b36;
									} else {
										v171 = splat(if v161 { u32::MAX } else { 0 });
										break 'b36;
									}
								}
								'b39: {
									v173 = and_r(v171, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v174 = v173;
									v175 = bic_r(v158, v174);
									v176 = any(&v175);
									if v176 {
										v178 = add_r(splat(v40 as u32), a4);
										v182 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v175, v178), 4);
										v183 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v175, a0, v182);
										v185 = lda_u64(add64(v183, splat64(600u64 as u64)), v175);
										v191 = lda_u32(add64(v183, add64(v185, cat_w(mul_r(splat(4u32 as u32), v126), R([vdupq_n_u32(0); 2])))), v175);
										v193 = bsl_r(v175, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v191.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v173);
										v196 = v193;
										break 'b39;
									} else {
										v196 = v173;
										break 'b39;
									}
								}
								v197 = bsl_r(v158, v196, v156);
								v164 = v197;
								break 'b35;
							} else {
								v164 = v156;
								break 'b35;
							}
						}
						v165 = bsl_r(v121, v164, v119);
						v69 = v165;
						break 'b11;
					} else {
						v69 = v119;
						break 'b11;
					}
				} else {
					v69 = v89;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `seq_b`, called.
pub(super) unsafe fn icf9b8f4241e927bd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) {
	let mut v0: R<2>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v33: u32;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	'b3: {
		v0 = k;
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		v28 = fla(cx.fp as u64 + 3840, 32);
		if ((a2 == 0u32)) {
			v33 = 3u32;
			break 'b3;
		} else {
			v33 = 4u32;
			break 'b3;
		}
	}
	{ let i = words2(iota(0)); stj_u32(v0, splat(v33 as u32), |j| (((cx.fp as u64 + 3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 3844, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 3848, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a2 as u32), |j| (((cx.fp as u64 + 3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 3852, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 3856, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64 + 3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 3860, 32);
	v51 = add_r(add_r(splat(v21 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v19 as u32), a1), splat(v23 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v54 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v51), 1);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(v54, splat(a2 as u32)), |j| (((cx.fp as u64 + 3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 3864, 32);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(splat(v25 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), splat(a2 as u32)), splat(v27 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v65 = fla(cx.fp as u64 + 3868, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64 + 3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v67 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 32), &v0, 32);
	return ;
}

/// `state_live`, called.
pub(super) unsafe fn icfeb273f2fca7594(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i9e14621fd5ce3c26(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla(cx.fp as u64 + 6400, 80);
					v22 = (l64(a0)[first(&v14)] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, v11);
						v30 = fla(cx.fp as u64 + 18432, 80);
						cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v14, 80);
						break 'b8;
					} else {
						i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, v22, v11);
						v34 = fla(cx.fp as u64 + 18432, 80);
						cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v14, 80);
						break 'b8;
					}
				}
				v37 = i911f5e14c652a231(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = ic2b5f995cd44d025(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `probe_val`, called.
pub(super) unsafe fn id089bf0b1e29a071(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: i64;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v38: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: u64;
	let mut v76: R<4>;
	let mut v77: R<4>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 2]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v63, v66, v68, and_r((lo::<2, 4>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `fx_wants`, called.
pub(super) unsafe fn id09839cecc425d95(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `item_digest`, called.
pub(super) unsafe fn id0c6772e34449cd0(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v16: u32;
	let mut v22: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v27: u32;
	'b4: {
		v2 = k;
		v10 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v17 = ib8bcc27bbda3ea08(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, a1, v16);
				v19 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v15, v17);
				v20 = any(&v2);
				if v20 {
					v27 = v16.wrapping_add(1u32);
					if v20 {
						if ((v27 < v12)) {
							(v15, v16) = (v19, v27);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v23 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v22, 24301u64);
	return v23;
}

/// `kept_of`, called.
pub(super) unsafe fn id13db677265e037f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: R<2>, a6: u64, a7: R<2>, a8: u64, a9: R<2>, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v69: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v71: u32;
	let mut v76: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v92: u32;
	let mut v112: R<2>;
	let mut v119: R<2>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla(cx.fp as u64 + 8192, 368);
	v25 = fla(cx.fp as u64 + 19968, 368);
	i3e0ceecc0f4efe67(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v27 = fla(cx.fp as u64 + 63488, 368);
	cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v2, 368);
	cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v2, 368);
	v30 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
	(v32, v33, v34) = (v2, v30, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v35 = any(&v32);
			if v35 {
				v40 = cne_r(v33, splat(4294967295u32 as u32));
				v41 = and_r(v32, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v45 = idcc83c02d1cc97d4(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v41, a0, v23, v33);
						v46 = v45;
						v47 = and_r(v41, v46);
						v48 = any(&v47);
						if v48 {
							v51 = idcc83c02d1cc97d4(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, a0, v22, v33);
							v52 = bsl_r(v47, v51, v45);
							v55 = v52;
							break 'b9;
						} else {
							v55 = v45;
							break 'b9;
						}
					}
					'b14: {
						v57 = ceq_r(v55, R([vdupq_n_u32(0); 2]));
						v58 = and_r(v41, v57);
						v59 = bic_r(v41, v58);
						v60 = any(&v59);
						if v60 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v60 {
											if ((0u32 < a3)) {
												v71 = 0u32;
												'l25: loop {
													v72 = add_r(a7, v34);
													v73 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, a0, v22, v33, v71);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, splat64(a6 as u64), v72, splat(v71 as u32), v73);
													if v60 {
														v92 = v71.wrapping_add(1u32);
														if v60 {
															if ((v92 < a3)) {
																v71 = v92;
																continue 'l25;
															} else {
																break 'b22;
															}
														} else {
															break 'b22;
														}
													} else {
														break 'b22;
													}
												}
											} else {
												break 'b22;
											}
										} else {
											break 'b22;
										}
									}
									v76 = add_r(a7, v34);
									v78 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v79 = mul_r(splat(4u32 as u32), v76);
									{ let i = words2(v79); stj_u32(v59, a5, |j| ((0u64.wrapping_add((v78 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i148855b411981120(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v59, splat64(a6 as u64), v76, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b26: {
								v69 = (a8 != 0u64);
								if v69 {
									v102 = bsl_r(v59, ceq_r(a5, splat(a10 as u32)), splat(if v69 { u32::MAX } else { 0 }));
									v105 = v102;
									break 'b26;
								} else {
									v105 = splat(if v69 { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							'b33: {
								v106 = v105;
								v107 = and_r(v59, v106);
								v108 = any(&v107);
								if v108 {
									v112 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v34)));
									{ let i = words2(v112); stj_u64(v107, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v119 = bsl_r(v59, add_r(v34, splat(1u32 as u32)), v34);
							v65 = v119;
							break 'b14;
						} else {
							v65 = v34;
							break 'b14;
						}
					}
					if v42 {
						v121 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v41, v24);
						v122 = bsl_r(v41, v121, v33);
						(v32, v33, v34) = (v41, v122, v65);
						continue 'l1;
					} else {
						v37 = v65;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `sk_register`, called.
pub(super) unsafe fn id14e11fdca2fcf95(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v29: u64;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v20: R<2>;
	let mut v48: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, splat(32u32 as u32), splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = any(&v12);
			if v16 {
				v24 = cgt_r(v13, splat(0u32 as u32));
				v25 = and_r(v12, v24);
				v26 = any(&v25);
				if v26 {
					v29 = a0.wrapping_add(51536u64);
					v32 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), v13), splat(1u32 as u32));
					v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v25, v32), 4);
					v38 = cgt_r(v36, splat(0u32 as u32));
					v39 = and_r(v25, v38);
					v41 = bsl_r(v39, and_r(v13, splat(0xff)), v14);
					v42 = orr_r(v15, v39);
					v43 = bic_r(v25, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, sub_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v18, v19) = (v42, v41);
						break 'b6;
					}
				} else {
					(v18, v19) = (v15, v14);
					break 'b6;
				}
			} else {
				(v18, v19) = (v15, v14);
				break 'b6;
			}
		}
		v20 = bic_r(v1, v18);
		return bsl_r(v20, splat(0u8 as u32), v19);
	}
}

/// `digest_before`, called.
pub(super) unsafe fn id15449ab32951132(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v12.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v21 = ceq_r(a2, splat(v19 as u32));
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v32 = (((v13.wrapping_add(((v15.wrapping_add(8u32.wrapping_mul(v19.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0))) as u64))) as u64)) as *const u64).read_unaligned();
			(v35, v36) = (v22, v32);
			break 'b3;
		} else {
			(v35, v36) = (v5, v10);
			break 'b3;
		}
	}
	'b6: {
		v37 = bic_r(v1, v35);
		v38 = any(&v37);
		if v38 {
			v42 = add_r(splat(v15 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6))))));
			v45 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v37, v42), 1);
			v47 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a2));
			v50 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v37, v47), 1);
			v52 = bsl_w(v37, add64(v45, v50), splat64(v36 as u64));
			v55 = v52;
			break 'b6;
		} else {
			v55 = splat64(v36 as u64);
			break 'b6;
		}
	}
	return v55;
}

/// `merge_digests_items_n`, called.
pub(super) unsafe fn id15ad47d696299cf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	'b3: {
		v3 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v20, v22);
			v34 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v38);
		v40 = fla(cx.fp as u64 + 26112, 64);
		cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v42 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v3);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v51 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
			v57 = bsl_r(v47, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v53, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
			v60 = v57;
			break 'b6;
		} else {
			v60 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v60;
}

/// `runs_index`, called.
pub(super) unsafe fn id195acf8056f0fb6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<2>;
	let mut v164: u32;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v301: R<4>;
	let mut v302: u64;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v314: R<2>;
	let mut v231: R<2>;
	let mut v237: R<2>;
	let mut v235: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v254: R<2>;
	let mut v257: u64;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v264: R<2>;
	let mut v267: u64;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = i8647c2015b4b7a25(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<2, 4>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = ia1a8c8ae3b8060f7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, splat64(a0 as u64), sub_r(v77, splat(1u32 as u32)), splat(a1 as u32));
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v104 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v102.wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words2(v96)[last(&v18)] as u32));
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, splat64(a0 as u64), splat(a1 as u32), splat(v119 as u32));
											v144 = and_r((lo::<2, 4>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words2(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v150 = (v135 as u64);
											(((a0.wrapping_add(((v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words2(v149)[last(&v110)] as u32));
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
										} else {
											break 'b14;
										}
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			}
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), splat(a1 as u32), splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<2, 4>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<2, 4>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<2, 4>(shr64(v223, (32u64 as u32) % 64));
											v243 = v240;
											break 'b47;
										} else {
											v243 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let a = [(v247 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words2(v237); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words2(v237); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words2(v243); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words2(v243); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v287 = v212.wrapping_add(1u32);
										if v117 {
											if ((v287 < v176)) {
												v212 = v287;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let a = [(v295 as u64); 8]; let xs = words2(v206); let ys = [0; 8]; let b = bits(&v209); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, splat64(((a2 as u64)) as u64));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<2, 4>(v301);
				v304 = { let a = [(v302 as u64); 8]; let xs = words2(v303); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v301, (32u64 as u32) % 64))), v309)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_fits`, called.
pub(super) unsafe fn id1c58a514297565e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v89: R<4>;
	let mut v93: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v21 = (l64(a0)[first(&v2)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = (l64(a1)[first(&v2)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a3)[first(&v2)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v41 = and_r(v40, splat(255u32 as u32));
			v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v46 = i9b7ed98edae0d3d5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v41, a6);
			v48 = ceq_r(v46, R([vdupq_n_u32(0); 2]));
			v49 = and_r(v2, v48);
			v50 = bic_r(v2, v49);
			v51 = any(&v50);
			if v51 {
				(v59, v60, v61, v62) = (v50, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l6: loop {
					'b11: {
						v63 = any(&v59);
						if v63 {
							v71 = clt_r(v60, v45);
							v72 = and_r(v59, v71);
							v73 = any(&v72);
							if v73 {
								'b14: {
									v79 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v60))));
									v81 = add64(a0, cat_w(v79, R([vdupq_n_u32(0); 2])));
									v82 = lda_u32(v81, v72);
									v84 = ceq_r(v82, splat(3u32 as u32));
									v85 = and_r(v72, v84);
									v86 = any(&v85);
									if v86 {
										v89 = iecb301a4002b050e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, v60);
										v93 = lda_u32(add64(a0, cat_w(add_r(v79, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v85);
										v96 = iecb301a4002b050e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v98 = ne64(v89, v96);
										v99 = and_r(v85, v98);
										v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v61);
										v101 = orr_r(v62, v99);
										v102 = bic_r(v85, v101);
										(v105, v106, v107) = (v102, v101, v100);
										break 'b14;
									} else {
										(v105, v106, v107) = (v10, v62, v61);
										break 'b14;
									}
								}
								'b19: {
									v108 = bic_r(v72, v105);
									v109 = bic_r(v108, v106);
									v110 = any(&v109);
									if v110 {
										'b20: {
											v112 = lda_u32(v81, v109);
											v113 = ceq_r(v112, splat(2u32 as u32));
											v115 = orr_r(v113, ceq_r(v112, splat(4u32 as u32)));
											v117 = orr_r(v115, ceq_r(v112, splat(5u32 as u32)));
											v118 = v117;
											v119 = and_r(v109, v118);
											v120 = any(&v119);
											if v120 {
												v128 = iecb301a4002b050e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, v41, a6, v60);
												v129 = i0d4bd3d4c5a9ffa4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, a3, a4, v79);
												v131 = bsl_r(v119, ne64(v128, v129), v117);
												v134 = v131;
												break 'b20;
											} else {
												v134 = v117;
												break 'b20;
											}
										}
										v135 = v134;
										v136 = and_r(v109, v135);
										v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v107);
										v138 = orr_r(v106, v136);
										(v123, v124) = (v138, v137);
										break 'b19;
									} else {
										(v123, v124) = (v106, v107);
										break 'b19;
									}
								}
								v125 = bic_r(v72, v123);
								v126 = any(&v125);
								if v126 {
									v141 = bsl_r(v125, add_r(v60, splat(1u32 as u32)), v60);
									(v59, v60, v61, v62) = (v125, v141, v124, v123);
									continue 'l6;
								} else {
									(v65, v66) = (v123, v124);
									break 'b11;
								}
							} else {
								(v65, v66) = (v62, v61);
								break 'b11;
							}
						} else {
							(v65, v66) = (v62, v61);
							break 'b11;
						}
					}
					v67 = bic_r(v50, v65);
					v68 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
					v55 = v68;
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = id3b922d6e6014477(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2, v30, a4, a5, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

