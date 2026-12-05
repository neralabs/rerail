//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `cache_open_open_items_inner`, called.
pub(super) unsafe fn i68f15589fa8f0c0d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_count_before`, called.
pub(super) unsafe fn i69338be5bfb3eaf9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v43: R<4>;
	'b3: {
		v1 = k;
		v20 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
		v23 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v1, v20), 1);
		v24 = i958471deaa8ad83c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
		v26 = ceq_r(v24, splat(4294967295u32 as u32));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add_r(a8, splat(8u32 as u32));
			v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v27, v30), 1);
			v34 = i35a238be7f54074d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, a0, v23, v24);
			v35 = fla((cx.fp as u64).wrapping_add(16640), 80);
			i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, a0, v34);
			v37 = fla((cx.fp as u64).wrapping_add(28672), 80);
			cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v27, 80);
			v39 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, v35, v24, v33);
			v40 = bsl_w(v27, v39, splat64((0i64 as i64) as u64));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v43;
}

/// `k0_args`, called.
pub(super) unsafe fn i6955b61e8707a695(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: i64;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(32u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = i9adaf297f7869e16(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v11 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i834cba625946bbde(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							ie62bdf9768e1ed52(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, splat64(v51 as u64), v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 2])));
							v60 = icff87e1a32428134(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = i4322b7bb48d3ef54(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, a0, a4, v24);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `own_get`, called.
pub(super) unsafe fn i696f7c9a6a904176(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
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
			v29 = ib3701cf978714f86(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v15, v19, v28, a2);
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
			v39 = i1a9268f4e04885d5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v16, v35, add_r(v37, splat(40u32 as u32)), a1, a2);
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

/// `k0_pass_place_items`'s chunk of every lane.
pub(super) unsafe fn i697ca59d5800b912(cx: Cx) {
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
	ib85c2c23f3a25da4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn i6984f712afafa05a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v19: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	'b4: {
		v0 = k;
		v12 = 0u32;
		v19 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v23 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v19)), a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v12 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (l64(a0)[first(&v43) & 7] as u64);
					v45 = (l64(a1)[first(&v43) & 7] as u64);
					v46 = (l64(a2)[first(&v43) & 7] as u64);
					v47 = (words2(a7)[first(&v43) & 7] as u32);
					v48 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, v44, v45, v46, a6, v47);
					v49 = bsl_r(v43, splat(v48 as u32), v36);
					v50 = bic_r(v34, v43);
					(v34, v35, v36) = (v50, v43, v49);
					continue 'l3;
				} else {
					v52 = bsl_r(v27, v36, v24);
					v32 = v52;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i6a385537b31c0147(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `intern_scan_inner`, called.
pub(super) unsafe fn i6a587e1102f84807(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v13: R<2>;
	let mut v46: u32;
	let mut v58: bool;
	let mut v75: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: u32;
	let mut v146: R<2>;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v241: u64;
	let mut v245: u64;
	let mut v247: R<2>;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v147: R<2>;
	let mut v269: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: u64;
	let mut v280: u32;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<4>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v310: R<4>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v699: u64;
	let mut v700: u32;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v344: R<4>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v357: R<4>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v367: R<4>;
	let mut v368: R<2>;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v377: R<2>;
	let mut v394: u32;
	let mut v397: u64;
	let mut v398: u32;
	let mut v399: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v406: u32;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v434: R<4>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v446: R<4>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v471: R<4>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v416: u32;
	let mut v417: R<4>;
	let mut v419: R<4>;
	let mut v421: R<4>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<4>;
	let mut v508: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<4>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v543: bool;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v530: u32;
	let mut v531: R<4>;
	let mut v533: R<2>;
	let mut v534: u32;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v431: u32;
	let mut v596: R<4>;
	let mut v597: R<4>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v545: R<2>;
	let mut v635: u32;
	let mut v636: u32;
	let mut v637: u32;
	let mut v638: u32;
	let mut v639: R<2>;
	let mut v640: u32;
	let mut v610: R<2>;
	let mut v611: u32;
	let mut v612: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: u32;
	let mut v551: R<2>;
	let mut v552: R<4>;
	let mut v555: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v565: R<4>;
	let mut v566: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v579: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v613: bool;
	let mut v651: R<4>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v665: R<4>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v679: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v622: R<2>;
	let mut v624: R<4>;
	let mut v625: R<2>;
	let mut v626: u32;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v692: R<2>;
	let mut v695: R<4>;
	let mut v696: R<2>;
	let mut v632: u32;
	v13 = k;
	v46 = 0u32;
	v58 = false;
	v75 = 0u64;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (cx.fp as u64).wrapping_add(8704);
	v82 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v84 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v87 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a5, a3, a29);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v91 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a5, a3, v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v79) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v107 = a29.wrapping_sub(v91);
			v109 = ceq_r(a30, splat(0u32 as u32));
			v110 = and_r(v13, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v113 = a27.wrapping_add(0u64);
					v118 = (((v105.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v119 = (v107 >= v118);
					if v119 {
						v133 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v130 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v131 = (v130 != 0u32);
							if v131 {
								v146 = splat(if v131 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v142 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v144 = bsl_r(v110, splat(if ((v142 != 0u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
								v146 = v144;
								break 'b13;
							}
						}
						v147 = bsl_r(v110, v146, splat(if v119 { u32::MAX } else { 0 }));
						v133 = v147;
						break 'b8;
					}
				}
				v134 = v133;
				v135 = bic_r(v110, v134);
				v137 = (words2(bsl_r(v135, splat(0u32 as u32), splat(1u32 as u32)))[first(&v110) & 7] as u32);
				(((v113 as u64)) as *mut u32).write_unaligned(v137);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v124 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v125 = (v124 != 0u32);
		if v125 {
			return ;
		} else {
			v150 = fla((cx.fp as u64).wrapping_add(20992), 168);
			v151 = fla((cx.fp as u64).wrapping_add(26368), 168);
			iaab83d3eb333f8c5(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v81, v95, v98);
			v153 = fla((cx.fp as u64).wrapping_add(58880), 168);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(58880), &v13, 168);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26368), &v13, 168);
			v156 = (cx.fp as u64).wrapping_add(31744);
			v158 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v81, v158);
			v160 = (cx.fp as u64).wrapping_add(46336);
			core::ptr::write_bytes((v160 as u64) as *mut u8, 0, 16);
			(((v160 as u64)) as *mut u64).write_unaligned(v159);
			v163 = (cx.fp as u64).wrapping_add(46344);
			v165 = (((v159.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v163 as u64)) as *mut u32).write_unaligned(v165);
			v167 = (cx.fp as u64).wrapping_add(47104);
			core::ptr::copy((v160 as u64) as *const u8, (v167 as u64) as *mut u8, 16);
			v169 = (cx.fp as u64).wrapping_add(32256);
			core::ptr::copy((v167 as u64) as *const u8, (v169 as u64) as *mut u8, 16);
			core::ptr::copy((v169 as u64) as *const u8, (v156 as u64) as *mut u8, 16);
			v173 = (((v169.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v175 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v81, v175);
			v178 = (((v95.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v81, v178);
			v180 = fla((cx.fp as u64).wrapping_add(21016), 168);
			v181 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v183 = lda_u32(add64(v181, splat64(332u64 as u64)), v13);
			v186 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v187 = fla((cx.fp as u64).wrapping_add(33792), 24);
			v188 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v189 = sub_r(v183, splat(1u32 as u32));
			v190 = fla((cx.fp as u64).wrapping_add(34560), 24);
			v191 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 168)) as *const u64).read_unaligned();
			i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v191, v189);
			v193 = fla((cx.fp as u64).wrapping_add(48640), 24);
			cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(48640), &v13, 24);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(34560), &v13, 24);
			v196 = i95d1077fb7232906(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v187);
			v197 = i6f55e39747f6885c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v156, v187, v196);
			v199 = ceq_r(v197, splat(4294967295u32 as u32));
			v200 = bic_r(v13, v199);
			v201 = bsl_r(v200, splat(0u32 as u32), v183);
			v202 = add_r(v201, splat(2u32 as u32));
			v204 = add_r(v202, mul_r(splat(2u32 as u32), v186));
			v205 = fla((cx.fp as u64).wrapping_add(46080), 16);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v13, 16);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v208 = fla((cx.fp as u64).wrapping_add(46088), 16);
			v209 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v213 = lda_u32(add64(v207, cat_w(add_r(v209, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v13, 16);
			v215 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v216 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v220 = lda_u32(add64(v215, cat_w(add_r(v216, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v13, 16);
			v222 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v223 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v227 = lda_u32(add64(v222, cat_w(add_r(v223, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v13, 16);
			v229 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v230 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v234 = lda_u32(add64(v229, cat_w(add_r(v230, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			v237 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v234, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v241 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v245 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268) = (v13, 0u32, splat(v46 as u32), splat(if v58 { u32::MAX } else { 0 }), splat(if v58 { u32::MAX } else { 0 }), splat(v46 as u32), splat(v46 as u32), splat64(v75 as u64), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32));
			'l14: loop {
				'b19: {
					v269 = any(&v247);
					if v269 {
						v273 = clt_r(splat(v248 as u32), v204);
						v274 = and_r(v247, v273);
						v275 = any(&v274);
						if v275 {
							'b24: {
								v278 = iba74208267ef5049(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v274, v150, v176, v201, v204, v248, v245, a30, a31, a27);
								v280 = (v278.wrapping_shr(32u64 as u32) as u32);
								v283 = clt_r(a30, splat(((v278 as u32)) as u32));
								v284 = and_r(v274, v283);
								v285 = bic_r(v274, v283);
								v287 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v289 = ld_u32(base_on(&v284, 0u64.wrapping_add((v245 as u64))), ix_on(v284, a30), 4);
								v291 = bsl_r(v285, splat(4294967295u32 as u32), bsl_r(v284, v289, v249));
								v292 = fla((cx.fp as u64).wrapping_add(38168), 32);
								{ let i = words2(iota(0)); stj_u8(v274, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38168)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v294 = bsl_r(v274, splat(if false { u32::MAX } else { 0 }), v250);
								v295 = fla((cx.fp as u64).wrapping_add(38169), 32);
								{ let i = words2(iota(0)); stj_u8(v274, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38169)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v297 = bsl_r(v274, splat(if false { u32::MAX } else { 0 }), v251);
								v298 = fla((cx.fp as u64).wrapping_add(38172), 32);
								{ let i = words2(iota(0)); stj_u32(v274, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38172)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v300 = bsl_r(v274, splat(4294967295u32 as u32), v252);
								v302 = cne_r(v291, splat(4294967295u32 as u32));
								v303 = and_r(v274, v302);
								v304 = any(&v303);
								if v304 {
									v307 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v308 = fla((cx.fp as u64).wrapping_add(39168), 32);
									ia6d5eb3da127a229(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v303, v150, v176, v179, v201, v291);
									v310 = fla((cx.fp as u64).wrapping_add(53760), 32);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(53760), &v303, 32);
									cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(39168), &v303, 32);
									v314 = ld_u32(((cx.fp as u64).wrapping_add(39168).wrapping_add(8u64)) as *const u8, iota(0), 32);
									v316 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39168).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v318 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39168).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v320 = ld_u32(((cx.fp as u64).wrapping_add(39168).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v321 = bsl_r(v303, v314, v253);
									v322 = bsl_r(v303, v316, v294);
									v323 = bsl_r(v303, v318, v297);
									v324 = bsl_r(v303, v320, v300);
									(v327, v328, v329, v330) = (v322, v323, v321, v324);
									break 'b24;
								} else {
									(v327, v328, v329, v330) = (v294, v297, v253, v300);
									break 'b24;
								}
							}
							'b27: {
								v331 = v327;
								v332 = and_r(v274, v331);
								v333 = bic_r(v274, v331);
								v334 = any(&v332);
								if v334 {
									v336 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v337 = i95d1077fb7232906(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v332, v336);
									v338 = bsl_w(v332, v337, v254);
									v341 = v338;
									break 'b27;
								} else {
									v341 = v254;
									break 'b27;
								}
							}
							'b30: {
								v342 = bsl_w(v333, splat64(0u64 as u64), v341);
								if v334 {
									v344 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v345 = i6f55e39747f6885c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v332, v156, v344, v342);
									v346 = bsl_r(v332, v345, v255);
									v349 = v346;
									break 'b30;
								} else {
									v349 = v255;
									break 'b30;
								}
							}
							v350 = bsl_r(v333, splat(4294967295u32 as u32), v349);
							v351 = and_r(v327, v328);
							v352 = ceq_r(v350, splat(4294967295u32 as u32));
							v353 = and_r(v351, v352);
							v354 = mul_r(splat(2u32 as u32), a30);
							v357 = add64(splat64(a28 as u64), mul64(cat_w(v354, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v358 = v353;
							v359 = and_r(v274, v358);
							v360 = bic_r(v274, v358);
							v362 = bsl_r(v360, splat(4294967295u32 as u32), bsl_r(v359, v291, v256));
							{ let i = words2(v354); stj_u32(v274, v362, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v364 = add_r(v354, splat(1u32 as u32));
							v367 = add64(splat64(a28 as u64), mul64(cat_w(v364, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v368 = lo::<2, 4>(v342);
							{ let i = words2(v364); stj_u32(v274, v368, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v372, v373, v374) = (v274, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v375 = any(&v372);
									if v375 {
										v386 = and_r(v353, clt_r(splat(v373 as u32), a30));
										v389 = and_r(v386, ceq_r(v374, splat(4294967295u32 as u32)));
										v390 = and_r(v372, v389);
										v391 = any(&v390);
										if v391 {
											'b41: {
												v394 = 2u32.wrapping_mul(v373);
												v397 = a28.wrapping_add((((v394 as u64)).wrapping_mul(4u64)));
												v398 = (((v397 as u64)) as *const u32).read_unaligned();
												v399 = (v398 != 4294967295u32);
												if v399 {
													v406 = (((a28.wrapping_add((((v394.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v408 = bsl_r(v390, ceq_r(splat(v406 as u32), v368), splat(if v399 { u32::MAX } else { 0 }));
													v411 = v408;
													break 'b41;
												} else {
													v411 = splat(if v399 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v412 = v411;
												v413 = and_r(v390, v412);
												v414 = any(&v413);
												if v414 {
													v416 = (((v397 as u64)) as *const u32).read_unaligned();
													v417 = fla((cx.fp as u64).wrapping_add(41472), 32);
													ia6d5eb3da127a229(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v413, v150, v176, v179, v201, splat(v416 as u32));
													v419 = fla((cx.fp as u64).wrapping_add(53760), 32);
													cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(53760), &v413, 32);
													v421 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v422 = ica4ce65fde12c8e1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v413, v417, v421);
													v423 = bsl_r(v413, v422, v411);
													v426 = v423;
													break 'b47;
												} else {
													v426 = v411;
													break 'b47;
												}
											}
											v427 = v426;
											v428 = and_r(v390, v427);
											v429 = bsl_r(v428, splat(v373 as u32), v374);
											if v391 {
												v431 = v373.wrapping_add(1u32);
												(v372, v373, v374) = (v390, v431, v429);
												continue 'l31;
											} else {
												v377 = v429;
												break 'b36;
											}
										} else {
											v377 = v374;
											break 'b36;
										}
									} else {
										v377 = v374;
										break 'b36;
									}
								}
								'b42: {
									v379 = and_r(v353, ceq_r(v377, splat(4294967295u32 as u32)));
									v380 = v379;
									v381 = and_r(v274, v380);
									v382 = bic_r(v274, v380);
									v383 = any(&v381);
									if v383 {
										v434 = fla((cx.fp as u64).wrapping_add(38144), 32);
										v435 = i011b72d5f552c245(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v381, v434);
										v436 = bsl_r(v381, v435, v257);
										v439 = v436;
										break 'b42;
									} else {
										v439 = v257;
										break 'b42;
									}
								}
								'b49: {
									v440 = bsl_r(v382, splat(0u32 as u32), v439);
									v441 = fla((cx.fp as u64).wrapping_add(41728), 8);
									v443 = bsl_r(v382, splat(0u32 as u32), bsl_r(v381, splat(1u32 as u32), v258));
									v444 = fla((cx.fp as u64).wrapping_add(41984), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v274, v443, a30, a31, a27);
									v446 = fla((cx.fp as u64).wrapping_add(49152), 8);
									cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(49152), &v274, 8);
									cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(41984), &v274, 8);
									v449 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v450 = fla((cx.fp as u64).wrapping_add(42496), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v274, v440, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49152), &v274, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v274, 8);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v274, 16);
									v455 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v456 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v460 = lda_u32(add64(v455, cat_w(add_r(v456, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v274);
									v461 = bsl_r(v274, v460, v259);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v274, 16);
									v463 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v464 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v468 = lda_u32(add64(v463, cat_w(add_r(v464, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v274);
									v469 = bsl_r(v274, v468, v260);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v274, 16);
									v471 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v472 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v476 = lda_u32(add64(v471, cat_w(add_r(v472, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v274);
									v477 = bsl_r(v274, v476, v261);
									v478 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v481 = and_r(v379, clt_r(add_r(v461, v478), v220));
									v482 = v481;
									v483 = and_r(v274, v482);
									v484 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v488 = and_r(v481, cle_r(add_r(add_r(v469, v484), v440), v227));
									v489 = v488;
									v490 = and_r(v274, v489);
									v491 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v495 = and_r(v488, clt_r(add_r(v477, v491), v237));
									v496 = and_r(v274, v495);
									v497 = any(&v496);
									if v497 {
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v496, 16);
										v500 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
										v501 = add_r(v500, splat(88u32 as u32));
										v504 = and_r(v501, splat(((!0u32)) as u32));
										v505 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
										v508 = lda_u32(add64(v505, cat_w(v501, R([vdupq_n_u32(0); 2]))), v496);
										v512 = bsl_r(v496, add_r(v504, mul_r(v508, splat((1i64 as i32) as u32))), v262);
										v513 = add_r(v512, v469);
										v514 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
										v515 = add_r(v513, v514);
										v516 = fla((cx.fp as u64).wrapping_add(44288), 4);
										{ let i = words2(iota(0)); stj_u32(v496, v329, |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v540, v541, v542) = (v496, v263, v515);
										'l48: loop {
											'b58: {
												v543 = any(&v540);
												if v543 {
													v596 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v597 = fla((cx.fp as u64).wrapping_add(44544), 4);
													v598 = i0fdf96ed9f038692(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v540, v596, v516, v597);
													v599 = bsl_r(v540, v598, v541);
													v600 = cne_r(v598, splat(0u32 as u32));
													v603 = and_r(v600, cne_r(v599, splat(4294967295u32 as u32)));
													v604 = and_r(v540, v603);
													v605 = any(&v604);
													if v605 {
														(v610, v611, v612) = (v604, 0u32, v542);
														'l60: loop {
															v613 = any(&v610);
															if v613 {
																v616 = clt_r(splat(v611 as u32), v599);
																v617 = and_r(v610, v616);
																v618 = any(&v617);
																if v618 {
																	v622 = bsl_r(v617, add_r(v612, splat(1u32 as u32)), v612);
																	v624 = add64(splat64(v173 as u64), cat_w(v612, R([vdupq_n_u32(0); 2])));
																	v625 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
																	v626 = 8u32.wrapping_mul(v611);
																	{ let i = words2(v612); stj_u8(v617, and_r(R(core::array::from_fn(|r| vshlq_u32(v625.0[r], vdupq_n_s32(-(((v626 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v618 {
																		v632 = v611.wrapping_add(1u32);
																		(v610, v611, v612) = (v617, v632, v622);
																		continue 'l60;
																	} else {
																		(v540, v541, v542) = (v604, v599, v622);
																		continue 'l48;
																	}
																} else {
																	(v540, v541, v542) = (v604, v599, v612);
																	continue 'l48;
																}
															} else {
																(v540, v541, v542) = (v604, v599, v612);
																continue 'l48;
															}
														}
													} else {
														v545 = v599;
														break 'b58;
													}
												} else {
													v545 = v541;
													break 'b58;
												}
											}
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v496, 16);
											v547 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											v548 = add_r(v547, splat(64u32 as u32));
											v549 = (!7u32);
											v551 = and_r(v548, splat(v549 as u32));
											v552 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v555 = lda_u32(add64(v552, cat_w(v548, R([vdupq_n_u32(0); 2]))), v496);
											v559 = bsl_r(v496, add_r(v551, mul_r(v555, splat((8i64 as i32) as u32))), v264);
											v560 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v563 = add_r(v559, mul_r(splat(8u32 as u32), add_r(v461, v560)));
											v565 = add64(splat64(v173 as u64), cat_w(v563, R([vdupq_n_u32(0); 2])));
											v566 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											{ let i = words2(v563); stj_u64(v496, cat_w(add_r(add_r(v469, v566), v440), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v496, 16);
											v572 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											v573 = add_r(v572, splat(72u32 as u32));
											v575 = and_r(v573, splat(v549 as u32));
											v576 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v579 = lda_u32(add64(v576, cat_w(v573, R([vdupq_n_u32(0); 2]))), v496);
											v583 = bsl_r(v496, add_r(v575, mul_r(v579, splat((8i64 as i32) as u32))), v265);
											v584 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v587 = add_r(v583, mul_r(splat(8u32 as u32), add_r(v461, v584)));
											{ let i = words2(v587); stj_u64(v496, v342, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v591 = add_r(v213, v461);
											v592 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v594 = bsl_r(v496, add_r(v591, v592), splat(4294967295u32 as u32));
											(v520, v521, v522, v523, v524) = (v594, v545, v512, v559, v583);
											break 'b49;
										}
									} else {
										(v520, v521, v522, v523, v524) = (splat(4294967295u32 as u32), v263, v262, v264, v265);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words2(a30); stj_u32(v274, v520, |j| ((0u64.wrapping_add((v241 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v527 = bic_r(v274, v495);
									v529 = bsl_r(v527, splat(0u32 as u32), bsl_r(v496, splat(1u32 as u32), v266));
									v530 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v274, v529, a30, a31, a27);
									v531 = fla((cx.fp as u64).wrapping_add(44288), 4);
									v533 = bsl_r(v527, splat(0u32 as u32), bsl_r(v496, v440, v267));
									v534 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v274, v533, a30, a31, a27);
									{ let i = words2(iota(0)); stj_u32(v274, splat(v534 as u32), |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v537 = and_r(v274, v109);
									v538 = any(&v537);
									if v538 {
										v635 = (words2(v213)[first(&v537) & 7] as u32);
										v636 = (words2(v461)[first(&v537) & 7] as u32);
										v637 = (words2(v477)[first(&v537) & 7] as u32);
										v638 = (words2(v469)[first(&v537) & 7] as u32);
										v639 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44288)) as *const u32).add(4 * r))));
										v640 = (((cx.fp as u64).wrapping_add(44288).wrapping_add(first(&v537) as u64 * 4)) as *const u32).read_unaligned();
										i2cf10de048dd8b84(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v537, v156, v635, v636, v530, v637, v638, v640);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v647 = and_r(v327, cne_r(v330, splat(4294967295u32 as u32)));
									v648 = and_r(v274, v647);
									v649 = any(&v648);
									if v649 {
										'b70: {
											v651 = fla((cx.fp as u64).wrapping_add(44544), 4);
											{ let i = words2(iota(0)); stj_u32(v648, v350, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v655 = and_r(ceq_r(v328, R([vdupq_n_u32(0); 2])), v352);
											v656 = and_r(v648, v655);
											v657 = bic_r(v648, v655);
											v658 = any(&v656);
											if v658 {
												v665 = fla((cx.fp as u64).wrapping_add(38144), 32);
												v666 = i6f55e39747f6885c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v656, v156, v665, v342);
												v667 = cne_r(v666, splat(4294967295u32 as u32));
												v668 = v667;
												v669 = and_r(v656, v668);
												v670 = add_r(v213, v461);
												v671 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
												v675 = and_r(v667, clt_r(v666, add_r(v670, v671)));
												v676 = and_r(v656, v675);
												v677 = bic_r(v656, v675);
												v679 = bsl_r(v677, splat(0u32 as u32), bsl_r(v676, v666, v268));
												{ let i = words2(iota(0)); stj_u32(v656, v679, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v683, v684) = (v666, v679);
												break 'b70;
											} else {
												(v683, v684) = (v521, v268);
												break 'b70;
											}
										}
										v685 = and_r(v657, v380);
										v686 = bic_r(v657, v380);
										{ let i = words2(iota(0)); stj_u32(v685, v520, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v688 = and_r(v686, v358);
										v692 = ld_u32(base_on(&v688, 0u64.wrapping_add((v241 as u64))), ix_on(v688, v377), 4);
										{ let i = words2(iota(0)); stj_u32(v688, v692, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v695 = add64(splat64(v176 as u64), cat_w(v330, R([vdupq_n_u32(0); 2])));
										v696 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
										{ let i = words2(v330); stj_u32(v648, v696, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										(v661, v662) = (v683, v684);
										break 'b67;
									} else {
										(v661, v662) = (v521, v268);
										break 'b67;
									}
								}
								(v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268) = (v274, v280, v291, v327, v328, v330, v329, v342, v350, v362, v440, v443, v461, v469, v477, v522, v661, v523, v524, v529, v533, v662);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v111 {
					v699 = v106.wrapping_add(380u64);
					v700 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v110) as u64 * 168)) as *const u32).read_unaligned();
					(((v699 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v700)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `seq_val`, called.
pub(super) unsafe fn i6a6dd5b5b547730b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v4: i64;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v24: R<4>;
	'b3: {
		v0 = k;
		v4 = 0i64;
		v8 = ia32b9bad588aced1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		v9 = lda_u32(a1, v0);
		v11 = ceq_r(v9, splat(0u32 as u32));
		v12 = and_r(v0, v11);
		v13 = bic_r(v0, v11);
		v14 = any(&v12);
		if v14 {
			v16 = add64(a1, splat64(8u64 as u64));
			v17 = lda_u32(v16, v12);
			v18 = lda_u32(v16, v12);
			v20 = i388228a7feb31899(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, a0, a1, a2, cge_r(v18, splat(3u32 as u32)));
			v21 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, v17, v8, v20);
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat64(v4 as u64);
			break 'b3;
		}
	}
	return bsl_w(v13, v8, v24);
}

/// `same_cols`, called.
pub(super) unsafe fn i6a7609a28bbdddf5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v44: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0i64;
		v13 = false;
		if ((0u32 < a5)) {
			(v16, v17, v18, v19, v20) = (v2, 0u32, splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v21 = i8db722f162c945a4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, a1, a2);
				v22 = fla((cx.fp as u64).wrapping_add(14080), 80);
				i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, v21);
				v24 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v16, 80);
				v26 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, v22, a2, splat(v17 as u32));
				v27 = bsl_w(v16, v26, v18);
				v28 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v16, a3, a4, v17);
				v30 = ne64(v27, splat64(v28 as u64));
				v31 = and_r(v16, v30);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v19);
				v33 = orr_r(v20, v31);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v17.wrapping_add(1u32);
					if v35 {
						if ((v44 < a5)) {
							(v16, v17, v18, v19, v20) = (v34, v44, v27, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v10, splat(if v13 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v2, v37);
	return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
}

/// `ch_reaches`, called.
pub(super) unsafe fn i6a927ada613c5842(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v33: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v53: bool;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v54: bool;
	let mut v64: u32;
	let mut v65: bool;
	let mut v68: bool;
	let mut v58: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v171: bool;
	let mut v59: bool;
	let mut v82: u32;
	let mut v87: u32;
	let mut v91: u32;
	let mut v157: u32;
	let mut v93: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: bool;
	let mut v177: u32;
	let mut v95: u32;
	let mut v99: u32;
	let mut v100: bool;
	let mut v179: u32;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u32;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	let mut v194: u32;
	let mut v199: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v208: bool;
	let mut v213: u32;
	let mut v214: u32;
	let mut v122: u32;
	let mut v127: u32;
	let mut v131: u32;
	let mut v219: u32;
	let mut v104: bool;
	let mut v137: u32;
	let mut v149: u32;
	let mut v106: bool;
	let mut v145: u32;
	'b4: {
		v2 = k;
		v9 = 0u32;
		v15 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
				v25 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v24 as u64)) as *mut u32).write_unaligned(((v25 & ((!4u32)))));
				v29 = any(&v2);
				if v29 {
					v33 = v19.wrapping_add(1u32);
					if v29 {
						if ((v33 < a1)) {
							v19 = v33;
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
	'l4: loop {
		'b12: {
			if v17 {
				(v43, v44) = (0u32, false);
				'l11: loop {
					'b19: {
						v46 = 1200u32.wrapping_add(16u32.wrapping_mul(v43));
						v50 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v51 = (v50 == 0u32);
						if v51 {
							v64 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v65 = (v64 > 0u32);
							v68 = v65;
							break 'b19;
						} else {
							v68 = v51;
							break 'b19;
						}
					}
					'b27: {
						if ((!v68)) {
							v58 = v44;
							break 'b27;
						} else {
							v74 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
							v75 = (((v74 as u64)) as *const u32).read_unaligned();
							if ((((v75 & 4u32)) != 0u32)) {
								v58 = v44;
								break 'b27;
							} else {
								v82 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
								v87 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v82)) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v87.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v17 {
									v93 = 0u32;
									'l41: loop {
										'b49: {
											v95 = 1200u32.wrapping_add(16u32.wrapping_mul(v93));
											v99 = (((a0.wrapping_add(((v95.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v100 = (v99 == 0u32);
											if v100 {
												v112 = (((a0.wrapping_add(((v95.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v113 = (v112 > 0u32);
												v116 = v113;
												break 'b49;
											} else {
												v116 = v100;
												break 'b49;
											}
										}
										'b57: {
											if ((!v116)) {
												break 'b57;
											} else {
												'b66: {
													v122 = (((a0.wrapping_add(((v95 as u64))) as u64)) as *const u32).read_unaligned();
													v127 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v122)) as u64))) as u64)) as *const u32).read_unaligned();
													v131 = (((a0.wrapping_add(((v127.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v131 != a3)) {
														v137 = (((a0.wrapping_add(((v95.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v137 & 4u32)) == 0u32)) {
															break 'b57;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v106 = i711a7a4c11c82d19(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v93, v91);
												if ((!v106)) {
													break 'b57;
												} else {
													v145 = (((v74 as u64)) as *const u32).read_unaligned();
													(((v74 as u64)) as *mut u32).write_unaligned(((v145 | 4u32)));
													v58 = true;
													break 'b27;
												}
											}
										}
										v104 = any(&v2);
										if v104 {
											v149 = v93.wrapping_add(1u32);
											if v104 {
												if ((v149 < a1)) {
													v93 = v149;
													continue 'l41;
												} else {
													v58 = v44;
													break 'b27;
												}
											} else {
												v58 = v44;
												break 'b27;
											}
										} else {
											v58 = v44;
											break 'b27;
										}
									}
								} else {
									v58 = v44;
									break 'b27;
								}
							}
						}
					}
					v59 = any(&v2);
					if v59 {
						v157 = v43.wrapping_add(1u32);
						if v59 {
							if ((v157 < a1)) {
								(v43, v44) = (v157, v58);
								continue 'l11;
							} else {
								v53 = v58;
								break 'b12;
							}
						} else {
							v53 = v58;
							break 'b12;
						}
					} else {
						v53 = v58;
						break 'b12;
					}
				}
			} else {
				v53 = false;
				break 'b12;
			}
		}
		'b22: {
			v54 = any(&v2);
			if v54 {
				if v53 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v54 {
				if v54 {
					if v17 {
						(v173, v174, v175, v176, v177) = (0u32, v9, v9, false, v9);
						'l42: loop {
							'b52: {
								v179 = 1200u32.wrapping_add(16u32.wrapping_mul(v173));
								v182 = a0.wrapping_add(((v179.wrapping_add(8u32) as u64)));
								v183 = (((v182 as u64)) as *const u32).read_unaligned();
								v184 = if any(&v2) { v183 } else { v174 };
								if ((((v184 & 4u32)) != 0u32)) {
									v194 = (((a0.wrapping_add(((v179 as u64))) as u64)) as *const u32).read_unaligned();
									v199 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v194)) as u64))) as u64)) as *const u32).read_unaligned();
									v203 = (((a0.wrapping_add(((v199.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v204 = if any(&v2) { v203 } else { v175 };
									if ((v204 == a4)) {
										v208 = if any(&v2) { true } else { v176 };
										(v211, v212) = (v204, v208);
										break 'b52;
									} else {
										(v211, v212) = (v204, v176);
										break 'b52;
									}
								} else {
									(v211, v212) = (v175, v176);
									break 'b52;
								}
							}
							v213 = (((v182 as u64)) as *const u32).read_unaligned();
							v214 = if any(&v2) { v213 } else { v177 };
							(((v182 as u64)) as *mut u32).write_unaligned(((v214 & ((!4u32)))));
							if v54 {
								v219 = v173.wrapping_add(1u32);
								if v54 {
									if ((v219 < a1)) {
										(v173, v174, v175, v176, v177) = (v219, v184, v211, v212, v214);
										continue 'l42;
									} else {
										v171 = v212;
										break 'b32;
									}
								} else {
									v171 = v212;
									break 'b32;
								}
							} else {
								v171 = v212;
								break 'b32;
							}
						}
					} else {
						v171 = false;
						break 'b32;
					}
				} else {
					v171 = false;
					break 'b32;
				}
			} else {
				v171 = v15;
				break 'b32;
			}
		}
		return v171;
	}
}

/// `merge_count_items_inner`, called.
pub(super) unsafe fn i6ac7e523c17ed765(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i15e32ea0101b8d1a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `sk_label_add`, called.
pub(super) unsafe fn i6ad758dfc7c9f730(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v101: R<2>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i25043b7f8aa4ed06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v26, a0, a1);
					v42 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					ia885de0726a294c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v50, a0);
					v54 = i25043b7f8aa4ed06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v50, a0, a1);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words2(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words2(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words2(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `docs_of_docs_of`'s chunk of every lane.
pub(super) unsafe fn i6b0448c59fa7fc96(cx: Cx) {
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
	ifda5b0b9307ffc5d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `key_cols`, called.
pub(super) unsafe fn i6b1e467a9725cc44(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v42: u32;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, 0u32, splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(splat(v20 as u32), a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 2]));
						v36 = (4u32.wrapping_mul(v20) as u64);
						v39 = bsl_w(v26, orr_r(v21, shl64(v34, (v36 as u32) % 64)), v21);
						if v27 {
							v42 = v20.wrapping_add(1u32);
							(v19, v20, v21) = (v26, v42, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = i4053982f7d87b1fc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `wave_filter_write_items_inner`, called.
pub(super) unsafe fn i6b42308bfca22927(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words2(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words2(v154)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i6b50cbce2504a01b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, a3);
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `consolidate_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i6c39af03563eeec1(cx: Cx) {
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
	ie0932d72a9cf018b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_join`, called.
pub(super) unsafe fn i6c5d01584fbf873d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v4: R<2>;
	let mut v13: i64;
	let mut v18: u32;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v41: i64;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v191: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v216: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v219: u32;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	v4 = k;
	v13 = 0i64;
	v18 = 0u32;
	v37 = lda_u64(add64(a0, splat64(240u64 as u64)), v4);
	v38 = fla((cx.fp as u64).wrapping_add(12800), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(12808), 88);
	v41 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	{ let i = words2(iota(0)); stj_u64(v4, splat64(v41 as u64), |j| (((cx.fp as u64).wrapping_add(12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(12816), 88);
	v44 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
	{ let i = words2(iota(0)); stj_u64(v4, v44, |j| (((cx.fp as u64).wrapping_add(12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v46 = add64(v38, splat64(40u64 as u64));
	v47 = (!0u64);
	v48 = (cx.fp as u64).wrapping_add(21504);
	v49 = v48.wrapping_add(0u64);
	(((v49 as u64)) as *mut u64).write_unaligned(v47);
	v51 = v48.wrapping_add(8u64);
	(((v51 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v53 = (cx.fp as u64).wrapping_add(15616);
	core::ptr::copy((v48 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), [(v53 as u64); 8], &v4, 16);
	v56 = add64(v38, splat64(56u64 as u64));
	(((v49 as u64)) as *mut u64).write_unaligned(0u64);
	(((v51 as u64)) as *mut i64).write_unaligned(v41);
	v59 = (cx.fp as u64).wrapping_add(16128);
	core::ptr::copy((v48 as u64) as *const u8, (v59 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), [(v59 as u64); 8], &v4, 16);
	v62 = fla((cx.fp as u64).wrapping_add(12872), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(12880), 88);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(12884), 88);
	v67 = add64(a1, splat64(20u64 as u64));
	v68 = lda_u32(v67, v4);
	{ let i = words2(iota(0)); stj_u32(v4, v68, |j| (((cx.fp as u64).wrapping_add(12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v4, 0u32, splat(v18 as u32), splat(v18 as u32), splat64(v13 as u64), splat64(v13 as u64), splat64(v13 as u64), splat(v18 as u32), splat(v18 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v81 = any(&v71);
			if v81 {
				v91 = v72.wrapping_mul(128u32);
				v92 = lda_u32(v67, v71);
				v94 = clt_r(splat(v91 as u32), v92);
				v95 = and_r(v71, v94);
				v96 = any(&v95);
				if v96 {
					v100 = lda_u32(add64(a1, splat64(24u64 as u64)), v95);
					v102 = lda_u32(add64(a1, splat64(28u64 as u64)), v95);
					v104 = add_r(v100, mul_r(splat(v72 as u32), v102));
					v105 = lda_u32(v67, v95);
					v106 = sub_r(v105, splat(v91 as u32));
					v108 = clt_r(splat(128u32 as u32), v106);
					v109 = and_r(v95, v108);
					v110 = bic_r(v95, v108);
					v112 = bsl_r(v110, v106, bsl_r(v109, splat(128u32 as u32), v73));
					v113 = bsl_r(v95, v112, v74);
					v116 = lda_u64(add64(v37, cat_w(v104, R([vdupq_n_u32(0); 2]))), v95);
					v120 = lda_u64(add64(v37, cat_w(add_r(v104, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v95);
					v121 = fla((cx.fp as u64).wrapping_add(18176), 16);
					v125 = lda_u64(add64(v37, cat_w(add_r(v104, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v95);
					{ let i = words2(iota(0)); stj_u64(v95, v125, |j| (((cx.fp as u64).wrapping_add(18176)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v127 = fla((cx.fp as u64).wrapping_add(18184), 16);
					v131 = lda_u64(add64(v37, cat_w(add_r(v104, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v95);
					{ let i = words2(iota(0)); stj_u64(v95, v131, |j| (((cx.fp as u64).wrapping_add(18184)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v133 = fla((cx.fp as u64).wrapping_add(18688), 16);
					v137 = lda_u64(add64(v37, cat_w(add_r(v104, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v95);
					{ let i = words2(iota(0)); stj_u64(v95, v137, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v139 = fla((cx.fp as u64).wrapping_add(18696), 16);
					v143 = lda_u64(add64(v37, cat_w(add_r(v104, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v95);
					{ let i = words2(iota(0)); stj_u64(v95, v143, |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v148 = lda_u32(add64(v37, cat_w(add_r(v104, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v95);
					v151 = add64(v37, cat_w(add_r(v104, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
					v152 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
					sta_u64(v151, v95, v152);
					v156 = add64(v37, cat_w(add_r(v104, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
					v157 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
					sta_u32(v156, v95, v157);
					v159 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
					v161 = lt64s(v116, v159);
					v162 = and_r(v95, v161);
					v163 = bic_r(v95, v161);
					v164 = bsl_w(v162, v116, v75);
					v165 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
					v166 = bsl_w(v163, v165, v164);
					{ let i = words2(iota(0)); stj_u64(v95, v166, |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v168 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
					v170 = lt64s(v168, v120);
					v171 = and_r(v95, v170);
					v172 = bic_r(v95, v170);
					v173 = bsl_w(v171, v120, v76);
					v174 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
					v175 = bsl_w(v172, v174, v173);
					{ let i = words2(iota(0)); stj_u64(v95, v175, |j| (((cx.fp as u64).wrapping_add(12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v177 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
					v179 = lt64s(v177, v116);
					v180 = and_r(v95, v179);
					v181 = bic_r(v95, v179);
					v182 = bsl_w(v180, v116, v77);
					v183 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
					v184 = bsl_w(v181, v183, v182);
					{ let i = words2(iota(0)); stj_u64(v95, v184, |j| (((cx.fp as u64).wrapping_add(12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v186 = fla((cx.fp as u64).wrapping_add(19456), 16);
					i77e9c29e3eb22874(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v95, v46, v121);
					v188 = fla((cx.fp as u64).wrapping_add(22528), 16);
					cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(22528), &v95, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19456), iota(0), 16), &v95, 16);
					v191 = fla((cx.fp as u64).wrapping_add(19968), 16);
					i8e93ee3f396af2a4(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v95, v56, v133);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(22528), &v95, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19968), iota(0), 16), &v95, 16);
					v195 = and_r(v148, splat(65535u32 as u32));
					v196 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u32(v95, add_r(v196, v195), |j| (((cx.fp as u64).wrapping_add(12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v199 = cat_w(v113, R([vdupq_n_u32(0); 2]));
					v200 = v120;
					v202 = sub64(v200, v116);
					v203 = { let w0 = l64(v202); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v205 = bsl_r(v95, (lo::<2, 4>(v203)), v78);
					v207 = bsl_r(v95, sub_r(splat(64u32 as u32), v205), v79);
					v209 = mul64(v199, cat_w(v207, R([vdupq_n_u32(0); 2])));
					v210 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v95, add64(v210, v209), |j| (((cx.fp as u64).wrapping_add(12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v216 = bsl_r(v95, orr_r(v80, cne_r(R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v80);
					if v96 {
						v219 = v72.wrapping_add(1u32);
						(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v95, v219, v112, v113, v166, v175, v184, v205, v207, v216);
						continue 'l1;
					} else {
						v83 = v216;
						break 'b6;
					}
				} else {
					v83 = v80;
					break 'b6;
				}
			} else {
				v83 = v80;
				break 'b6;
			}
		}
		'b11: {
			v84 = fla((cx.fp as u64).wrapping_add(12824), 88);
			v85 = lda_u32(v67, v4);
			v87 = ceq_r(v85, splat(0u32 as u32));
			v88 = bic_r(v4, v87);
			v89 = any(&v88);
			if v89 {
				v222 = ia6b915b0fce9d245(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v88, a0, a1, 0u32);
				v223 = bsl_w(v88, v222, splat64((0i64 as i64) as u64));
				v226 = v223;
				break 'b11;
			} else {
				v226 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			{ let i = words2(iota(0)); stj_u64(v4, v226, |j| (((cx.fp as u64).wrapping_add(12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v228 = fla((cx.fp as u64).wrapping_add(12832), 88);
			v229 = lda_u32(v67, v4);
			v231 = ceq_r(v229, splat(0u32 as u32));
			v232 = bic_r(v4, v231);
			v233 = any(&v232);
			if v233 {
				v235 = ld_u64(((cx.fp as u64).wrapping_add(12824)) as *const u8, iota(0), 88);
				v236 = lda_u32(v67, v232);
				v238 = i6a6dd5b5b547730b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v232, a0, a1, sub_r(v236, splat(1u32 as u32)));
				v239 = lda_u32(v67, v232);
				v240 = ia594d4904cebeef4(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v232, v235, v238, v239);
				v241 = bsl_w(v232, v240, splat64((0i64 as i64) as u64));
				v244 = v241;
				break 'b14;
			} else {
				v244 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		{ let i = words2(iota(0)); stj_u64(v4, v244, |j| (((cx.fp as u64).wrapping_add(12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v247 = add64(v37, cat_w(a2, R([vdupq_n_u32(0); 2])));
		v248 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
		sta_u64(v247, v4, v248);
		v252 = add64(v37, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
		v253 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
		sta_u64(v252, v4, v253);
		v257 = add64(v37, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v258 = fla((cx.fp as u64).wrapping_add(12840), 88);
		v259 = ld_u64(((cx.fp as u64).wrapping_add(12840)) as *const u8, iota(0), 88);
		sta_u64(v257, v4, v259);
		v263 = add64(v37, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v264 = fla((cx.fp as u64).wrapping_add(12848), 88);
		v265 = ld_u64(((cx.fp as u64).wrapping_add(12848)) as *const u8, iota(0), 88);
		sta_u64(v263, v4, v265);
		v269 = add64(v37, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v270 = fla((cx.fp as u64).wrapping_add(12856), 88);
		v271 = ld_u64(((cx.fp as u64).wrapping_add(12856)) as *const u8, iota(0), 88);
		sta_u64(v269, v4, v271);
		v275 = add64(v37, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v276 = fla((cx.fp as u64).wrapping_add(12864), 88);
		v277 = ld_u64(((cx.fp as u64).wrapping_add(12864)) as *const u8, iota(0), 88);
		sta_u64(v275, v4, v277);
		v281 = add64(v37, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
		v282 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
		sta_u64(v281, v4, v282);
		v286 = add64(v37, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
		v287 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
		sta_u32(v286, v4, v287);
		v291 = add64(v37, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
		v292 = ld_u32(((cx.fp as u64).wrapping_add(12884)) as *const u8, iota(0), 88);
		sta_u32(v291, v4, v292);
		v296 = add64(v37, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2])));
		v297 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
		sta_u64(v296, v4, v297);
		v301 = add64(v37, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2])));
		v302 = ld_u64(((cx.fp as u64).wrapping_add(12824)) as *const u8, iota(0), 88);
		sta_u64(v301, v4, v302);
		v306 = add64(v37, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2])));
		v307 = ld_u64(((cx.fp as u64).wrapping_add(12832)) as *const u8, iota(0), 88);
		sta_u64(v306, v4, v307);
		v311 = add64(v37, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v312 = v83;
		v313 = bic_r(v4, v312);
		sta_u32(v311, v4, bsl_r(v313, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i6c6bd9704f13ad73(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = if415743d3b66e38d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = i5e0e163caeac7bf5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

