//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04f471b8b5fda10e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v9: R<1>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v46: R<1>;
	let mut v47: i64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v72: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: u64;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: u64;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v215: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v134: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v163: bool;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v166: i64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v205: u32;
	let mut v180: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u8;
	let mut v177: u64;
	let mut v178: u32;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = i020a3a000bdafbcf(cx, fp.wrapping_add(4096), v9, 0u64, 0u32, a1);
		v37 = lo::<1, 2>(shr64(v35, (56u64 as u32) % 64));
		v39 = orr_r(shl64(v35, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v41, v42, v43) = (v9, v39, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v44 = any(&v41);
				if v44 {
					v59 = eq64(and_r(v42, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v60 = and_r(v41, v59);
					v61 = any(&v60);
					if v61 {
						v65 = bsl_w(v60, shl64(v42, (1u64 as u32) % 64), v42);
						v67 = bsl_r(v60, add_r(v43, splat(1u32 as u32)), v43);
						(v41, v42, v43) = (v60, v65, v67);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v46 = add_r(v43, splat(1u32 as u32));
			v47 = (v30 as i64);
			i3e50a8bdaef9376f(cx, fp.wrapping_add(3072), v9, a0, v35, v47.wrapping_neg());
			v50 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v50.wrapping_sub(v30));
			v53 = a0.wrapping_add(8u64);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			if ((v54 == 2u64)) {
				i0a1716ed93e27892(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
				return ;
			} else {
				v72 = (((v53 as u64)) as *const u64).read_unaligned();
				if ((v72 == 1u64)) {
					if8deaf4cbd450097(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
					return ;
				} else {
					v77 = (((v53 as u64)) as *const u64).read_unaligned();
					if ((v77 == 0u64)) {
						v80 = i9667add560755ad2(cx, fp.wrapping_add(3072), v9, a0, a1, v47);
						v82 = ne64(v80, splat64((0i64 as i64) as u64));
						v83 = and_r(v9, v82);
						v84 = bic_r(v9, v83);
						v85 = any(&v84);
						if v85 {
							'b25: {
								if v85 {
									v125 = 0u32;
									'l24: loop {
										v126 = a0.wrapping_add(80u64);
										(((v126.wrapping_add(((v125 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v85 {
											v134 = v125.wrapping_add(1u32);
											if v85 {
												if ((v134 < 256u32)) {
													v125 = v134;
													continue 'l24;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
								} else {
									break 'b25;
								}
							}
							if v85 {
								v152 = a0.wrapping_add(16u64);
								v153 = (((v152 as u64)) as *const u64).read_unaligned();
								if ((0u64 < v153)) {
									(v142, v143) = (v84, 0u32);
									'l36: loop {
										'b39: {
											v144 = a0.wrapping_add(1360u64);
											v147 = v144.wrapping_add((((v143 as u64)).wrapping_mul(16u64)));
											v149 = (((base_on(&v142, (v147.wrapping_add(8u64) as u64)) as u64)) as *const i64).read_unaligned();
											if ((v149 <= (0i64 as i64))) {
												break 'b39;
											} else {
												v163 = any(&v142);
												if v163 {
													'b50: {
														v166 = (((v147.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v168 = i30816d1a9bd44cf2(cx, fp.wrapping_add(4096), v142, 0u64, 0u32, ((v166 as u64)));
														v170 = (v168.wrapping_shr(56u64 as u32) as u32);
														v172 = (v168.wrapping_shl(8u64 as u32) | 128u64);
														if v163 {
															if ((((v172 & 9223372036854775808u64)) == 0u64)) {
																(v175, v176) = (v172, 0u32);
																'l53: loop {
																	v177 = v175.wrapping_shl(1u64 as u32);
																	v178 = v176.wrapping_add(1u32);
																	if v163 {
																		if ((((v177 & 9223372036854775808u64)) == 0u64)) {
																			(v175, v176) = (v177, v178);
																			continue 'l53;
																		} else {
																			v180 = v178;
																			break 'b50;
																		}
																	} else {
																		v180 = v178;
																		break 'b50;
																	}
																}
															} else {
																v180 = 0u32;
																break 'b50;
															}
														} else {
															v180 = 0u32;
															break 'b50;
														}
													}
													v181 = v180.wrapping_add(1u32);
													v182 = a0.wrapping_add(80u64);
													v184 = v182.wrapping_add(((v170 as u64)));
													v185 = (((v184 as u64)) as *const u8).read_unaligned();
													if ((v181 > ((v185 as u32)))) {
														(((v184 as u64)) as *mut u8).write_unaligned(((v181 as u8)));
														break 'b39;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
										}
										v159 = bic_r(v142, v83);
										v160 = any(&v159);
										if v160 {
											v205 = v143.wrapping_add(1u32);
											if v160 {
												v208 = (v205 as u64);
												v209 = (((v152 as u64)) as *const u64).read_unaligned();
												if ((v208 < v209)) {
													(v142, v143) = (v159, v205);
													continue 'l36;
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
					} else {
						v87 = mul_r(v37, splat(32u32 as u32));
						v89 = clt_r(v46, splat(32u32 as u32));
						v90 = bic_r(v9, v89);
						v91 = bsl_r(v90, splat(32u32 as u32), v46);
						v93 = sub_r(add_r(v87, v91), splat(1u32 as u32));
						v94 = a0.wrapping_add(51536u64);
						v97 = add64(splat64(v94 as u64), mul64(cat_w(v93, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v98 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v9.0[r]) }]);
						v99 = (v30 as u32);
						v101 = cgt_r(v98, splat(v99 as u32));
						v102 = and_r(v9, v101);
						v103 = bic_r(v9, v101);
						v104 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v102.0[r]) }]);
						{ let i = words1(v93); stj_u32(v9, bsl_r(v103, splat(0u32 as u32), sub_r(v104, splat(v99 as u32))), |j| ((0u64.wrapping_add((v94 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v108 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v9.0[r]) }]);
						v109 = ceq_r(v108, splat(0u32 as u32));
						v110 = v109;
						v111 = and_r(v9, v110);
						v112 = a0.wrapping_add(80u64);
						v114 = add64(splat64(v112 as u64), cat_w(v37, R([vdupq_n_u32(0); 1])));
						v115 = ld_u8(base_on(&v111, 0u64.wrapping_add((v112 as u64))), ix_on(v111, v37), 1);
						v119 = and_r(v109, cge_r(v91, v115));
						v120 = and_r(v9, v119);
						v121 = any(&v120);
						if v121 {
							v215 = ic009bfc4a651411c(cx, fp.wrapping_add(3072), v120, a0, v37);
							{ let i = words1(v37); stj_u8(v120, v215, |j| ((0u64.wrapping_add((v112 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i051329c37ef4bd9e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ic903e6877b7b953b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0528760188488a08(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v24 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v24 as u64) as *mut u8, 176);
	v26 = v24.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v26 as u64) as *mut u8, 56);
	v28 = fla((fp as u64).wrapping_add(18944), 280);
	v29 = add64(splat64(a11 as u64), v28);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 280), [(v24.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 280), [(v26 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i056d08dfd9d42bc1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v127: u64;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v122: R<1>;
	v1 = k;
	v24 = (l64(a0)[first(&v1) & 7] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(36u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla((fp as u64).wrapping_add(3328), 4);
					zrow((fp as u64).wrapping_add(3328), &v42, 36);
					{ let v = splat(3u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v50 = fla((fp as u64).wrapping_add(3456), 4);
					{ let v = splat(6u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v52 = fla((fp as u64).wrapping_add(3584), 4);
					{ let v = splat(6u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v54 = fla((fp as u64).wrapping_add(3712), 4);
					{ let v = splat(3u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v56 = fla((fp as u64).wrapping_add(3840), 4);
					{ let v = splat(3u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v58 = fla((fp as u64).wrapping_add(3968), 4);
					{ let v = splat(3u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v60 = fla((fp as u64).wrapping_add(4096), 4);
					{ let v = splat(2u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v62 = fla((fp as u64).wrapping_add(4224), 4);
					{ let v = splat(2u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v64 = fla((fp as u64).wrapping_add(4352), 4);
					{ let v = splat(6u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v127 = v36.wrapping_shl(5u64 as u32);
					v67 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v127 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v68 = add64(a0, splat64(72u64 as u64));
					v70 = add64(v68, splat64(v35.wrapping_mul(8u64) as u64));
					v71 = lda_u64(v70, v42);
					v72 = lda_u32(v37, v42);
					i85863e8d580394d4(cx, fp.wrapping_add(3072), v42, v71, v72, splat(0u32 as u32), a2);
					v74 = lda_u64(v70, v42);
					v75 = lda_u32(v37, v42);
					i85863e8d580394d4(cx, fp.wrapping_add(3072), v42, v74, v75, splat(1u32 as u32), a3);
					v78 = cgt_r(v67, splat(2u32 as u32));
					v79 = and_r(v42, v78);
					v80 = any(&v79);
					if v80 {
						v88 = lda_u64(v70, v79);
						v89 = lda_u32(v37, v79);
						i85863e8d580394d4(cx, fp.wrapping_add(3072), v79, v88, v89, splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v94 = cgt_r(v67, splat(3u32 as u32));
					v95 = and_r(v42, v94);
					v96 = any(&v95);
					if v96 {
						v98 = lda_u64(v70, v95);
						v99 = lda_u32(v37, v95);
						i85863e8d580394d4(cx, fp.wrapping_add(3072), v95, v98, v99, splat(3u32 as u32), a5);
						v101 = lda_u64(v70, v95);
						v102 = lda_u32(v37, v95);
						i85863e8d580394d4(cx, fp.wrapping_add(3072), v95, v101, v102, splat(4u32 as u32), a6);
						v104 = lda_u64(v70, v95);
						v105 = lda_u32(v37, v95);
						i85863e8d580394d4(cx, fp.wrapping_add(3072), v95, v104, v105, splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v109 = lda_u64(v70, v42);
				v110 = lda_u32(v37, v42);
				v112 = lda_u32(add64(a0, splat64(148u64 as u64)), v42);
				v114 = lda_u64_o(add64(v109, splat64(600u64 as u64)), v42);
				sta_u32_o(add64(v109, add64(v114, cat_w(mul_r(splat(4u32 as u32), v110), R([vdupq_n_u32(0); 1])))), v42, v112);
				id975a4156e7c67d8(cx, fp.wrapping_add(4608), v42, v109, v110, v112);
				v122 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v122, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v83 = add64(a0, splat64(v36 as u64));
		v84 = lda_u32(v83, v1);
		sta_u32(v83, v1, add_r(v84, splat(1u32 as u32)));
		return ;
	} else {
		i5efd22c8d47d109c(cx, fp.wrapping_add(0), v1, v24, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `enc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05b3574c0e725b62(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: u64) {
	let mut v1: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: u64;
	let mut v27: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	'b3: {
		v1 = k;
		v13 = fla((fp as u64).wrapping_add(12544), 360);
		v14 = fla((fp as u64).wrapping_add(24064), 248);
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a2)[first(&v1) & 7] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = (fp as u64).wrapping_add(24064);
			v27 = (fp as u64).wrapping_add(61440);
			i7d5b4ade7d81064a(cx, fp.wrapping_add(44032), v1, a0, a2, v26.wrapping_sub(v27));
			break 'b3;
		} else {
			v31 = (fp as u64).wrapping_add(24064);
			v32 = (fp as u64).wrapping_add(61440);
			i1da6139342e859b2(cx, fp.wrapping_add(44032), v1, v15, v19, v31.wrapping_sub(v32));
			break 'b3;
		}
	}
	cpy(at((fp as u64).wrapping_add(12544), iota(0), 360), at((fp as u64).wrapping_add(24064), iota(0), 248), &v1, 248);
	v37 = add64(v13, splat64(248u64 as u64));
	cpy(at((fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), l64(a3), &v1, 104);
	v39 = lda_u64_o(a1, v1);
	v41 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v43 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v45 = lda_u32_o(add64(v39, splat64(36u64 as u64)), v1);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v1, v47);
	v49 = bsl_r(v48, v41, v43);
	v50 = fla((fp as u64).wrapping_add(32256), 360);
	v51 = add64(splat64(a4 as u64), v50);
	v52 = add64(v51, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(32256).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 360), at((fp as u64).wrapping_add(12544).wrapping_add(0u64), iota(0), 360), &v1, 248);
	cpy(at((fp as u64).wrapping_add(32256).wrapping_add((a4 as u64)).wrapping_add(248u64), iota(0), 360), at((fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), &v1, 104);
	stj_u32(v1, v49, |j| (((fp as u64).wrapping_add(32256).wrapping_add((a4 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 360)) as *mut u8);
	return ;
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0609a57b301bae53(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v69: bool;
	let mut v34: u64;
	let mut v35: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v87: R<1>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v237: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v239: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: bool;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v57: u32;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v241: u64;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v243: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: bool;
	let mut v199: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v205: R<1>;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v231: u32;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (0u32 < a1);
		if v20 {
			v22 = 0u32;
			'l3: loop {
				'b9: {
					v23 = (v22 as u64);
					v25 = add64(a0, splat64(v23.wrapping_mul(80u64) as u64));
					v26 = (l64(v25)[first(&v3) & 7] as u64);
					v28 = eq64(v25, splat64(v26 as u64));
					v29 = bic_r(v3, v28);
					v30 = any(&v29);
					if v30 {
						v34 = (fp as u64).wrapping_add(18944);
						v35 = (fp as u64).wrapping_add(24064);
						i933048cf55800e46(cx, fp.wrapping_add(20480), v3, v25, a2, v34.wrapping_sub(v35));
						break 'b9;
					} else {
						v39 = (fp as u64).wrapping_add(18944);
						v40 = (fp as u64).wrapping_add(24064);
						i3fa92ef02478ddaf(cx, fp.wrapping_add(20480), v3, v26, a2, v39.wrapping_sub(v40));
						break 'b9;
					}
				}
				v44 = fla((fp as u64).wrapping_add(1536), 4);
				v45 = v23.wrapping_mul(4u64);
				v237 = v45.wrapping_shl(5u64 as u32);
				v46 = add64(v44, splat64(v237 as u64));
				v47 = fla((fp as u64).wrapping_add(18944), 8);
				v48 = ld_u32(((fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
				{ let v = v48; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v237 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v237 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v50 = fla((fp as u64).wrapping_add(9984), 4);
				v239 = v45.wrapping_shl(5u64 as u32);
				v51 = add64(v50, splat64(v239 as u64));
				v52 = fla((fp as u64).wrapping_add(18948), 8);
				v53 = ld_u32(((fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
				{ let v = v53; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v239 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v239 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v55 = any(&v3);
				if v55 {
					v57 = v22.wrapping_add(1u32);
					if v55 {
						if ((v57 < a1)) {
							v22 = v57;
							continue 'l3;
						} else {
							(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
							break 'b4;
						}
					} else {
						(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
						break 'b4;
					}
				} else {
					(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
					break 'b4;
				}
			}
		} else {
			(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			v69 = any(&v65);
			if v69 {
				if v20 {
					(v71, v72, v73) = (v65, 0u32, splat(4294967295u32 as u32));
					'l15: loop {
						'b29: {
							v74 = fla((fp as u64).wrapping_add(1536), 4);
							v75 = (v72 as u64);
							v76 = v75.wrapping_mul(4u64);
							v241 = v76.wrapping_shl(5u64 as u32);
							v77 = add64(v74, splat64(v241 as u64));
							v78 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v79 = fla((fp as u64).wrapping_add(9984), 4);
							v243 = v76.wrapping_shl(5u64 as u32);
							v81 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v243 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v82 = clt_r(v78, v81);
							v83 = v82;
							v84 = and_r(v71, v83);
							v85 = any(&v84);
							if v85 {
								'b35: {
									v101 = ceq_r(v73, splat(4294967295u32 as u32));
									v102 = v101;
									v103 = bic_r(v84, v102);
									v104 = any(&v103);
									if v104 {
										v115 = add64(a0, splat64(v75.wrapping_mul(80u64) as u64));
										v116 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
										v117 = cat_w(v73, R([vdupq_n_u32(0); 1]));
										v119 = add64(a0, mul64(v117, splat64(80u64 as u64)));
										v120 = mul64(v117, splat64(4u64 as u64));
										v122 = lda_u32(add64(v74, shl64(v120, (5u64 as u32) % 64)), v103);
										v123 = i093b2413139184fe(cx, fp.wrapping_add(20480), v103, v115, v116, v119, v122);
										v124 = bsl_r(v103, v123, v101);
										v127 = v124;
										break 'b35;
									} else {
										v127 = v101;
										break 'b35;
									}
								}
								v128 = bsl_r(v84, v127, v82);
								v107 = v128;
								break 'b29;
							} else {
								v107 = v82;
								break 'b29;
							}
						}
						v108 = v107;
						v109 = and_r(v71, v108);
						v110 = bsl_r(v109, splat(v72 as u32), v73);
						v111 = bic_r(v71, v66);
						v112 = any(&v111);
						if v112 {
							v130 = v72.wrapping_add(1u32);
							if v112 {
								if ((v130 < a1)) {
									(v71, v72, v73) = (v111, v130, v110);
									continue 'l15;
								} else {
									v87 = v110;
									break 'b12;
								}
							} else {
								v87 = v110;
								break 'b12;
							}
						} else {
							v87 = v110;
							break 'b12;
						}
					}
				} else {
					v87 = splat(4294967295u32 as u32);
					break 'b12;
				}
			} else {
				v87 = splat(4294967295u32 as u32);
				break 'b12;
			}
		}
		'b24: {
			v88 = bic_r(v65, v66);
			v90 = ceq_r(v87, splat(4294967295u32 as u32));
			v91 = and_r(v88, v90);
			v92 = bsl_r(v91, v67, v68);
			v93 = orr_r(v66, v91);
			v94 = bic_r(v88, v93);
			v95 = any(&v94);
			if v95 {
				'b32: {
					v138 = fla((fp as u64).wrapping_add(1536), 4);
					v139 = cat_w(v87, R([vdupq_n_u32(0); 1]));
					v140 = mul64(v139, splat64(4u64 as u64));
					v141 = add64(v138, shl64(v140, (5u64 as u32) % 64));
					v142 = lda_u32(v141, v94);
					{ let v = add_r(v142, splat(1u32 as u32)); sta_u32(v141, v94, v); }
					v146 = add64(a0, mul64(v139, splat64(80u64 as u64)));
					v148 = cne_r(lda_u8(add64(v146, splat64(64u64 as u64)), v94), R([vdupq_n_u32(0); 1]));
					v149 = v148;
					v150 = and_r(v94, v149);
					v151 = any(&v150);
					if v151 {
						'b38: {
							v158 = fla((fp as u64).wrapping_add(20480), 80);
							cpy(at((fp as u64).wrapping_add(20480), iota(0), 80), l64(v146), &v150, 80);
							v160 = fla((fp as u64).wrapping_add(20540), 80);
							v161 = ld_u32(((fp as u64).wrapping_add(20540)) as *const u8, iota(0), 80);
							v163 = ceq_r(v161, splat(4294967295u32 as u32));
							v164 = bic_r(v150, v163);
							v165 = any(&v164);
							if v165 {
								v175 = ld_u32(((fp as u64).wrapping_add(20540)) as *const u8, iota(0), 80);
								v176 = i2c82e3d3c14eba47(cx, fp.wrapping_add(24064), v164, v158, v142, v175);
								v177 = bsl_w(v164, v176, splat64((0i64 as i64) as u64));
								v180 = v177;
								break 'b38;
							} else {
								v180 = splat64((0i64 as i64) as u64);
								break 'b38;
							}
						}
						v182 = bsl_r(v150, ne64(v180, a2), v148);
						v168 = v182;
						break 'b32;
					} else {
						v168 = v148;
						break 'b32;
					}
				}
				v169 = v168;
				v170 = and_r(v94, v169);
				v171 = bic_r(v94, v170);
				v172 = bic_r(v171, v93);
				v173 = any(&v172);
				if v173 {
					v184 = iefc09c4794f976cb(cx, fp.wrapping_add(20480), v172, a0, v87, a2, v142);
					v185 = v184;
					v186 = and_r(v172, v185);
					v187 = orr_r(v170, v186);
					v188 = bic_r(v172, v187);
					v189 = bic_r(v188, v93);
					v190 = any(&v189);
					if v190 {
						'b50: {
							if ((a3 != 0u64)) {
								(v201, v202) = (v189, 0u32);
								'l49: loop {
									'b55: {
										v203 = any(&v201);
										if v203 {
											v217 = lda_u32(add64(v146, splat64(56u64 as u64)), v201);
											v219 = clt_r(splat(v202 as u32), v217);
											v220 = and_r(v201, v219);
											v221 = any(&v220);
											if v221 {
												v224 = add_r(a4, v67);
												v225 = i2c82e3d3c14eba47(cx, fp.wrapping_add(20480), v220, v146, v142, splat(v202 as u32));
												i4b3e2dc016be659d(cx, fp.wrapping_add(20480), v220, a3, v224, v202, v225);
												v227 = bic_r(v220, v93);
												v228 = any(&v227);
												if v228 {
													v231 = v202.wrapping_add(1u32);
													(v201, v202) = (v227, v231);
													continue 'l49;
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										} else {
											break 'b55;
										}
									}
									v205 = add_r(a4, v67);
									v207 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v208 = mul_r(splat(4u32 as u32), v205);
									{ let i = words1(v208); stj_u32(v189, splat(a5 as u32), |j| ((0u64.wrapping_add((v207 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									iec11010c0c4069f5(cx, fp.wrapping_add(22016), v189, a3, v205, a5);
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						v199 = bsl_r(v189, add_r(v67, splat(1u32 as u32)), v67);
						v154 = v199;
						break 'b24;
					} else {
						v154 = v67;
						break 'b24;
					}
				} else {
					v154 = v67;
					break 'b24;
				}
			} else {
				v154 = v67;
				break 'b24;
			}
		}
		v155 = bic_r(v65, v93);
		v156 = any(&v155);
		if v156 {
			(v65, v66, v67, v68) = (v155, v93, v154, v92);
			continue 'l4;
		} else {
			return v92;
		}
	}
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06535b2508ce4cf6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i141ad6184d17b940(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(82944);
				ic432955322547fbd(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				i05b3574c0e725b62(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				ieb10a2a8aa28b608(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `probe_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i066ec4d66285a103(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v96: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u64;
	let mut v87: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v168: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v109: i64;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v125: bool;
	let mut v175: bool;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v177: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v120: R<1>;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v152: i64;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v197: i64;
	let mut v201: R<2>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v317: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v204: u32;
	let mut v211: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v163: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v213: R<1>;
	let mut v326: R<1>;
	let mut v327: u32;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v341: bool;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v354: u32;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v258: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v245: R<1>;
	let mut v266: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v284: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = a1;
		v32 = sub64(v30, splat64(((v29 as i64)) as u64));
		v34 = lo::<1, 2>(({ let w0 = l64(v32); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
		v35 = add_r(v34, splat(40u32 as u32));
		v36 = add_r(v35, splat(4u32 as u32));
		v39 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v6, v36), 1);
		v40 = add_r(v34, splat(56u32 as u32));
		v41 = add_r(v40, splat(4u32 as u32));
		v44 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v6, v41), 1);
		v45 = a0.wrapping_add(340u64);
		v48 = cat_w(and_r(v35, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v51 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v6, v35), 1);
		(((v45 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))))))[last(&v6)] as u32));
		v58 = cne_r(v44, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			v64 = cat_w(and_r(v40, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v67 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v59, v40), 1);
			v71 = lo::<1, 2>(add64(v64, mul64(sx64(v67), splat64((8i64 as i64) as u64))));
			(v94, v95) = (v59, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v96 = any(&v94);
					if v96 {
						'b14: {
							v98 = clt_r(v95, v44);
							v99 = v98;
							v100 = and_r(v94, v99);
							v101 = any(&v100);
							if v101 {
								v105 = add_r(v71, mul_r(splat(8u32 as u32), v95));
								v108 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v100, v105), 1);
								v109 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4608), v100, a0, 0u32);
								v111 = bsl_r(v100, lt64s(v108, splat64(v109 as u64)), v98);
								v114 = v111;
								break 'b14;
							} else {
								v114 = v98;
								break 'b14;
							}
						}
						v115 = v114;
						v116 = and_r(v94, v115);
						v117 = any(&v116);
						if v117 {
							v120 = bsl_r(v116, add_r(v95, splat(1u32 as u32)), v95);
							(v94, v95) = (v116, v120);
							continue 'l3;
						} else {
							(v123, v124) = (v59, v95);
							break 'b11;
						}
					} else {
						(v123, v124) = (v59, v95);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v125 = any(&v123);
						if v125 {
							'b30: {
								v141 = clt_r(v124, v44);
								v142 = v141;
								v143 = and_r(v123, v142);
								v144 = any(&v143);
								if v144 {
									v148 = add_r(v71, mul_r(splat(8u32 as u32), v124));
									v151 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v143, v148), 1);
									v152 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4608), v143, a0, 0u32);
									v154 = bsl_r(v143, eq64(v151, splat64(v152 as u64)), v141);
									v157 = v154;
									break 'b30;
								} else {
									v157 = v141;
									break 'b30;
								}
							}
							v158 = v157;
							v159 = and_r(v123, v158);
							v160 = any(&v159);
							if v160 {
								v163 = bsl_r(v159, add_r(v124, splat(1u32 as u32)), v124);
								(v123, v124) = (v159, v163);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v128 = cgt_r(v95, splat(0u32 as u32));
					v129 = bic_r(v59, v128);
					v133 = bsl_r(v59, mul_r(bsl_r(v129, splat(0u32 as u32), sub_r(v95, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
					v134 = mul_r(v124, splat(64u32 as u32));
					v136 = clt_r(v134, v39);
					v137 = bic_r(v59, v136);
					v139 = bsl_r(v59, bsl_r(v137, v39, v134), v39);
					(v74, v75) = (v139, v133);
					break 'b4;
				}
			}
		} else {
			(v74, v75) = (v39, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v77 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v6);
		v78 = add_r(v34, splat(72u32 as u32));
		v79 = add_r(v78, splat(4u32 as u32));
		v82 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v6, v79), 1);
		v83 = cne_r(v82, splat(0u32 as u32));
		v84 = v83;
		v85 = and_r(v6, v84);
		v86 = a0.wrapping_add(304u64);
		v87 = (((base_on(&v85, (v86 as u64)) as u64)) as *const u32).read_unaligned();
		v90 = and_r(v83, cge_r(splat(v87 as u32), v77));
		v91 = and_r(v6, v90);
		v92 = any(&v91);
		if v92 {
			(v172, v173, v174) = (v91, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v175 = any(&v172);
					if v175 {
						v192 = clt_r(splat(v173 as u32), v77);
						v193 = and_r(v172, v192);
						v194 = any(&v193);
						if v194 {
							v197 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4608), v193, a0, v173);
							v201 = bsl_w(v193, mul64(eor_r(v174, splat64(((v197 as u64)) as u64)), splat64(15485907386658061715u64 as u64)), v174);
							if v194 {
								v204 = v173.wrapping_add(1u32);
								(v172, v173, v174) = (v193, v204, v201);
								continue 'l12;
							} else {
								v177 = v201;
								break 'b28;
							}
						} else {
							v177 = v174;
							break 'b28;
						}
					} else {
						v177 = v174;
						break 'b28;
					}
				}
				v180 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v183 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v91, v78), 1);
				v187 = lo::<1, 2>(add64(v180, mul64(sx64(v183), splat64((1i64 as i64) as u64))));
				v189 = lo::<1, 2>(shr64(v177, (56u64 as u32) % 64));
				(v207, v208, v209, v210) = (v91, v75, v74, v12);
				'l33: loop {
					'b45: {
						v211 = any(&v207);
						if v211 {
							v216 = clt_r(v208, v74);
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b55: {
									v221 = add_r(v187, v208);
									v224 = ld_u8((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v217, v221), 1);
									v226 = ceq_r(v224, v189);
									v227 = v226;
									v228 = and_r(v217, v227);
									v229 = any(&v228);
									if v229 {
										v232 = icbca61ba59d940f1(cx, fp.wrapping_add(4608), v228, a0, v208, v77);
										v234 = bsl_r(v228, ceq_r(v232, splat((0i64 as i32) as u32)), v226);
										v237 = v234;
										break 'b55;
									} else {
										v237 = v226;
										break 'b55;
									}
								}
								v238 = v237;
								v239 = and_r(v217, v238);
								v240 = bsl_r(v239, v208, v209);
								v241 = orr_r(v210, v239);
								v242 = bic_r(v217, v241);
								v243 = any(&v242);
								if v243 {
									v245 = add_r(v208, splat(1u32 as u32));
									(v207, v208, v209, v210) = (v242, v245, v240, v241);
									continue 'l33;
								} else {
									v213 = v240;
									break 'b45;
								}
							} else {
								v213 = v209;
								break 'b45;
							}
						} else {
							v213 = v209;
							break 'b45;
						}
					}
					if v92 {
						'b62: {
							v249 = clt_r(v213, v74);
							v250 = and_r(v91, v249);
							v251 = any(&v250);
							if v251 {
								v254 = add_r(v213, splat(1u32 as u32));
								v255 = bsl_r(v250, v254, v213);
								(v264, v265) = (v250, v255);
								'l61: loop {
									'b69: {
										v266 = any(&v264);
										if v266 {
											v268 = clt_r(v265, v74);
											v269 = v268;
											v270 = and_r(v264, v269);
											v271 = add_r(v187, v265);
											v274 = ld_u8(base_on(&v270, 0u64.wrapping_add((v29 as u64))), ix_on(v270, v271), 1);
											v278 = and_r(v268, ceq_r(v274, v189));
											v279 = and_r(v264, v278);
											v280 = any(&v279);
											if v280 {
												v284 = bsl_r(v279, add_r(v265, splat(1u32 as u32)), v265);
												(v264, v265) = (v279, v284);
												continue 'l61;
											} else {
												(v287, v288) = (v250, v265);
												break 'b69;
											}
										} else {
											(v287, v288) = (v250, v265);
											break 'b69;
										}
									}
									'l69: loop {
										v289 = any(&v287);
										if v289 {
											'b74: {
												v291 = cgt_r(v288, v254);
												v292 = v291;
												v293 = and_r(v287, v292);
												v294 = any(&v293);
												if v294 {
													v298 = icbca61ba59d940f1(cx, fp.wrapping_add(4608), v293, a0, sub_r(v288, splat(1u32 as u32)), v77);
													v300 = bsl_r(v293, cne_r(v298, splat((0i64 as i32) as u32)), v291);
													v303 = v300;
													break 'b74;
												} else {
													v303 = v291;
													break 'b74;
												}
											}
											v304 = v303;
											v305 = and_r(v287, v304);
											v306 = any(&v305);
											if v306 {
												v309 = bsl_r(v305, sub_r(v288, splat(1u32 as u32)), v288);
												(v287, v288) = (v305, v309);
												continue 'l69;
											} else {
												v258 = v288;
												break 'b62;
											}
										} else {
											v258 = v288;
											break 'b62;
										}
									}
								}
							} else {
								v258 = v213;
								break 'b62;
							}
						}
						(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v213)[last(&v91)] as u32));
						(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v258)[last(&v91)] as u32));
						v168 = v91;
						break 'b13;
					} else {
						v168 = v12;
						break 'b13;
					}
				}
			}
		} else {
			v168 = v12;
			break 'b13;
		}
	}
	v169 = bic_r(v6, v168);
	v170 = any(&v169);
	if v170 {
		(v314, v315, v316) = (v169, v75, v74);
		'l29: loop {
			'b42: {
				v317 = any(&v314);
				if v317 {
					v320 = clt_r(v315, v316);
					v321 = and_r(v314, v320);
					v322 = any(&v321);
					if v322 {
						v326 = R([{ let r = 0usize; vshlq_u32(add_r(v315, v316).0[r], vdupq_n_s32(-1)) }]);
						v327 = (((v86 as u64)) as *const u32).read_unaligned();
						v328 = i589a6168c10d3f8a(cx, fp.wrapping_add(4608), v321, a0, v326, v327);
						v330 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v328.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
						v331 = and_r(v321, v330);
						v332 = bic_r(v321, v330);
						v334 = bsl_r(v331, add_r(v326, splat(1u32 as u32)), v315);
						v335 = bsl_r(v332, v326, v316);
						v336 = bic_r(v321, v168);
						(v314, v315, v316) = (v336, v334, v335);
						continue 'l29;
					} else {
						(v339, v340) = (v169, v315);
						break 'b42;
					}
				} else {
					(v339, v340) = (v169, v315);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v341 = any(&v339);
					if v341 {
						'b58: {
							v348 = clt_r(v340, v39);
							v349 = v348;
							v350 = and_r(v339, v349);
							v351 = any(&v350);
							if v351 {
								v354 = (((v86 as u64)) as *const u32).read_unaligned();
								v355 = i589a6168c10d3f8a(cx, fp.wrapping_add(4608), v350, a0, v340, v354);
								v357 = bsl_r(v350, ceq_r(v355, splat((0i64 as i32) as u32)), v348);
								v360 = v357;
								break 'b58;
							} else {
								v360 = v348;
								break 'b58;
							}
						}
						v361 = v360;
						v362 = and_r(v339, v361);
						v363 = any(&v362);
						if v363 {
							v366 = bsl_r(v362, add_r(v340, splat(1u32 as u32)), v340);
							v367 = bic_r(v362, v168);
							(v339, v340) = (v367, v366);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v315)[last(&v169)] as u32));
				(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v340)[last(&v169)] as u32));
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `semi_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i067d24a4926ce7c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: bool, a3: R<1>, a4: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: R<2>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v43: i32;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u32;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v78: R<1>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v92: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v116: R<1>;
	let mut v103: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v114: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	'b5: {
		v0 = k;
		v163 = fla((fp as u64).wrapping_add(0), 4);
		v164 = (fp as u64).wrapping_add(0);
		v165 = a4.wrapping_sub(v164);
		v166 = add64(v163, splat64(v165 as u64));
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (fp as u64).wrapping_add(6656);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v21 as u32)));
		v24 = (fp as u64).wrapping_add(6660);
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
		v29 = (fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v29 as u64) as *mut u8, 0, 8);
		v32 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v29 as u64)) as *mut u32).write_unaligned(((v32 as u32)));
		v35 = (fp as u64).wrapping_add(7172);
		v37 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v41 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v43 = (((v41 != 0u32)) as i32);
		v44 = (((v19 as u64)) as *const u32).read_unaligned();
		v45 = ieeeea5f808201476(cx, fp.wrapping_add(9728), v0, a0, splat(v44 as u32), a3);
		v46 = (((v24 as u64)) as *const u32).read_unaligned();
		v47 = ieeeea5f808201476(cx, fp.wrapping_add(9728), v0, a0, splat(v46 as u32), a3);
		v50 = and_r(v45, ceq_r(v47, R([vdupq_n_u32(0); 1])));
		v51 = and_r(v0, v50);
		v52 = any(&v51);
		if v52 {
			'b6: {
				v54 = (((v19 as u64)) as *const u32).read_unaligned();
				{ let v = splat(v54 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v51, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v56 = (!a2);
				if v56 {
					v78 = splat(if v56 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v65 = (((v29 as u64)) as *const u32).read_unaligned();
					v67 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v68 = (((v19 as u64)) as *const u32).read_unaligned();
					v70 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v71 = id8d8d095ff8afe34(cx, fp.wrapping_add(9728), v51, a0, splat(v68 as u32), a3, splat(v70 as u32));
					v72 = i94d8128719fac07e(cx, fp.wrapping_add(16896), v51, a0, v65, v67, v71);
					v76 = bsl_r(v51, cne_r(and_r(cne_r(v72, splat(4294967295u32 as u32)), splat(1)), splat(v43 as u32)), splat(if v56 { u32::MAX } else { 0 }));
					v78 = v76;
					break 'b6;
				}
			}
			v79 = v78;
			v80 = bic_r(v51, v79);
			v81 = bsl_r(v80, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v59, v60) = (v51, v81);
			break 'b5;
		} else {
			(v59, v60) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v61 = bic_r(v0, v59);
		v62 = any(&v61);
		if v62 {
			'b14: {
				v83 = ceq_r(v45, R([vdupq_n_u32(0); 1]));
				v85 = and_r(v47, v83);
				v86 = and_r(v61, v85);
				v87 = any(&v86);
				if v87 {
					'b15: {
						v92 = (((v24 as u64)) as *const u32).read_unaligned();
						{ let v = splat(v92 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v86, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v94 = (!a2);
						if v94 {
							v116 = splat(if v94 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v103 = (((v35 as u64)) as *const u32).read_unaligned();
							v105 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v106 = (((v24 as u64)) as *const u32).read_unaligned();
							v108 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v109 = id8d8d095ff8afe34(cx, fp.wrapping_add(9728), v86, a0, splat(v106 as u32), a3, splat(v108 as u32));
							v110 = i94d8128719fac07e(cx, fp.wrapping_add(16896), v86, a0, v103, v105, v109);
							v114 = bsl_r(v86, cne_r(and_r(cne_r(v110, splat(4294967295u32 as u32)), splat(1)), splat(v43 as u32)), splat(if v94 { u32::MAX } else { 0 }));
							v116 = v114;
							break 'b15;
						}
					}
					v117 = v116;
					v118 = bic_r(v86, v117);
					v120 = bsl_r(v86, bsl_r(v118, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v60);
					v121 = orr_r(v59, v86);
					(v97, v98) = (v121, v120);
					break 'b14;
				} else {
					(v97, v98) = (v59, v60);
					break 'b14;
				}
			}
			v99 = bic_r(v61, v97);
			v100 = any(&v99);
			if v100 {
				v125 = orr_r(v83, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v126 = and_r(v99, v125);
				v127 = bsl_r(v126, splat((0i64 as i32) as u32), v98);
				v128 = orr_r(v97, v126);
				v129 = bic_r(v99, v128);
				v130 = any(&v129);
				if v130 {
					v133 = (((v24 as u64)) as *const u32).read_unaligned();
					{ let v = splat(v133 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v129, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v165 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v135 = (((v24 as u64)) as *const u32).read_unaligned();
					v137 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v138 = id8d8d095ff8afe34(cx, fp.wrapping_add(9728), v129, a0, splat(v135 as u32), a3, splat(v137 as u32));
					v139 = (((v29 as u64)) as *const u32).read_unaligned();
					v140 = a1.wrapping_add(44u64);
					v141 = (((v140 as u64)) as *const u32).read_unaligned();
					v142 = i94d8128719fac07e(cx, fp.wrapping_add(16896), v129, a0, v139, v141, v138);
					v144 = and_r(cne_r(v142, splat(4294967295u32 as u32)), splat(1));
					v145 = (((v35 as u64)) as *const u32).read_unaligned();
					v146 = (((v140 as u64)) as *const u32).read_unaligned();
					v147 = i94d8128719fac07e(cx, fp.wrapping_add(16896), v129, a0, v145, v146, v138);
					v149 = and_r(cne_r(v147, splat(4294967295u32 as u32)), splat(1));
					v151 = ceq_r(v149, v144);
					v152 = and_r(v129, v151);
					v153 = bsl_r(v152, splat((0i64 as i32) as u32), v127);
					v154 = orr_r(v128, v152);
					v155 = bic_r(v129, v154);
					v157 = cne_r(v149, splat(v43 as u32));
					v158 = bic_r(v155, v157);
					v160 = bsl_r(v155, bsl_r(v158, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v153);
					v90 = v160;
					break 'b11;
				} else {
					v90 = v127;
					break 'b11;
				}
			} else {
				v90 = v98;
				break 'b11;
			}
		} else {
			v90 = v60;
			break 'b11;
		}
	}
	return v90;
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i067df48eef16ca5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v63: R<1>;
	let mut v70: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v29: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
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
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06888a28a328edfc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(v21, v22, v23, v24, v25, v26, v27) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v21);
					if v28 {
						v34 = cne_r(v22, splat(4294967295u32 as u32));
						v35 = and_r(v21, v34);
						v36 = any(&v35);
						if v36 {
							'b12: {
								v39 = fla((fp as u64).wrapping_add(8960), 80);
								v40 = (l64(a0)[first(&v35) & 7] as u64);
								v42 = eq64(a0, splat64(v40 as u64));
								v43 = bic_r(v35, v42);
								v44 = any(&v43);
								if v44 {
									v47 = (fp as u64).wrapping_add(8960);
									v48 = (fp as u64).wrapping_add(20992);
									i65e65f30ed254d82(cx, fp.wrapping_add(12288), v35, a0, v22, v47.wrapping_sub(v48));
									break 'b12;
								} else {
									v52 = (fp as u64).wrapping_add(8960);
									v53 = (fp as u64).wrapping_add(20992);
									i74545e635a39fc7e(cx, fp.wrapping_add(12288), v35, v40, v22, v52.wrapping_sub(v53));
									break 'b12;
								}
							}
							v58 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
							v60 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v62 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v63 = bsl_r(v35, v58, v23);
							v64 = bsl_r(v35, v60, v24);
							v65 = bsl_r(v35, v62, v25);
							v67 = cge_r(a2, v63);
							v68 = and_r(v35, v67);
							v70 = clt_r(a2, v64);
							v71 = bic_r(v68, v70);
							v73 = bsl_r(v68, bsl_r(v71, splat(4294967295u32 as u32), v22), v26);
							v74 = orr_r(v27, v68);
							v75 = bic_r(v35, v74);
							v76 = bsl_r(v75, v65, v22);
							(v21, v22, v23, v24, v25, v26, v27) = (v75, v76, v63, v64, v65, v73, v74);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v30 = bic_r(v0, v27);
				v31 = bsl_r(v30, splat(4294967295u32 as u32), v26);
				v19 = v31;
				break 'b4;
			}
		} else {
			v17 = i783b477e4f22ce8c(cx, fp.wrapping_add(0), v0, v10, a1, a2);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06bc7f4bb7316f40(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v21: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v36: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		if ((a3 == 0u32)) {
			v14 = (4294967295u32 as u64);
			v21 = v14;
			break 'b3;
		} else {
			v16 = a3.wrapping_sub(1u32);
			v17 = i92b1a4b225c671dc(cx, fp.wrapping_add(4096), v4, a0, a1, a2, 0u32, v16);
			if ((((v17 & 1u64)) == 0u64)) {
				v23 = (v16 as u64);
				v21 = v23;
				break 'b3;
			} else {
				v26 = (v17.wrapping_shr(2u64 as u32) as u32);
				if ((v26.wrapping_sub(1u32) >= a3)) {
					v30 = (4294967295u32 as u64);
					v21 = v30;
					break 'b3;
				} else {
					v32 = a3.wrapping_sub(v26);
					if ((((v17 & 2u64)) != 0u64)) {
						v36 = (v32 as u64);
						v21 = v36;
						break 'b3;
					} else {
						if ((v32 == 0u32)) {
							v40 = (4294967295u32 as u64);
							v21 = v40;
							break 'b3;
						} else {
							v42 = 1u64.wrapping_shl(32u64 as u32);
							v44 = (v42 | ((v32 as u64)));
							v21 = v44;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v21;
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06debf528516845c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v57: u32;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u32;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v127: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: u32;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u64;
	let mut v189: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: R<1>;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v268: R<1>;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u64;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v313: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v316: u32;
	let mut v317: u64;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v340: R<1>;
	v14 = k;
	v57 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(44032);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27136), v14, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v14) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v14, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v14, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v105 = v81.wrapping_add(24u64);
			v106 = (((v105 as u64)) as *const u32).read_unaligned();
			v107 = i3da52405010071fc(cx, fp.wrapping_add(27136), v14, v66, v106);
			v109 = (((v81.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v110 = i3da52405010071fc(cx, fp.wrapping_add(27136), v14, v66, v109);
			v112 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v114 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v116 = (((v81.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v117 = i3da52405010071fc(cx, fp.wrapping_add(27136), v14, v66, v116);
			v118 = (fp as u64).wrapping_add(19712);
			v119 = (fp as u64).wrapping_add(30720);
			i457f0031d8d30ec0(cx, fp.wrapping_add(27136), v14, v81, v107, v110, 8u32, v112, v114, v117, v118.wrapping_sub(v119));
			v122 = fla((fp as u64).wrapping_add(19712), 56);
			v123 = (l64(v122)[first(&v14) & 7] as u64);
			core::ptr::copy((v123 as u64) as *const u8, (v118 as u64) as *mut u8, 56);
			v127 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v132 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v134 = cge_r(v127, splat(v132 as u32));
			v135 = and_r(v14, v134);
			v136 = bic_r(v14, v135);
			v137 = any(&v136);
			if v137 {
				v140 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v141 = i3da52405010071fc(cx, fp.wrapping_add(27136), v136, v66, v140);
				v143 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = i3da52405010071fc(cx, fp.wrapping_add(27136), v136, v66, v143);
				v146 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v150 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v146 as u32), v127), splat(3u32 as u32))));
				v153 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v136, v150), 1);
				v154 = (((v84 as u64)) as *const u32).read_unaligned();
				v157 = cne_r(R([{ let r = 0usize; vshlq_u32(v153.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(2u32 as u32));
				v158 = and_r(v136, v157);
				v159 = orr_r(v135, v158);
				v160 = bic_r(v136, v159);
				v161 = any(&v160);
				if v161 {
					v164 = v81.wrapping_add(20u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = i3da52405010071fc(cx, fp.wrapping_add(27136), v160, v66, v165);
					v167 = i4c32d8f46765f213(cx, fp.wrapping_add(27136), v160, splat64(v141 as u64), v166, v144, v127, v154, 2u32);
					v169 = ceq_r(v167, splat(4294967295u32 as u32));
					v170 = and_r(v160, v169);
					v171 = orr_r(v159, v170);
					v172 = bic_r(v160, v171);
					v173 = any(&v172);
					if v173 {
						'b16: {
							v176 = i69eddf7fcdcea658(cx, fp.wrapping_add(27136), v172, splat64(v141 as u64), v144, v127, v154);
							v177 = v176;
							v178 = and_r(v172, v177);
							v179 = bic_r(v172, v177);
							v180 = any(&v178);
							if v180 {
								v184 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v185 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v184);
								v188 = v185;
								break 'b16;
							} else {
								v188 = v59;
								break 'b16;
							}
						}
						'b19: {
							v189 = any(&v179);
							if v189 {
								v192 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v193 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v192);
								v194 = bsl_w(v179, splat64(v193 as u64), splat64(v188 as u64));
								v197 = v194;
								break 'b19;
							} else {
								v197 = splat64(v188 as u64);
								break 'b19;
							}
						}
						'b22: {
							v198 = and_r(v153, splat(268435455u32 as u32));
							v199 = v81.wrapping_add(8u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v66, v200);
							v202 = v81.wrapping_add(12u64);
							v203 = (((v202 as u64)) as *const u32).read_unaligned();
							v204 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v66, v203);
							v205 = (((v164 as u64)) as *const u32).read_unaligned();
							v206 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v66, v205);
							v207 = (((v105 as u64)) as *const u32).read_unaligned();
							v208 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v66, v207);
							v209 = ie46ed6287e843c91(cx, fp.wrapping_add(27136), v172, splat64(v66 as u64), v141, splat64(v201 as u64), v204, v206, v208, v118, v144, v127, v167, 2u32);
							if v180 {
								v211 = (((v199 as u64)) as *const u32).read_unaligned();
								v212 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v211);
								v213 = (((v202 as u64)) as *const u32).read_unaligned();
								v214 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v213);
								v215 = (((v164 as u64)) as *const u32).read_unaligned();
								v216 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v215);
								v217 = (((v105 as u64)) as *const u32).read_unaligned();
								v218 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v217);
								v220 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v221 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v220);
								v222 = i02f9a6abdb4dad5e(cx, fp.wrapping_add(27136), v178, splat64(v66 as u64), v141, splat64(v212 as u64), v214, v216, v218, v118, v144, v127, v167, 2u32, v221, v198);
								v225 = v222;
								break 'b22;
							} else {
								v225 = splat(v57 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v189 {
								v227 = (((v199 as u64)) as *const u32).read_unaligned();
								v228 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v227);
								v229 = (((v202 as u64)) as *const u32).read_unaligned();
								v230 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v229);
								v231 = (((v164 as u64)) as *const u32).read_unaligned();
								v232 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v231);
								v233 = (((v105 as u64)) as *const u32).read_unaligned();
								v234 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v233);
								v236 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v237 = i3da52405010071fc(cx, fp.wrapping_add(27136), v179, v66, v236);
								v238 = i02f9a6abdb4dad5e(cx, fp.wrapping_add(27136), v179, splat64(v66 as u64), v141, splat64(v228 as u64), v230, v232, v234, v118, v144, v127, v167, 2u32, v237, v198);
								v239 = bsl_r(v179, v238, v225);
								v242 = v239;
								break 'b25;
							} else {
								v242 = v225;
								break 'b25;
							}
						}
						v243 = add_r(v198, v242);
						(v245, v246) = (v172, v243);
						'l26: loop {
							'b31: {
								v247 = any(&v245);
								if v247 {
									v258 = clt_r(v246, add_r(v198, v209));
									v259 = and_r(v245, v258);
									v260 = any(&v259);
									if v260 {
										i1e7037d5c4c42d65(cx, fp.wrapping_add(27136), v259, v197, v246);
										v264 = bic_r(v259, v171);
										v265 = any(&v264);
										if v265 {
											v268 = add_r(v246, splat(1u32 as u32));
											(v245, v246) = (v264, v268);
											continue 'l26;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							'b38: {
								v249 = ceq_r(v176, R([vdupq_n_u32(0); 1]));
								v251 = and_r(v249, cne_r(v242, splat(0u32 as u32)));
								v252 = v251;
								v253 = and_r(v172, v252);
								v254 = any(&v253);
								if v254 {
									v271 = (((v105 as u64)) as *const u32).read_unaligned();
									v272 = i3da52405010071fc(cx, fp.wrapping_add(27136), v253, v66, v271);
									v273 = v272.wrapping_add(328u64);
									v274 = { let mut b = bits(&v253); let mut o = [0; 8]; if b != 0 { let a = [(v273 as u64); 8]; let xs = words1(v242);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v277 = clt_r(add_r(v274, v242), v274);
									v278 = and_r(v253, v277);
									v279 = any(&v278);
									if v279 {
										{ let b = bits(&v278); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v273.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v254 {
									v287 = iad41b16f0d0acaf4(cx, fp.wrapping_add(27136), v253, v141, v167);
									v288 = bsl_r(v253, v287, v251);
									v291 = v288;
									break 'b41;
								} else {
									v291 = v251;
									break 'b41;
								}
							}
							'b46: {
								v292 = v291;
								v293 = and_r(v172, v292);
								v294 = any(&v293);
								if v294 {
									v296 = (((v105 as u64)) as *const u32).read_unaligned();
									v297 = i3da52405010071fc(cx, fp.wrapping_add(27136), v293, v66, v296);
									v298 = v297.wrapping_add(376u64);
									v299 = { let mut b = bits(&v293); let mut o = [0; 8]; if b != 0 { let a = [(v298 as u64); 8]; let xs = words1(v242);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v302 = clt_r(add_r(v299, v242), v299);
									v303 = and_r(v293, v302);
									v304 = any(&v303);
									if v304 {
										{ let b = bits(&v303); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v298.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b46;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							'b49: {
								v307 = v249;
								v308 = and_r(v172, v307);
								v309 = bic_r(v172, v307);
								v310 = any(&v308);
								if v310 {
									v316 = (((v164 as u64)) as *const u32).read_unaligned();
									v317 = i3da52405010071fc(cx, fp.wrapping_add(27136), v308, v66, v316);
									v318 = i230e03a6e37f2a68(cx, fp.wrapping_add(27136), v308, splat64(v66 as u64), v141, v317, v118, v144, v127, v167);
									v321 = v318;
									break 'b49;
								} else {
									v321 = splat(v57 as u32);
									break 'b49;
								}
							}
							v322 = bsl_r(v309, splat(0u32 as u32), v321);
							v324 = cne_r(v322, splat(0u32 as u32));
							v325 = and_r(v172, v324);
							v326 = any(&v325);
							if v326 {
								v328 = (((v105 as u64)) as *const u32).read_unaligned();
								v329 = i3da52405010071fc(cx, fp.wrapping_add(27136), v325, v66, v328);
								v330 = v329.wrapping_add(336u64);
								v331 = { let mut b = bits(&v325); let mut o = [0; 8]; if b != 0 { let a = [(v330 as u64); 8]; let xs = words1(v322);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v334 = clt_r(add_r(v331, v322), v331);
								v335 = and_r(v325, v334);
								v336 = any(&v335);
								if v336 {
									{ let b = bits(&v335); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v330.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06e50ebb02b79c39(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `fx_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06eb4fff08c6e271(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b5: {
		v0 = k;
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-3)) }]);
				v33 = lda_u32_o(add64(a1, splat64(36u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v9 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = iad53dd0d90417a96(cx, fp.wrapping_add(0), v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i070bafb0b05ae229(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: i64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v58: u64;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = ic3769cb257134eb6(cx, fp.wrapping_add(13824), v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7424), 4);
				v58 = (fp as u64).wrapping_add(7424);
				v26 = fla((fp as u64).wrapping_add(7680), 1);
				v27 = (fp as u64).wrapping_add(7936);
				v28 = (fp as u64).wrapping_add(30208);
				i47b61097dd74a646(cx, fp.wrapping_add(13824), v22, a0, a1, v58, v26, v27.wrapping_sub(v28));
				v31 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v32 = v31;
				v33 = and_r(v22, v32);
				v34 = bic_r(v22, v32);
				v35 = any(&v33);
				if v35 {
					v41 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
					v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v43 = id8d8d095ff8afe34(cx, fp.wrapping_add(13824), v33, a0, v41, v42, a2);
					v46 = v43;
					break 'b9;
				} else {
					v46 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v47 = any(&v34);
				if v47 {
					v49 = fla((fp as u64).wrapping_add(7936), 80);
					v50 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v51 = i2c82e3d3c14eba47(cx, fp.wrapping_add(13824), v34, v49, v50, a2);
					v52 = bsl_w(v34, v51, v46);
					v55 = v52;
					break 'b12;
				} else {
					v55 = v46;
					break 'b12;
				}
			}
			v56 = bsl_w(v22, v55, v21);
			v38 = v56;
			break 'b8;
		} else {
			v38 = v21;
			break 'b8;
		}
	}
	return v38;
}

/// `member_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i073c1032cadbf235(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v17: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = ie06cb30140a12bcd(cx, fp.wrapping_add(6144), v0, a0, a1, a3);
			v12 = and_r(R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i3ac720949f6f5758(cx, fp.wrapping_add(6144), v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 1]));
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0775865f7e9a78a7(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i9c2206f15aabdb53(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07a52dafc260679d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

