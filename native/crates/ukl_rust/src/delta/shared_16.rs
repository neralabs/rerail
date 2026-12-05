//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_may`, called.
pub(super) unsafe fn i3b7d4e8d597f3b5f(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v23: bool;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v62: R<2>;
	let mut v71: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: u64;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v112: R<2>;
	let mut v115: i64;
	let mut v116: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v127: i64;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v148: u32;
	let mut v144: u64;
	let mut v128: R<2>;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v164: R<2>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v145: u64;
	let mut v146: i64;
	let mut v167: u32;
	let mut v140: i64;
	let mut v142: u64;
	let mut v154: u32;
	let mut v157: u32;
	'b4: {
		v8 = k;
		v12 = 0u32;
		v13 = R([vdupq_n_u32(0); 2]);
		v23 = false;
		v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
		v25 = v24.wrapping_add(432u64);
		v27 = (((v25.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v27)) {
			(v30, v31, v32, v33, v34) = (v8, splat(0u32 as u32), splat(v12 as u32), v13, splat(if v23 { u32::MAX } else { 0 }));
			'l3: loop {
				v36 = add_r(splat(64u32 as u32), mul_r(v31, splat(16u32 as u32)));
				v37 = add_r(v36, splat(4u32 as u32));
				v40 = ld_u32(base_on(&v30, 0u64.wrapping_add((v25 as u64))), ix_on(v30, v37), 1);
				v42 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v31));
				v45 = ld_u64(base_on(&v30, 0u64.wrapping_add((v24 as u64))), ix_on(v30, v42), 1);
				v48 = ld_u32(base_on(&v30, 0u64.wrapping_add((v25 as u64))), ix_on(v30, v36), 1);
				v50 = cne_r(and_r(v48, splat(16u32 as u32)), splat(0u32 as u32));
				v51 = v50;
				v52 = and_r(v30, v51);
				v53 = a0.wrapping_add(300u64);
				v54 = (((base_on(&v52, (v53 as u64)) as u64)) as *const u32).read_unaligned();
				v56 = and_r(v50, ceq_r(v40, splat(v54 as u32)));
				v58 = and_r(v56, ne64(v45, splat64(0u64 as u64)));
				(v67, v68, v69, v70) = (v30, splat(0u32 as u32), v58, v32);
				'l5: loop {
					'b10: {
						v71 = any(&v67);
						if v71 {
							v85 = and_r(clt_r(v68, v40), v69);
							v86 = and_r(v67, v85);
							v87 = any(&v86);
							if v87 {
								v91 = add_r(add_r(v36, splat(8u32 as u32)), v68);
								v94 = ld_u8((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v86, v91), 1);
								v95 = v94;
								v97 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
								v103 = bsl_r(v86, and_r((lo::<2, 4>(shrv64(splat64(v97 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v68), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v70);
								v104 = (words2(v103)[first(&v86) & 7] as u32);
								v106 = bsl_r(v86, ceq_r(v95, splat(v104 as u32)), v69);
								v107 = bic_r(v86, v33);
								v108 = any(&v107);
								if v108 {
									v112 = bsl_r(v107, add_r(v68, splat(1u32 as u32)), v68);
									(v67, v68, v69, v70) = (v107, v112, v106, v103);
									continue 'l5;
								} else {
									(v73, v74) = (v106, v103);
									break 'b10;
								}
							} else {
								(v73, v74) = (v69, v70);
								break 'b10;
							}
						} else {
							(v73, v74) = (v69, v70);
							break 'b10;
						}
					}
					'b17: {
						v75 = bic_r(v30, v33);
						v77 = ceq_r(v73, R([vdupq_n_u32(0); 2]));
						v78 = and_r(v75, v77);
						v79 = bic_r(v75, v78);
						v80 = bic_r(v79, v33);
						v81 = any(&v80);
						if v81 {
							'b20: {
								v115 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, a0, 0u32);
								v116 = (((v53 as u64)) as *const u32).read_unaligned();
								if ((v116 > 1u32)) {
									'b25: {
										if v81 {
											v148 = (((v53 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v148)) {
												(v138, v139) = (2611923443488327891u64, 0u32);
												'l28: loop {
													v140 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, a0, v139);
													v142 = i951695fbf460dc20(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, 0u64, 0u32, v138, ((v140 as u64)));
													if v81 {
														v154 = v139.wrapping_add(1u32);
														if v81 {
															v157 = (((v53 as u64)) as *const u32).read_unaligned();
															if ((v154 < v157)) {
																(v138, v139) = (v142, v154);
																continue 'l28;
															} else {
																v144 = v142;
																break 'b25;
															}
														} else {
															v144 = v142;
															break 'b25;
														}
													} else {
														v144 = v142;
														break 'b25;
													}
												}
											} else {
												v144 = 2611923443488327891u64;
												break 'b25;
											}
										} else {
											v144 = 2611923443488327891u64;
											break 'b25;
										}
									}
									v145 = i951695fbf460dc20(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, 0u64, 0u32, v144, 24301u64);
									v146 = (v145 as i64);
									v127 = v146;
									break 'b20;
								} else {
									v127 = v115;
									break 'b20;
								}
							}
							v128 = lo::<2, 4>(v45);
							v130 = ia185c6e68c528fa5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, 0u64, 0u32, ((v127 as u64)));
							v131 = i3d8917cfaee6224f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, v24, v128, splat64(v130 as u64));
							v133 = ceq_r(v131, splat(0u32 as u32));
							v134 = and_r(v80, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v34);
							v136 = orr_r(v33, v134);
							(v120, v121) = (v136, v135);
							break 'b17;
						} else {
							(v120, v121) = (v33, v34);
							break 'b17;
						}
					}
					v122 = bic_r(v30, v120);
					v123 = any(&v122);
					if v123 {
						v164 = bsl_r(v122, add_r(v31, splat(1u32 as u32)), v31);
						if v123 {
							v167 = (words2(v164)[first(&v122) & 7] as u32);
							if ((v167 < v27)) {
								(v30, v31, v32, v33, v34) = (v122, v164, v74, v120, v121);
								continue 'l3;
							} else {
								(v60, v61) = (v120, v121);
								break 'b4;
							}
						} else {
							(v60, v61) = (v120, v121);
							break 'b4;
						}
					} else {
						(v60, v61) = (v120, v121);
						break 'b4;
					}
				}
			}
		} else {
			(v60, v61) = (v13, splat(if v23 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v62 = bic_r(v8, v60);
	return bsl_r(v62, splat(if true { u32::MAX } else { 0 }), v61);
}

/// `cache_is_key`, called.
pub(super) unsafe fn i3b972a9ca0083749(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<2>;
	let mut v10: bool;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v32: bool;
	let mut v26: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v39: u64;
	let mut v43: u16;
	let mut v45: u32;
	let mut v49: u32;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: u32;
	'b3: {
		v3 = k;
		v10 = false;
		v11 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v18 = a0.wrapping_add(((a1 as u64)));
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		if ((v19 != a2)) {
			v32 = false;
			break 'b3;
		} else {
			v26 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 != a3)) {
				v32 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v34, v35, v36, v37, v38) = (v3, 0u32, v13, v10, v11);
						'l8: loop {
							'b12: {
								v39 = v18.wrapping_add(8u64);
								v43 = (((base_on(&v34, (v39.wrapping_add(((2u32.wrapping_mul(v35) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v45 = if any(&v34) { ((v43 as u32)) } else { v36 };
								v49 = (((base_on(&v34, (a4.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 != v49)) {
									v59 = if any(&v34) { false } else { v37 };
									v60 = orr_r(v38, v34);
									(v63, v64) = (v60, v59);
									break 'b12;
								} else {
									(v63, v64) = (v38, v37);
									break 'b12;
								}
							}
							v65 = bic_r(v34, v63);
							v66 = any(&v65);
							if v66 {
								v69 = if any(&v65) { v35.wrapping_add(1u32) } else { v35 };
								if v66 {
									if ((v69 < a3)) {
										(v34, v35, v36, v37, v38) = (v65, v69, v45, v64, v63);
										continue 'l8;
									} else {
										(v52, v53) = (v63, v64);
										break 'b9;
									}
								} else {
									(v52, v53) = (v63, v64);
									break 'b9;
								}
							} else {
								(v52, v53) = (v63, v64);
								break 'b9;
							}
						}
					} else {
						(v52, v53) = (v11, v10);
						break 'b9;
					}
				}
				v54 = bic_r(v3, v52);
				v55 = if any(&v54) { true } else { v53 };
				v32 = v55;
				break 'b3;
			}
		}
	}
	return v32;
}

/// `wv_put`, called.
pub(super) unsafe fn i3bc4e6400df92251(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: i32, a5: R<2>, a6: R<2>) {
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
	{ let i = words2(v34); stj_u32(v2, splat((((((v44 as i32)).wrapping_mul(a4)) as u32)) as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `order_seal_items`'s chunk of every lane.
pub(super) unsafe fn i3bd5485e98f136ec(cx: Cx) {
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
	ia469fd04a64993f1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_perm`, called.
pub(super) unsafe fn i3bd7f6e6b3500b71(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v42: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, v11, v9);
			'l3: loop {
				'b7: {
					v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
					v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v37 == a1)) {
						v47 = if any(&v29) { v35 } else { v31 };
						v48 = orr_r(v32, v29);
						(v51, v52) = (v48, v47);
						break 'b7;
					} else {
						(v51, v52) = (v32, v31);
						break 'b7;
					}
				}
				v53 = bic_r(v29, v51);
				v54 = any(&v53);
				if v54 {
					v57 = if any(&v53) { v30.wrapping_add(1u32) } else { v30 };
					if v54 {
						if ((v57 < v26)) {
							(v29, v30, v31, v32) = (v53, v57, v52, v51);
							continue 'l3;
						} else {
							(v40, v41) = (v51, v52);
							break 'b4;
						}
					} else {
						(v40, v41) = (v51, v52);
						break 'b4;
					}
				} else {
					(v40, v41) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v40, v41) = (v9, v11);
			break 'b4;
		}
	}
	v42 = bic_r(v5, v40);
	return (if any(&v42) { 0u64 } else { v41 });
}

/// `sk_end_few`, called.
pub(super) unsafe fn i3c07ad20de121e50(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v8: R<2>;
	let mut v14: u32;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: i64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v72: i64;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v77: bool;
	let mut v99: u32;
	let mut v97: bool;
	let mut v85: R<2>;
	let mut v87: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v115: u32;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v133: R<2>;
	let mut v188: bool;
	let mut v125: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v190: u32;
	let mut v202: R<2>;
	let mut v216: i64;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v144: R<2>;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: i64;
	let mut v198: i64;
	let mut v219: u32;
	let mut v147: R<4>;
	let mut v148: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v159: i64;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: i64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v208: u32;
	let mut v221: u64;
	let mut v171: u32;
	let mut v230: u32;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u64;
	let mut v244: i64;
	let mut v246: i64;
	let mut v264: u32;
	let mut v256: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u8;
	let mut v272: u64;
	let mut v280: u32;
	'b4: {
		v8 = k;
		v14 = 0u32;
		v30 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v31 = a0.wrapping_add(16u64);
		v32 = (((v31 as u64)) as *const u64).read_unaligned();
		v33 = (v32 as u32);
		v34 = ge64s(a1, splat64((0i64 as i64) as u64));
		v37 = and_r(v34, lt64(a1, splat64(4294967296u64 as u64)));
		v38 = (0u32 < v33);
		if v38 {
			(v40, v41, v42) = (v37, 0u32, v37);
			'l3: loop {
				'b11: {
					v43 = v40;
					v44 = and_r(v8, v43);
					v45 = a0.wrapping_add(1360u64);
					v49 = v45.wrapping_add((((v41 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v50 = (((base_on(&v44, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v52 = and_r(v40, ge64s(splat64(v50 as u64), v30));
					v53 = v52;
					v54 = and_r(v8, v53);
					v55 = (((base_on(&v54, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v58 = and_r(v52, lt64s(sub64(splat64(v55 as u64), v30), splat64((4096i64 as i64) as u64)));
					v59 = v42;
					v60 = and_r(v8, v59);
					v61 = any(&v60);
					if v61 {
						'b15: {
							v72 = (((v49 as u64)) as *const i64).read_unaligned();
							v73 = (v72 >= (0i64 as i64));
							if v73 {
								v81 = bsl_r(v60, splat(if ((((v72 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v73 { u32::MAX } else { 0 }));
								v84 = v81;
								break 'b15;
							} else {
								v84 = splat(if v73 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v85 = bsl_r(v60, v84, v42);
						v76 = v85;
						break 'b11;
					} else {
						v76 = v42;
						break 'b11;
					}
				}
				v77 = any(&v8);
				if v77 {
					v87 = v41.wrapping_add(1u32);
					if v77 {
						if ((v87 < v33)) {
							(v40, v41, v42) = (v58, v87, v76);
							continue 'l3;
						} else {
							(v63, v64) = (v58, v76);
							break 'b4;
						}
					} else {
						(v63, v64) = (v58, v76);
						break 'b4;
					}
				} else {
					(v63, v64) = (v58, v76);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v37, v37);
			break 'b4;
		}
	}
	'b14: {
		v65 = v63;
		v66 = and_r(v8, v65);
		v67 = bic_r(v8, v65);
		v68 = any(&v66);
		if v68 {
			'b19: {
				if v68 {
					v99 = 0u32;
					'l18: loop {
						v100 = a0.wrapping_add(2384u64);
						(((v100.wrapping_add((((v99 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v68 {
							v115 = v99.wrapping_add(1u32);
							if v68 {
								if ((v115 < 4096u32)) {
									v99 = v115;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v30)[last(&v66)] as i64));
				v108 = a0.wrapping_add(32u64);
				(((v108 as u64)) as *mut u64).write_unaligned(0u64);
				v110 = a0.wrapping_add(40u64);
				(((v110 as u64)) as *mut u64).write_unaligned(0u64);
				if v68 {
					if v38 {
						(v123, v124) = (0u32, splat(v14 as u32));
						'l42: loop {
							'b53: {
								v125 = a0.wrapping_add(1360u64);
								v128 = v125.wrapping_add((((v123 as u64)).wrapping_mul(16u64)));
								v129 = v128.wrapping_add(8u64);
								v130 = (((v129 as u64)) as *const i64).read_unaligned();
								if ((v130 > (0i64 as i64))) {
									v142 = bsl_r(v66, splat(1u32 as u32), v124);
									v146 = v142;
									break 'b53;
								} else {
									v144 = bsl_r(v66, splat(0u32 as u32), v124);
									v146 = v144;
									break 'b53;
								}
							}
							v147 = cat_w(v146, R([vdupq_n_u32(0); 2]));
							v148 = (((v108 as u64)) as *const u64).read_unaligned();
							(((v108 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v148 as u64), v147))[last(&v66)] as u64));
							v151 = a0.wrapping_add(2384u64);
							v153 = (((v128.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v155 = lo::<2, 4>(sub64(splat64(v153 as u64), v30));
							v158 = add64(splat64(v151 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v159 = (((v129 as u64)) as *const i64).read_unaligned();
							{ let i = words2(v155); stj_u32(v66, splat(((v159 as u32)) as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v162 = (((v129 as u64)) as *const i64).read_unaligned();
							v163 = (v162 as u64);
							v164 = (((v129 as u64)) as *const i64).read_unaligned();
							v166 = v163.wrapping_mul(((v164 as u64)));
							v167 = (((v110 as u64)) as *const u64).read_unaligned();
							(((v110 as u64)) as *mut u64).write_unaligned(v167.wrapping_add(v166));
							if v68 {
								v171 = v123.wrapping_add(1u32);
								if v68 {
									if ((v171 < v33)) {
										(v123, v124) = (v171, v146);
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v133 = i9a29af91e538d2d5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v31 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v97 = any(&v67);
	if v97 {
		'b39: {
			v179 = v64;
			v180 = and_r(v67, v179);
			v181 = bic_r(v67, v179);
			v182 = any(&v180);
			if v182 {
				'b45: {
					i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0);
					if v182 {
						if v38 {
							v190 = 0u32;
							'l50: loop {
								v191 = a0.wrapping_add(1360u64);
								v194 = v191.wrapping_add((((v190 as u64)).wrapping_mul(16u64)));
								v196 = (((v194.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v198 = (((v194.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								ie95776bb3ff20bf2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, v196, ((v198 as u64)));
								if v182 {
									v208 = v190.wrapping_add(1u32);
									if v182 {
										if ((v208 < v33)) {
											v190 = v208;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v202 = id77ef3e4da50fa93(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v188 = any(&v181);
		if v188 {
			'b57: {
				v216 = (a0 as i64);
				if v188 {
					v219 = 0u32;
					'l56: loop {
						v221 = ((v216 as u64)).wrapping_add(51536u64);
						(((v221.wrapping_add((((v219 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v188 {
							v230 = v219.wrapping_add(1u32);
							if v188 {
								if ((v230 < 8192u32)) {
									v219 = v230;
									continue 'l56;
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
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v188 {
					if v38 {
						v238 = 0u32;
						'l79: loop {
							v239 = a0.wrapping_add(1360u64);
							v242 = v239.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
							v244 = (((v242.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v246 = (((v242.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							ifc8785e48fa36c0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, v244, ((v246 as u64)));
							if v188 {
								v256 = v238.wrapping_add(1u32);
								if v188 {
									if ((v256 < v33)) {
										v238 = v256;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, a1, a2);
				if v188 {
					v264 = 0u32;
					'l84: loop {
						v265 = (v216 as u64);
						v266 = v265.wrapping_add(80u64);
						v268 = v266.wrapping_add(((v264 as u64)));
						v269 = i041c17b529e77a40(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v181, v265, v264);
						(((v268 as u64)) as *mut u8).write_unaligned(v269);
						if v188 {
							v280 = v264.wrapping_add(1u32);
							if v188 {
								if ((v280 < 256u32)) {
									v264 = v280;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v272 = (v216 as u64);
			(((v272.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v272.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `desc_row`, called.
pub(super) unsafe fn i3c0dacc9cd1ff5cb(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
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

/// `desc_row`, called.
pub(super) unsafe fn i3c16e5f1a633fd5b(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `clif_f16_number`, called.
pub(super) unsafe fn i3c342f47ac3f6702(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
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
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i525c3542e902ffc7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<2, 4>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i21658d3adf00ab0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<2, 4>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = i99c7453725ecaa82(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `merge_seal_inner`, called.
pub(super) unsafe fn i3c6941f3970e9f9a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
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
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v156: u64;
	let mut v158: u64;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v172: u64;
	let mut v173: R<4>;
	let mut v175: R<2>;
	v9 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v9, v87);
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
		v98 = and_r(v9, v97);
		v99 = bic_r(v9, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v112 = fla((cx.fp as u64).wrapping_add(26624), 208);
				i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v66, v69, false);
				v114 = fla((cx.fp as u64).wrapping_add(57856), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v99, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v99, 208);
				v117 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v123 = fla((cx.fp as u64).wrapping_add(35328), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(41472), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(38400), 64);
				cpyb((cx.fp as u64).wrapping_add(38400), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(38400)) as *const u8, iota(0), 64);
				v134 = lda_u32(add64(v132, splat64(8u64 as u64)), v99);
				v137 = ceq_r(cne_r(v134, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v138 = and_r(v99, v137);
				v139 = any(&v138);
				if v139 {
					i1def01d5a966d554(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v138, v111, v129);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				ifc2af9d6f22efa1b(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v111, v117, v129, 0u64);
				cpyb((cx.fp as u64).wrapping_add(38400), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v147 = ld_u64(((cx.fp as u64).wrapping_add(38400)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(8u64 as u64)), v99);
				v152 = ceq_r(cne_r(v149, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v153 = and_r(v99, v152);
				v154 = any(&v153);
				if v154 {
					v156 = v77.wrapping_add(372u64);
					v158 = (((v129.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v156 as u64)) as *mut u32).write_unaligned(((v158 as u32)));
					break 'b16;
				} else {
					break 'b16;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(38400), (cx.fp as u64).wrapping_add(33280), &v99, 64);
			v164 = ld_u64(((cx.fp as u64).wrapping_add(38400)) as *const u8, iota(0), 64);
			v166 = lda_u32(add64(v164, splat64(8u64 as u64)), v99);
			v168 = cne_r(v166, splat(0u32 as u32));
			v169 = and_r(v99, v168);
			v170 = any(&v169);
			if v170 {
				v172 = v77.wrapping_add(360u64);
				v173 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(8u64 as u64)), v169);
				(((v172 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v175))[last(&v169)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_xoutputs`, called.
pub(super) unsafe fn i3c9edd564eca1a52(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v172: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v105: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v5);
		v32 = lda_u32(add64(v29, cat_w(a2, R([vdupq_n_u32(0); 2]))), v5);
		v33 = ceq_r(v32, splat(1u32 as u32));
		v36 = orr_r(v33, ceq_r(v32, splat(2u32 as u32)));
		v37 = and_r(v5, v36);
		v38 = any(&v37);
		if v38 {
			v40 = i3d8248b5697f07ae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v37, a0, a2, false, a3, a4);
			(v43, v44) = (v37, v40);
			break 'b3;
		} else {
			(v43, v44) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b8: {
		v45 = bic_r(v5, v43);
		v46 = any(&v45);
		if v46 {
			'b9: {
				v49 = ceq_r(v32, splat(7u32 as u32));
				v50 = and_r(v45, v49);
				v51 = bic_r(v45, v49);
				v52 = any(&v50);
				if v52 {
					v57 = ic780648efd371beb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, a0, a1, a2);
					v58 = v57;
					v59 = bic_r(v50, v58);
					v60 = bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32));
					v63 = v60;
					break 'b9;
				} else {
					v63 = splat(v13 as u32);
					break 'b9;
				}
			}
			'b14: {
				v64 = any(&v51);
				if v64 {
					'b15: {
						v66 = ceq_r(v32, splat(4u32 as u32));
						v67 = v66;
						v68 = and_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v80 = lda_u64(v28, v68);
							v84 = lda_u32(add64(v80, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v68);
							v88 = bsl_r(v68, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v66);
							v91 = v88;
							break 'b15;
						} else {
							v91 = v66;
							break 'b15;
						}
					}
					'b23: {
						v92 = v91;
						v93 = and_r(v51, v92);
						v94 = bic_r(v51, v92);
						v95 = any(&v93);
						if v95 {
							'b24: {
								v97 = i8b886e29f25be086(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v93, a0, a2, 0u32);
								v98 = ceq_r(v97, R([vdupq_n_u32(0); 2]));
								v99 = v98;
								v100 = and_r(v93, v99);
								v101 = any(&v100);
								if v101 {
									v107 = i8b886e29f25be086(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v100, a0, a2, 1u32);
									v109 = bsl_r(v100, ceq_r(v107, R([vdupq_n_u32(0); 2])), v98);
									v112 = v109;
									break 'b24;
								} else {
									v112 = v98;
									break 'b24;
								}
							}
							v113 = v112;
							v114 = bic_r(v93, v113);
							v116 = bsl_r(v93, bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)), v63);
							v104 = v116;
							break 'b23;
						} else {
							v104 = v63;
							break 'b23;
						}
					}
					v105 = any(&v94);
					if v105 {
						'b29: {
							v120 = orr_r(ceq_r(v32, splat(3u32 as u32)), v66);
							v121 = and_r(v94, v120);
							v122 = bic_r(v94, v120);
							v123 = any(&v121);
							if v123 {
								v126 = i3d8248b5697f07ae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v121, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
								v127 = cgt_r(v126, splat(0u32 as u32));
								v128 = lda_u64(v28, v121);
								v132 = lda_u32(add64(v128, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v121);
								v136 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
								v139 = cne_r(and_r(v127, splat(1)), v136);
								v140 = bic_r(v121, v139);
								v142 = bsl_r(v121, bsl_r(v140, splat(0u32 as u32), splat(1u32 as u32)), v104);
								v145 = v142;
								break 'b29;
							} else {
								v145 = v104;
								break 'b29;
							}
						}
						v146 = any(&v122);
						if v146 {
							v148 = lda_u64(v28, v122);
							v152 = lda_u32(add64(v148, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v122);
							v153 = and_r(v152, splat(255u32 as u32));
							v155 = iaf0a31a2db0fec6b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, a0, add_r(a2, splat(32u32 as u32)));
							v157 = iaf0a31a2db0fec6b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, a0, add_r(a2, splat(48u32 as u32)));
							v158 = i666126ce3a9f4857(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, v153, v155, v157);
							v159 = v158;
							v160 = bic_r(v122, v159);
							v162 = bsl_r(v122, bsl_r(v160, splat(0u32 as u32), splat(1u32 as u32)), v145);
							v72 = v162;
							break 'b14;
						} else {
							v72 = v145;
							break 'b14;
						}
					} else {
						v72 = v104;
						break 'b14;
					}
				} else {
					v72 = v63;
					break 'b14;
				}
			}
			'b20: {
				v73 = ceq_r(v72, splat(1u32 as u32));
				v76 = and_r(v73, ne64(a3, splat64(0u64 as u64)));
				v77 = and_r(v45, v76);
				v78 = any(&v77);
				if v78 {
					v166 = lda_u64(add64(a0, splat64(192u64 as u64)), v77);
					v168 = lda_u32(add64(a0, splat64(200u64 as u64)), v77);
					i4eb10e303d3ba2be(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v77, v166, v168, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
					break 'b20;
				} else {
					break 'b20;
				}
			}
			v172 = bsl_r(v45, v72, v44);
			v55 = v172;
			break 'b8;
		} else {
			v55 = v44;
			break 'b8;
		}
	}
	return v55;
}

/// `sk_rank_put`, called.
pub(super) unsafe fn i3ca829c76eaff532(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v6: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v42: u32;
	let mut v43: R<2>;
	v6 = k;
	v17 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, a1);
	v18 = a0.wrapping_add(51536u64);
	v20 = v17;
	v22 = lo::<2, 4>(shr64(v20, (56u64 as u32) % 64));
	v24 = orr_r(shl64(v20, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v26, v27, v28) = (v6, v24, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v29 = any(&v26);
			if v29 {
				v49 = eq64(and_r(v27, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v50 = and_r(v26, v49);
				v51 = any(&v50);
				if v51 {
					v55 = bsl_w(v50, shl64(v27, (1u64 as u32) % 64), v27);
					v57 = bsl_r(v50, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28) = (v50, v55, v57);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v31 = add_r(v28, splat(1u32 as u32));
		v32 = mul_r(v22, splat(32u32 as u32));
		v34 = clt_r(v31, splat(32u32 as u32));
		v35 = bic_r(v6, v34);
		v38 = sub_r(add_r(v32, bsl_r(v35, splat(32u32 as u32), v31)), splat(1u32 as u32));
		v41 = add64(splat64(v18 as u64), mul64(cat_w(v38, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v42 = (a2 as u32);
		v43 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v6, v38), 4);
		{ let i = words2(v38); stj_u32(v6, add_r(v43, splat(v42 as u32)), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	}
}

