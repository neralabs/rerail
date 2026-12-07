//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `unheld_one`, called.
pub(super) unsafe extern "C" fn i4839326906d504eb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v104: R<4>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = i76c490512e11d849(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i267563597462cdb0(cx, fp.wrapping_add(9216), v24[0], v24[1], a0, a1, a2[0], a2[1], a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v58 = { let c0: R<2> = splat(0u32 as u32); i65ce8190af5c00ec(cx, fp.wrapping_add(9216), v52[0], v52[1], a3, v57[0], v57[1], c0[0], c0[1]) };
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v72 = lda_u32(add64(splat64(a3 as u64), add64(splat64(v66 as u64), mul64(splat64(4u64 as u64), cat_w(v57, R([vdupq_n_u32(0); 2]))))), v61);
									v74 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = i267563597462cdb0(cx, fp.wrapping_add(9216), v47[0], v47[1], a0, a1, a2[0], a2[1], v103);
											i92d80116e7af17f3(cx, fp.wrapping_add(9216), v47[0], v47[1], a6, a7, v103, v104[0], v104[1], v104[2], v104[3]);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v108.wrapping_add(4u64.wrapping_mul(((a7 as u64)))) as u64))) as u64)) as *mut i32).write_unaligned((-1i64 as i32));
							i06f7807fac549878(cx, fp.wrapping_add(10752), v47[0], v47[1], a6, a7, (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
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

/// `rr_of`, called.
pub(super) unsafe extern "C" fn i485632c8eb0e1d45(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v15: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	v1 = k;
	v11 = fla((fp as u64).wrapping_add(1792), 184);
	stj_u64(v1, add64(a0, a1), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 184)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 184);
	stj_u64(v1, add64(a2, a3), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 184)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 184);
	stj_u64(v1, a5, |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 184)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 184);
	stj_u64(v1, a6, |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 184)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 184);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 184)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 184);
	{ let c0: R<4> = add64(v11, splat64(40u64 as u64)); i044155c26c03d0cc(cx, fp.wrapping_add(13824), v1[0], v1[1], v25[0], v25[1], v25[2], v25[3], a4[0], a4[1], a4[2], a4[3], c0[0], c0[1], c0[2], c0[3]) };
	v28 = fla((fp as u64).wrapping_add(7680), 184);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 184);
	return ;
}

/// `semi_change_header_items`'s chunk of every lane.
pub(super) unsafe fn i487585e79b442c63(cx: Cx) {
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
	ie3c394b9773ed567(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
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

/// `wv_port`, called.
pub(super) unsafe extern "C" fn i4919f1ef33957372(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		v15 = ifcea34728cbd14c8(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a1, a2, a3[0], a3[1], a4, a5);
		v16 = a2.wrapping_add(324u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(0u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v25 = if74594e327578f6f(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, v24[0], v24[1], a4);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v30 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v26 as u32), a3), splat(2u32 as u32))));
		v33 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v30), 1);
		v35 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v33.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
		v36 = v35;
		v37 = and_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			v40 = iea143186463241a3(cx, fp.wrapping_add(3072), v37[0], v37[1], a0, a1, a2, a3[0], a3[1], a4);
			v42 = bsl_r(v37, ceq_r(v40, splat(4294967295u32 as u32)), v35);
			v45 = v42;
			break 'b3;
		} else {
			v45 = v35;
			break 'b3;
		}
	}
	'b6: {
		v46 = v45;
		v47 = and_r(v1, v46);
		v48 = any(&v47);
		if v48 {
			v50 = if106d533df51d3ab(cx, fp.wrapping_add(3072), v47[0], v47[1], a0, v25[0], v25[1]);
			v52 = bsl_r(v47, ceq_r(v50, R([vdupq_n_u32(0); 2])), v45);
			v55 = v52;
			break 'b6;
		} else {
			v55 = v45;
			break 'b6;
		}
	}
	'b9: {
		v56 = v55;
		v57 = and_r(v1, v56);
		v58 = any(&v57);
		if v58 {
			v60 = i7326e6ac7d05f1df(cx, fp.wrapping_add(3072), v57[0], v57[1], a0, v25[0], v25[1]);
			v62 = bsl_r(v57, ceq_r(v60, R([vdupq_n_u32(0); 2])), v55);
			v65 = v62;
			break 'b9;
		} else {
			v65 = v55;
			break 'b9;
		}
	}
	v66 = v65;
	v67 = bic_r(v1, v66);
	return orr_r(v15, bsl_r(v67, splat(0u32 as u32), splat(2147483648u32 as u32)));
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

/// `po_price_of`, called.
pub(super) unsafe extern "C" fn i495a3db1681efb5c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u64) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v16: R<2>;
	let mut v21: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v321: u64;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: R<4>;
	let mut v322: u64;
	let mut v114: R<4>;
	let mut v323: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v324: u64;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<4>;
	let mut v170: R<4>;
	let mut v171: bool;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v206: R<2>;
	let mut v209: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v325: u64;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v244: R<2>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v264: R<4>;
	let mut v277: R<2>;
	let mut v280: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<4>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	'b3: {
		v4 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v21 = 0u64;
		v29 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a1 as u64)) as *const u64).read_unaligned();
		v33 = fla((fp as u64).wrapping_add(11520), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11520)).wrapping_add(j as u64 * 48)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(11528), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
		v37 = fla((fp as u64).wrapping_add(11536), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
		v39 = fla((fp as u64).wrapping_add(11544), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 48)) as *mut u8);
		v41 = fla((fp as u64).wrapping_add(11552), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11552)).wrapping_add(j as u64 * 48)) as *mut u8);
		v43 = fla((fp as u64).wrapping_add(11560), 48);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(11564), 48);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
		v47 = ia842917d7c941eb1(cx, fp.wrapping_add(19456), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v48 = fla((fp as u64).wrapping_add(13312), 4);
		v49 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i5750f2fda983e0a6(cx, fp.wrapping_add(19456), v4[0], v4[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v48[0], v48[1], v48[2], v48[3]) };
		v50 = fla((fp as u64).wrapping_add(14080), 4);
		v321 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v52 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ie576482dd6490798(cx, fp.wrapping_add(19456), v4[0], v4[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v321) };
		v53 = v31.wrapping_add(1448u32);
		v55 = add_r(splat(v53 as u32), mul_r(splat(4u32 as u32), a2));
		v57 = add64(splat64(v29 as u64), cat_w(v55, R([vdupq_n_u32(0); 2])));
		v58 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v55), 1);
		v59 = ceq_r(v58, v49);
		v60 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v55), 1);
		v62 = cne_r(v52, splat(4294967295u32 as u32));
		v63 = bic_r(v4, v62);
		v66 = ceq_r(v60, orr_r(v49, bsl_r(v63, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v67 = v31.wrapping_add(936u32);
		v69 = add_r(splat(v67 as u32), mul_r(splat(8u32 as u32), a2));
		v72 = ldg_u64_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v69), 1);
		v73 = i2c72fd31bb0670ca(cx, fp.wrapping_add(19456), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v74 = ceq_r(v73, R([vdupq_n_u32(0); 2]));
		v75 = v74;
		v76 = and_r(v4, v75);
		v77 = any(&v76);
		if v77 {
			v79 = i20eb6c5bc6af9f07(cx, fp.wrapping_add(19456), v76[0], v76[1], a0, a1, a2[0], a2[1]);
			v80 = id352736a5760e888(cx, fp.wrapping_add(19456), v76[0], v76[1], v32, v79[0], v79[1], v79[2], v79[3]);
			v81 = bsl_r(v76, v80, v74);
			v84 = v81;
			break 'b3;
		} else {
			v84 = v74;
			break 'b3;
		}
	}
	'b6: {
		v85 = v84;
		v86 = and_r(v4, v85);
		v87 = any(&v86);
		if v87 {
			stj_u32(v86, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
			v90 = v59;
			v91 = and_r(v86, v90);
			v92 = bic_r(v86, v90);
			v94 = lt64(v72, splat64(65536u64 as u64));
			v95 = bic_r(v91, v94);
			stj_u64(v86, bsl_w(v92, splat64(65536u64 as u64), bsl_w(v95, splat64(65536u64 as u64), v72)), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
			stj_u32(v86, orr_r(bsl_r(v92, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
			v102 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
			stj_u64(v86, v102, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
			v104 = fla((fp as u64).wrapping_add(17920), 48);
			cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v86, 48);
			v109 = v86;
			break 'b6;
		} else {
			v109 = v16;
			break 'b6;
		}
	}
	v110 = bic_r(v4, v109);
	v111 = any(&v110);
	if v111 {
		'b11: {
			v113 = fla((fp as u64).wrapping_add(15360), 4);
			v322 = (fp as u64).wrapping_add(15360);
			v114 = fla((fp as u64).wrapping_add(15616), 4);
			v323 = (fp as u64).wrapping_add(15616);
			v115 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i633cb0d671b39f5a(cx, fp.wrapping_add(19456), v110[0], v110[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], v322, v323) };
			v116 = ceq_r(v115, splat(4294967295u32 as u32));
			v117 = v116;
			v118 = and_r(v110, v117);
			v119 = any(&v118);
			if v119 {
				v122 = i68a4d894e1ba92a8(cx, fp.wrapping_add(19456), v118[0], v118[1], a0, a1, a2[0], a2[1]);
				v123 = ia842917d7c941eb1(cx, fp.wrapping_add(19456), v118[0], v118[1], a0, a1, a2[0], a2[1]);
				v124 = i89c520f2b19b165a(cx, fp.wrapping_add(19456), v118[0], v118[1], v32, v122[0], v122[1], v122[2], v122[3], v123[0], v123[1]);
				v126 = bsl_r(v118, cne_r(v124, splat(4294967295u32 as u32)), v116);
				v129 = v126;
				break 'b11;
			} else {
				v129 = v116;
				break 'b11;
			}
		}
		v130 = v129;
		v131 = and_r(v110, v130);
		v132 = fla((fp as u64).wrapping_add(17920), 48);
		v133 = add64(splat64(a4 as u64), v132);
		cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v131, 48);
		v135 = orr_r(v109, v131);
		v136 = bic_r(v110, v135);
		v137 = any(&v136);
		if v137 {
			'b16: {
				v139 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v141 = cne_r(v139, splat(4294967295u32 as u32));
				v142 = and_r(v136, v141);
				v143 = bic_r(v136, v141);
				v144 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v145 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v146 = bsl_r(v143, v145, v144);
				v147 = fla((fp as u64).wrapping_add(13568), 4);
				v324 = (fp as u64).wrapping_add(13568);
				v148 = i1e3e3ceafd9b5f29(cx, fp.wrapping_add(19456), v136[0], v136[1], v47[0], v47[1], v49[0], v49[1], v324);
				stj_u32(v136, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
				v150 = i8b581b4e5b8bbbc5(cx, fp.wrapping_add(19456), v136[0], v136[1], a0, v146[0], v146[1], 0u64, 0u32);
				stj_u64(v136, v150, |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 48)) as *mut u8);
				v152 = and_r(v136, v62);
				v153 = bic_r(v136, v62);
				v154 = any(&v152);
				if v154 {
					v157 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v158 = cat_w(v157, R([vdupq_n_u32(0); 2]));
					v159 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v163 = orr_r(v148, shlv64(v158, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v159), R([vdupq_n_u32(0); 2]))), splat(63))));
					v164 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v165 = add_r(v164, splat(1u32 as u32));
					v167 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = add64(v33, splat64(32u64 as u64)); i6e2d8b9d85b9f511(cx, fp.wrapping_add(19456), v152[0], v152[1], c0[0], c0[1], c0[2], c0[3], v146[0], v146[1], v163[0], v163[1], v163[2], v163[3], v165[0], v165[1], c1[0], c1[1], c1[2], c1[3]) };
					v170 = v167;
					break 'b16;
				} else {
					v170 = splat64(v21 as u64);
					break 'b16;
				}
			}
			'b19: {
				v171 = any(&v153);
				if v171 {
					v173 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v175 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = add64(v33, splat64(32u64 as u64)); i6e2d8b9d85b9f511(cx, fp.wrapping_add(19456), v153[0], v153[1], c0[0], c0[1], c0[2], c0[3], v146[0], v146[1], v148[0], v148[1], v148[2], v148[3], v173[0], v173[1], c1[0], c1[1], c1[2], c1[3]) };
					v176 = bsl_w(v153, v175, v170);
					v179 = v176;
					break 'b19;
				} else {
					v179 = v170;
					break 'b19;
				}
			}
			'b24: {
				stj_u64(v136, v179, |j| (((fp as u64).wrapping_add(11520)).wrapping_add(j as u64 * 48)) as *mut u8);
				v181 = i2c72fd31bb0670ca(cx, fp.wrapping_add(19456), v136[0], v136[1], a0, a1, a2[0], a2[1]);
				v183 = ceq_r(v181, R([vdupq_n_u32(0); 2]));
				v184 = and_r(v136, v183);
				v185 = any(&v184);
				if v185 {
					'b25: {
						stj_u64(v184, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
						stj_u32(v184, splat(5u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
						v189 = v59;
						v190 = and_r(v184, v189);
						v191 = any(&v190);
						if v191 {
							v199 = lt64(v72, splat64(65536u64 as u64));
							v200 = bic_r(v190, v199);
							stj_u64(v190, bsl_w(v200, splat64(65536u64 as u64), v72), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
							stj_u32(v190, splat(7u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v206 = ld_u32(((fp as u64).wrapping_add(11560)) as *const u8, iota(0), 48);
					stj_u32(v184, orr_r(v206, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
					v209 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
					stj_u64(v184, v209, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
					cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v184, 48);
					v212 = orr_r(v135, v184);
					v194 = v212;
					break 'b24;
				} else {
					v194 = v135;
					break 'b24;
				}
			}
			v195 = bic_r(v136, v194);
			v196 = any(&v195);
			if v196 {
				'b32: {
					v214 = ld_u64(((fp as u64).wrapping_add(11544)) as *const u8, iota(0), 48);
					v215 = fla((fp as u64).wrapping_add(16384), 4);
					v325 = (fp as u64).wrapping_add(16384);
					v216 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i332f9917f0af26eb(cx, fp.wrapping_add(19456), v195[0], v195[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], v146[0], v146[1], v49[0], v49[1], v214[0], v214[1], v214[2], v214[3], v325) };
					v217 = v66;
					v218 = bic_r(v195, v217);
					stj_u64(v195, bsl_w(v218, v216, v72), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
					v221 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					stj_u32(v195, bsl_r(v218, v221, splat(7u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
					v224 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v226 = cne_r(v224, splat(0u32 as u32));
					v227 = and_r(v195, v226);
					v228 = any(&v227);
					if v228 {
						'b33: {
							v231 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
							v233 = lt64(splat64(65536u64 as u64), v231);
							v234 = and_r(v227, v233);
							v235 = any(&v234);
							if v235 {
								stj_u64(v234, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v244 = ld_u32(((fp as u64).wrapping_add(11560)) as *const u8, iota(0), 48);
						stj_u32(v227, orr_r(v244, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b38: {
					v238 = and_r(v195, v62);
					v239 = any(&v238);
					if v239 {
						v250 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
						v251 = fla((fp as u64).wrapping_add(17152), 4);
						v252 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i5750f2fda983e0a6(cx, fp.wrapping_add(19456), v238[0], v238[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v52[0], v52[1], v250[0], v250[1], v250[2], v250[3], v251[0], v251[1], v251[2], v251[3]) };
						v254 = add_r(splat(v53 as u32), mul_r(splat(4u32 as u32), v52));
						v257 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v238, v254), 1);
						v259 = ceq_r(v257, v252);
						v260 = and_r(v238, v259);
						v261 = any(&v260);
						if v261 {
							v277 = add_r(splat(v67 as u32), mul_r(splat(8u32 as u32), v52));
							v280 = ldg_u64_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v260, v277), 1);
							v282 = lt64(v280, splat64(65536u64 as u64));
							v283 = bic_r(v260, v282);
							v285 = bsl_w(v260, bsl_w(v283, splat64(65536u64 as u64), v280), splat64(65536u64 as u64));
							v264 = v285;
							break 'b38;
						} else {
							v264 = splat64(65536u64 as u64);
							break 'b38;
						}
					} else {
						v264 = splat64(65536u64 as u64);
						break 'b38;
					}
				}
				'b41: {
					v265 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
					v266 = ge64(splat64(4294967295u64 as u64), v265);
					v269 = and_r(v266, ge64(splat64(4294967295u64 as u64), v264));
					v270 = and_r(v195, v269);
					v272 = shr64(mul64(v265, v264), (16u64 as u32) % 64);
					v273 = bic_r(v195, v270);
					v274 = any(&v273);
					if v274 {
						v289 = ge64(v265, v264);
						v290 = bic_r(v273, v289);
						v291 = bsl_w(v290, v264, v265);
						v292 = bsl_w(v290, v265, v264);
						v294 = { let c0: R<4> = shr64(v291, (16u64 as u32) % 64); i361fa68a319969e2(cx, fp.wrapping_add(20992), v273[0], v273[1], c0[0], c0[1], c0[2], c0[3], v292[0], v292[1], v292[2], v292[3]) };
						v295 = bsl_w(v273, v294, v272);
						v298 = v295;
						break 'b41;
					} else {
						v298 = v272;
						break 'b41;
					}
				}
				'b44: {
					stj_u64(v195, v298, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
					v300 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v302 = cne_r(v300, splat(0u32 as u32));
					v303 = bic_r(v195, v302);
					v304 = any(&v303);
					if v304 {
						v306 = i758ebd490a7647e9(cx, fp.wrapping_add(19456), v303[0], v303[1], a0, a1, a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v216[0], v216[1], v216[2], v216[3]);
						v307 = bsl_w(v303, v306, splat64(18446744073709551615u64 as u64));
						v310 = v307;
						break 'b44;
					} else {
						v310 = splat64(18446744073709551615u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v312 = ne64(v310, splat64(18446744073709551615u64 as u64));
					v313 = and_r(v195, v312);
					v314 = any(&v313);
					if v314 {
						stj_u64(v313, v310, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b47;
					} else {
						break 'b47;
					}
				}
				cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v195, 48);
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

/// `chains_names_items_inner`, called.
pub(super) unsafe extern "C" fn i49e44c2188480fe3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `phase_encruns`, called.
pub(super) unsafe extern "C" fn i49f9ba6bd9bcedf9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v88: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v172: R<4>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v187: R<2>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = { let w0 = words2(a1); let w1 = words2(v27); let mut _o = [0u32; 8]; let mut _m = bits(&v1); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
		v29 = { let w0 = words2(a1); let w1 = words2(v27); let mut _o = [0u32; 8]; let mut _m = bits(&v1); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
		v30 = add64(a0, splat64(248u64 as u64));
		v31 = add64(a0, splat64(316u64 as u64));
		v32 = lda_u32(v31, v1);
		v33 = add_r(v32, v28);
		v34 = (l64(v30)[first(&v1) & 7] as u64);
		v36 = eq64(v30, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			v40 = (fp as u64).wrapping_add(12544);
			v41 = (fp as u64).wrapping_add(22528);
			{ let c0: R<2> = splat(0u32 as u32); let c1: R<2> = splat(0u32 as u32); i11c5e336e6b2c2d1(cx, fp.wrapping_add(17408), v1[0], v1[1], v30[0], v30[1], v30[2], v30[3], v33[0], v33[1], c0[0], c0[1], c1[0], c1[1], v40.wrapping_sub(v41)) };
			break 'b3;
		} else {
			v45 = (fp as u64).wrapping_add(12544);
			v46 = (fp as u64).wrapping_add(22528);
			i2fce9fb3a0781845(cx, fp.wrapping_add(17408), v1[0], v1[1], v34, v33[0], v33[1], 0u32, 0u32, v45.wrapping_sub(v46));
			break 'b3;
		}
	}
	'b6: {
		v51 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v52 = mul_r(splat(4u32 as u32), v28);
		v53 = add64(a0, splat64(312u64 as u64));
		v54 = lda_u32(v53, v1);
		v57 = add_r(v51, mul_r(v52, add_r(v54, splat(1u32 as u32))));
		v59 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v60 = mul_r(splat(8u32 as u32), v28);
		v61 = lda_u32(v53, v1);
		v63 = add_r(v59, mul_r(v60, v61));
		v65 = ceq_r(v29, splat(0u32 as u32));
		v66 = and_r(v1, v65);
		v67 = any(&v66);
		if v67 {
			v69 = lda_u64(v30, v66);
			v70 = lda_u64(v30, v66);
			v71 = lda_u32(v31, v66);
			v72 = add_r(v71, v28);
			v73 = fla((fp as u64).wrapping_add(17408), 104);
			cpy(at((fp as u64).wrapping_add(17408), iota(0), 104), l64(v30), &v66, 104);
			v75 = fla((fp as u64).wrapping_add(17448), 104);
			v76 = ld_u32(((fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v77 = fla((fp as u64).wrapping_add(17504), 104);
			v78 = ld_u32(((fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v88 = lda_u32_o(add64(v70, cat_w(add_r(add_r(v76, mul_r(add_r(mul_r(add_r(mul_r(v72, v78), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v66);
			v92 = add64(v69, cat_w(add_r(v57, mul_r(splat(4u32 as u32), v88)), R([vdupq_n_u32(0); 2])));
			v93 = lda_u32(v53, v66);
			sta_u32_o(v92, v66, v93);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v97 = mul_r(v29, splat(128u32 as u32));
	v98 = lda_u32(v53, v1);
	v99 = add_r(v97, splat(128u32 as u32));
	v101 = clt_r(v98, v99);
	v102 = bic_r(v1, v101);
	v103 = bsl_r(v102, v99, v98);
	v105 = cge_r(v97, v103);
	v106 = and_r(v1, v105);
	v107 = bic_r(v1, v106);
	v108 = any(&v107);
	if v108 {
		'b11: {
			v110 = lda_u64(v30, v107);
			v111 = lda_u32(v31, v107);
			v112 = add_r(v111, v28);
			v113 = fla((fp as u64).wrapping_add(17408), 104);
			cpy(at((fp as u64).wrapping_add(17408), iota(0), 104), l64(v30), &v107, 104);
			v115 = fla((fp as u64).wrapping_add(17444), 104);
			v116 = ld_u32(((fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v117 = fla((fp as u64).wrapping_add(17496), 104);
			v118 = ld_u32(((fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v128 = lda_u32_o(add64(v110, cat_w(add_r(add_r(v116, mul_r(add_r(mul_r(add_r(mul_r(v112, v118), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
			v130 = cgt_r(v97, splat(0u32 as u32));
			v131 = and_r(v107, v130);
			v132 = bic_r(v107, v130);
			v133 = any(&v131);
			if v133 {
				v136 = fla((fp as u64).wrapping_add(12544), 32);
				v138 = { let c0: R<2> = sub_r(v97, splat(1u32 as u32)); idad67682b2b21ec5(cx, fp.wrapping_add(17408), v131[0], v131[1], a0[0], a0[1], a0[2], a0[3], v136[0], v136[1], v136[2], v136[3], c0[0], c0[1]) };
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v132, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v107, v97, v142, v128);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v103);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = fla((fp as u64).wrapping_add(12544), 32);
						v157 = idad67682b2b21ec5(cx, fp.wrapping_add(17408), v152[0], v152[1], a0[0], a0[1], a0[2], a0[3], v156[0], v156[1], v156[2], v156[3], v145[0], v145[1]);
						v158 = ceq_r(v145, splat(0u32 as u32));
						v161 = orr_r(v158, ne64(v157, v146));
						v162 = and_r(v152, v161);
						v163 = any(&v162);
						if v163 {
							v166 = lda_u64(v30, v162);
							sta_u32(add64(v166, cat_w(add_r(v57, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v162, v145);
							v172 = lda_u64(v30, v162);
							sta_u64(add64(v172, cat_w(add_r(v63, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v162, v157);
							v179 = bsl_r(v162, add_r(v147, splat(1u32 as u32)), v147);
							v182 = v179;
							break 'b19;
						} else {
							v182 = v147;
							break 'b19;
						}
					}
					v183 = bsl_w(v152, v157, v146);
					v184 = bic_r(v152, v106);
					v185 = any(&v184);
					if v185 {
						v187 = add_r(v145, splat(1u32 as u32));
						(v144, v145, v146, v147) = (v184, v187, v183, v182);
						continue 'l12;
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

/// `wave_head_settle_items_inner`, called.
pub(super) unsafe extern "C" fn i4a47cd069478d679(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8de33ad058794304(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v109[0], v109[1], v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `desc_row`, called.
pub(super) unsafe extern "C" fn i4a68305c56d001ea(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `wave_head_write`'s chunk of every lane.
pub(super) unsafe fn i4a7237393b9bddb9(cx: Cx) {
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
	i71f3710654d87ec8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `text_ascii`, called.
pub(super) unsafe extern "C" fn i4ad84561e156a3b6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v54: R<2>;
	'b4: {
		v0 = k;
		v9 = cge_r(a1, a2);
		v10 = and_r(v0, v9);
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = sub_r(a2, a1);
			v16 = clt_r(splat(a3 as u32), v14);
			v17 = bic_r(v11, v16);
			v19 = add_r(a1, bsl_r(v17, v14, splat(a3 as u32)));
			(v24, v25, v26, v27) = (v11, a1, a1, v10);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, v19);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v43 = lda_u8(add64(a0, cat_w(v25, R([vdupq_n_u32(0); 2]))), v37);
							v46 = cge_r(v43, splat(128u32 as u32));
							v47 = and_r(v37, v46);
							v48 = bsl_r(v47, splat(4294967295u32 as u32), v26);
							v49 = orr_r(v27, v47);
							v50 = bic_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = add_r(v25, splat(1u32 as u32));
								(v24, v25, v26, v27) = (v50, v54, v48, v49);
								continue 'l3;
							} else {
								(v30, v31) = (v49, v48);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v11, v30);
				v33 = bsl_r(v32, v19, v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = a1;
			break 'b4;
		}
	}
	return v22;
}

/// `clif_bloom_may`, called.
pub(super) unsafe extern "C" fn i4b14775c09669bb2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v47 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = ic8942f42a3753fd5(cx, fp.wrapping_add(7680), v24[0], v24[1], a0, a1[0], a1[1], a2[0], a2[1], a2[2], a2[3]);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `k0_pass_stmts`'s chunk of every lane.
pub(super) unsafe fn i4b1f62892e6dc73b(cx: Cx) {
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
	i64895f61e7f63c4c(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `clif_f17_end`, called.
pub(super) unsafe extern "C" fn i4b4a4551efd31326(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v0 = k;
	v8 = if28607b2cf76a841(cx, fp.wrapping_add(3584), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
	v12 = add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64));
	v13 = lda_u32(v12, v0);
	v15 = clt_r(v8, v13);
	v16 = bic_r(v0, v15);
	v17 = bsl_r(v16, v13, v8);
	v18 = i1ec4bc79caf97098(cx, fp.wrapping_add(2048), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
	v20 = clt_r(v18, v17);
	v21 = bic_r(v0, v20);
	v22 = bsl_r(v21, v18, v17);
	v23 = lda_u32(v12, v0);
	v25 = clt_r(v22, v23);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, v23, v22);
}

/// `merge_xpasses_inner`, called.
pub(super) unsafe extern "C" fn i4b5b032333e4171b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<4>;
	let mut v60: u64;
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
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v180: R<4>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: u32;
	let mut v190: bool;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v202: R<4>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(82944);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(66048), v5[0], v5[1], v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v5) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(66048), v5[0], v5[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(66048), v5[0], v5[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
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
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v5, v103);
			v105 = bic_r(v5, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(86016);
					i767a4e028e321af8(cx, fp.wrapping_add(66048), v105[0], v105[1], v55, v70, v73, false, v109.wrapping_sub(v110));
					v114 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = v70.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = ifb64803d849ff25c(cx, fp.wrapping_add(66048), v105[0], v105[1], v55, v116);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(69120);
					i7489e3539928ab5c(cx, fp.wrapping_add(66048), v105[0], v105[1], v117, v114[0], v114[1], v119.wrapping_sub(v120));
					v124 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v126 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v128 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v129 = (((v115 as u64)) as *const u32).read_unaligned();
					v130 = ifb64803d849ff25c(cx, fp.wrapping_add(66048), v105[0], v105[1], v55, v129);
					v132 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v133 = ifb64803d849ff25c(cx, fp.wrapping_add(66048), v105[0], v105[1], v55, v132);
					v134 = fla((fp as u64).wrapping_add(66048), 64);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v136 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v138 = lda_u32_o(add64(v136, splat64(4u64 as u64)), v105);
					v139 = fla((fp as u64).wrapping_add(38144), 104);
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79872);
					{ let c0: R<4> = splat64(v133 as u64); if90de104be2fec94(cx, fp.wrapping_add(66048), v105[0], v105[1], c0[0], c0[1], c0[2], c0[3], v108[0], v108[1], v108[2], v108[3], v138[0], v138[1], v140.wrapping_sub(v141)) };
					v145 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v147 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v151 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v153 = lda_u32_o(add64(v151, splat64(0u64 as u64)), v105);
					v155 = lda_u32_o(add64(v124, splat64(24u64 as u64)), v105);
					v157 = clt_r(v155, v153);
					v158 = bic_r(v105, v157);
					v159 = bsl_r(v158, splat(0u32 as u32), v153);
					v161 = clt_r(v96, v159);
					v162 = and_r(v105, v161);
					v163 = bic_r(v105, v161);
					v164 = any(&v162);
					if v164 {
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v168 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v169 = fla((fp as u64).wrapping_add(66072), 64);
						v170 = ld_u32(((fp as u64).wrapping_add(66072)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(66092), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(66092)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(68608), 16);
						stj_u64(v162, v168, |j| (((fp as u64).wrapping_add(68608).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v170, |j| (((fp as u64).wrapping_add(68608).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v172, |j| (((fp as u64).wrapping_add(68608).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v180 = fla((fp as u64).wrapping_add(45056), 16);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(68608), &v162, 16);
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v183 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v185 = lda_u32_o(add64(v183, splat64(0u64 as u64)), v162);
						v186 = (((fp as u64).wrapping_add(33792).wrapping_add(16u64).wrapping_add(first(&v162) as u64 * 64)) as *const u32).read_unaligned();
						i00945e56fc99d5e5(cx, fp.wrapping_add(66048), v162[0], v162[1], v180[0], v180[1], v180[2], v180[3], v124[0], v124[1], v124[2], v124[3], 24u32, v124[0], v124[1], v124[2], v124[3], v186, v128[0], v128[1], v185[0], v185[1], v96[0], v96[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v163);
				if v190 {
					v192 = fla((fp as u64).wrapping_add(54784), 288);
					v193 = (fp as u64).wrapping_add(54784);
					v194 = (fp as u64).wrapping_add(91136);
					{ let c0: R<4> = splat64(v130 as u64); ib624155ff5af1793(cx, fp.wrapping_add(66048), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v193.wrapping_sub(v194)) };
					v197 = fla((fp as u64).wrapping_add(45568), 288);
					v198 = (fp as u64).wrapping_add(45568);
					v199 = (fp as u64).wrapping_add(88064);
					{ let c0: R<4> = splat64(v130 as u64); iea53e4a807205d10(cx, fp.wrapping_add(66048), v163[0], v163[1], v139[0], v139[1], v139[2], v139[3], v192[0], v192[1], v192[2], v192[3], c0[0], c0[1], c0[2], c0[3], v198.wrapping_sub(v199)) };
					v202 = fla((fp as u64).wrapping_add(64000), 20);
					v203 = (fp as u64).wrapping_add(64000);
					v204 = (fp as u64).wrapping_add(75776);
					i7d9e44ef9245ee9c(cx, fp.wrapping_add(66048), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], v203.wrapping_sub(v204));
					v207 = ld_u32(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 20);
					v208 = fla((fp as u64).wrapping_add(64768), 20);
					v209 = (fp as u64).wrapping_add(64768);
					i7d9e44ef9245ee9c(cx, fp.wrapping_add(66048), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], v209.wrapping_sub(v204));
					v213 = ld_u32(((fp as u64).wrapping_add(64768).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v214 = add_r(v207, v213);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v163, 64);
					v216 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v218 = lda_u32_o(add64(v216, splat64(4u64 as u64)), v163);
					v219 = mul_r(v214, v218);
					{ let c0: R<2> = sub_r(v96, v159); if234cdba211d1195(cx, fp.wrapping_add(66048), v163[0], v163[1], v197[0], v197[1], v197[2], v197[3], v124[0], v124[1], v124[2], v124[3], 32u32, v145[0], v145[1], v145[2], v145[3], v147[0], v147[1], v149[0], v149[1], v219[0], v219[1], c0[0], c0[1]) };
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

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i4b7bd2b7aa34db15(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<4>;
	v0 = k;
	v5 = i7018c5d93e69c7e9(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1[0], a1[1], a2[0], a2[1]);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	ifb83bfaadca1cf06(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, v5[0], v5[1], v7.wrapping_sub(v8));
	v11 = { let c0: R<2> = splat(a3 as u32); ief75dd37d7f8eca2(cx, fp.wrapping_add(9728), v0[0], v0[1], v6[0], v6[1], v6[2], v6[3], a2[0], a2[1], c0[0], c0[1]) };
	return v11;
}

/// `merge_sort_items_inner`, called.
pub(super) unsafe extern "C" fn i4b9708af3a156e81(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i2bf90c6583253cde(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe extern "C" fn i4ba71533935a250c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = if5a479f45ff6f6ce(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `clif_f17_size`, called.
pub(super) unsafe extern "C" fn i4baefe12c95a6b24(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v19: u32;
	let mut v16: u32;
	'b3: {
		v1 = k;
		v9 = i756ab22554008e31(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3);
		v10 = (v9 as u32);
		if ((v10 == 4294967295u32)) {
			v19 = 1u32;
			break 'b3;
		} else {
			v16 = i73fbbfa509459c92(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, ((v9.wrapping_shr(32u64 as u32) as u32)), v10, 0u32, 1u32, a3);
			if ((v16 < 1u32)) {
				v19 = 1u32;
				break 'b3;
			} else {
				v19 = v16;
				break 'b3;
			}
		}
	}
	return v19;
}

