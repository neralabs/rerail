//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `kept_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c926cd37ebb3796(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: R<2>, a6: u64, a7: R<2>, a8: u64, a9: R<2>, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v49: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	let mut v81: bool;
	let mut v133: R<2>;
	let mut v83: u32;
	let mut v88: R<2>;
	let mut v90: u64;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v104: u32;
	let mut v124: R<2>;
	let mut v131: R<2>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla((fp as u64).wrapping_add(8192), 384);
	v25 = (fp as u64).wrapping_add(40704);
	v26 = (fp as u64).wrapping_add(96256);
	icdbe312720d96d66(cx, fp.wrapping_add(77824), v2, a0, v22, v25.wrapping_sub(v26));
	v29 = fla((fp as u64).wrapping_add(41008), 384);
	stj_u32(v2, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 384)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(40984), 384);
	stj_u64(v2, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 384)) as *mut u8);
	v34 = fla((fp as u64).wrapping_add(40968), 384);
	stj_u64(v2, a4, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 384)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(40704), 384);
	v37 = fla((fp as u64).wrapping_add(65536), 4);
	v39 = fla((fp as u64).wrapping_add(20480), 4);
	cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(40704), &v2, 384);
	v42 = i94256fa14f289fee(cx, fp.wrapping_add(34304), v2, v24);
	(v44, v45, v46) = (v2, v42, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v47 = any(&v44);
			if v47 {
				v52 = cne_r(v45, splat(4294967295u32 as u32));
				v53 = and_r(v44, v52);
				v54 = any(&v53);
				if v54 {
					'b9: {
						v57 = i699ad5f3b49d2364(cx, fp.wrapping_add(40960), v53, a0, splat(v23 as u32), v45);
						v58 = v57;
						v59 = and_r(v53, v58);
						v60 = any(&v59);
						if v60 {
							v63 = i699ad5f3b49d2364(cx, fp.wrapping_add(40960), v59, a0, splat(v22 as u32), v45);
							v64 = bsl_r(v59, v63, v57);
							v67 = v64;
							break 'b9;
						} else {
							v67 = v57;
							break 'b9;
						}
					}
					'b14: {
						v69 = ceq_r(v67, R([vdupq_n_u32(0); 2]));
						v70 = and_r(v53, v69);
						v71 = bic_r(v53, v70);
						v72 = any(&v71);
						if v72 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v72 {
											if ((0u32 < a3)) {
												v83 = 0u32;
												'l25: loop {
													v84 = add_r(a7, v46);
													v85 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(34304), v71, a0, splat(v22 as u32), v45, splat(v83 as u32));
													i37ed6d8d5388bbf7(cx, fp.wrapping_add(34304), v71, a6, v84, v83, v85);
													if v72 {
														v104 = v83.wrapping_add(1u32);
														if v72 {
															if ((v104 < a3)) {
																v83 = v104;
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
									v88 = add_r(a7, v46);
									v90 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									sta_u32(add64(splat64(a6 as u64), add64(splat64(v90 as u64), mul64(splat64(4u64 as u64), cat_w(v88, R([vdupq_n_u32(0); 2]))))), v71, a5);
									i7b7ecf4721ce8422(cx, fp.wrapping_add(35840), v71, a6, v88, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b26: {
								v81 = (a8 != 0u64);
								if v81 {
									v114 = bsl_r(v71, ceq_r(a5, splat(a10 as u32)), splat(if v81 { u32::MAX } else { 0 }));
									v117 = v114;
									break 'b26;
								} else {
									v117 = splat(if v81 { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							'b33: {
								v118 = v117;
								v119 = and_r(v71, v118);
								v120 = any(&v119);
								if v120 {
									v124 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v46)));
									{ let i = words2(v124); stj_u64(v119, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v131 = bsl_r(v71, add_r(v46, splat(1u32 as u32)), v46);
							v77 = v131;
							break 'b14;
						} else {
							v77 = v46;
							break 'b14;
						}
					}
					if v54 {
						v133 = i94256fa14f289fee(cx, fp.wrapping_add(34304), v53, v24);
						(v44, v45, v46) = (v53, v133, v77);
						continue 'l1;
					} else {
						v49 = v77;
						break 'b6;
					}
				} else {
					v49 = v46;
					break 'b6;
				}
			} else {
				v49 = v46;
				break 'b6;
			}
		}
		return v49;
	}
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c9d1c9865652d8a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i85e04518d080bba0(cx, fp.wrapping_add(1536), v1, v40);
	return;
}

/// `docs_of_docs_of_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6cabc360e1ee1a89(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wv_end_rel`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d02f77bfac2b953(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u32;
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
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	'b5: {
		v1 = k;
		v11 = 0u32;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v1);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
			v38 = ia3072332fb79b6bf(cx, fp.wrapping_add(2560), v1, a0, v37, splat(a4 as u32));
			v39 = i8aebd8cb7b6b32e1(cx, fp.wrapping_add(2560), v1, a0, v37);
			v41 = ceq_r(v39, splat(0u32 as u32));
			v42 = and_r(v1, v41);
			v43 = bic_r(v1, v42);
			v44 = any(&v43);
			if v44 {
				'b8: {
					v50 = i75361b1309177e88(cx, fp.wrapping_add(2560), v43, a0, v38);
					v51 = v50;
					v52 = and_r(v43, v51);
					v53 = bic_r(v43, v51);
					v54 = any(&v52);
					if v54 {
						v60 = lda_u32_o(add64(a0, cat_w(add_r(v38, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v52);
						v62 = add_r(sub_r(v60, splat(1u32 as u32)), splat(0u32 as u32));
						v65 = v62;
						break 'b8;
					} else {
						v65 = splat(v11 as u32);
						break 'b8;
					}
				}
				'b11: {
					v66 = any(&v53);
					if v66 {
						v71 = lda_u32_o(add64(a0, cat_w(add_r(v38, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
						v72 = bsl_r(v53, v71, v65);
						v75 = v72;
						break 'b11;
					} else {
						v75 = v65;
						break 'b11;
					}
				}
				v76 = i7baeab61bf5819cd(cx, fp.wrapping_add(2560), v43, a1, v75);
				v77 = bsl_r(v43, v76, splat(4294967295u32 as u32));
				v48 = v77;
				break 'b5;
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i9d2b6c655e5ba272(cx, fp.wrapping_add(0), v1, v13, v17, v22, a3, a4);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `merge_place_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d036a936176c71c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(56832);
	i9c8e94a77e689ade(cx, fp.wrapping_add(39936), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(8704), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = ia215259217eebe44(cx, fp.wrapping_add(39936), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i6506bd37c82c5674(cx, fp.wrapping_add(39936), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = (fp as u64).wrapping_add(20992);
			v123 = (fp as u64).wrapping_add(59904);
			i1823c025cb38e480(cx, fp.wrapping_add(39936), v6, v51, v66, v69, false, v122.wrapping_sub(v123));
			v127 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v6, v51, v129);
			v131 = (fp as u64).wrapping_add(34816);
			v132 = (fp as u64).wrapping_add(43008);
			id1eaa9e3d22215b1(cx, fp.wrapping_add(39936), v6, v130, v127, v131.wrapping_sub(v132));
			v135 = (((v128 as u64)) as *const u32).read_unaligned();
			v136 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v6, v51, v135);
			v137 = fla((fp as u64).wrapping_add(34816), 64);
			ie49aaf59889c948c(cx, fp.wrapping_add(39936), v6, v121, v137, splat64(v136 as u64), v78, a30, a31, a27);
			return ;
		}
	}
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d242a8de0c53739(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = ibd5d1d0f079a9bbb(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d26466af20a8c4f(cx: Cx) {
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
	i982e0a74367c1919(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d7d57ab796ecb2f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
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
	let mut v29: u64;
	let mut v30: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i32bbc44a1b48177f(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 7] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						v29 = (fp as u64).wrapping_add(6400);
						v30 = (fp as u64).wrapping_add(18432);
						if143cf791fb7c414(cx, fp.wrapping_add(9728), v14, a0, v11, v29.wrapping_sub(v30));
						break 'b8;
					} else {
						v34 = (fp as u64).wrapping_add(6400);
						v35 = (fp as u64).wrapping_add(18432);
						ib96f4408062a99c9(cx, fp.wrapping_add(9728), v14, v22, v11, v34.wrapping_sub(v35));
						break 'b8;
					}
				}
				v39 = i40ad03bfd7bf2886(cx, fp.wrapping_add(9728), v14, a0, a1, v11, v21, a2);
				v40 = bsl_r(v14, v39, v12);
				v19 = v40;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i699ad5f3b49d2364(cx, fp.wrapping_add(0), v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6dbebb58ec35b7c2(cx: Cx) {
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
	i2309f87bdb62513c(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ch_aggregates_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6de50ff03758bfde(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v18: bool;
	let mut v19: u64;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v127: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v117: R<2>;
	let mut v119: u32;
	v2 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v19 = (((a0 as u64)) as *const u64).read_unaligned();
	v21 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v26 = (((v19.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v31 = (((v19.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v26)) as u64))) as u64)) as *const u32).read_unaligned();
	v35 = (((v19.wrapping_add(((v31.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v37, v38, v39, v40) = (v2, 1u32, splat(if v18 { u32::MAX } else { 0 }), v6);
	'l1: loop {
		'b4: {
			v41 = ida32e076385bcec4(cx, fp.wrapping_add(3584), v37, v19, v21, a1, v38);
			if ((v41 == 4294967295u32)) {
				v44 = bsl_r(v37, splat(if false { u32::MAX } else { 0 }), v39);
				v45 = orr_r(v40, v37);
				(v49, v50) = (v45, v44);
				break 'b4;
			} else {
				v47 = any(&v37);
				if v47 {
					v54 = v41.wrapping_add(48u32);
					v58 = (((v19.wrapping_add(((v41.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v47 {
						if ((0u32 < v58)) {
							(v61, v62, v63, v64, v65) = (v37, splat(v54 as u32), v39, v40, 0u32);
							'l15: loop {
								'b20: {
									v66 = add_r(v62, splat(4u32 as u32));
									v69 = ld_u32(base_on(&v61, 0u64.wrapping_add((v19 as u64))), ix_on(v61, v66), 1);
									v70 = add_r(v62, splat(12u32 as u32));
									v73 = ld_u32(base_on(&v61, 0u64.wrapping_add((v19 as u64))), ix_on(v61, v70), 1);
									v75 = ceq_r(and_r(v73, splat(255u32 as u32)), splat(255u32 as u32));
									v78 = and_r(v75, ceq_r(and_r(v69, splat(2147483648u32 as u32)), splat(0u32 as u32)));
									v79 = v78;
									v80 = and_r(v61, v79);
									v81 = any(&v80);
									if v81 {
										'b21: {
											v88 = ceq_r(v69, splat(v35 as u32));
											v89 = v88;
											v90 = bic_r(v80, v89);
											v91 = any(&v90);
											if v91 {
												v111 = (words2(v69)[first(&v90) & 7] as u32);
												v112 = ib1a8ffb34c04d5eb(cx, fp.wrapping_add(3584), v90, a0, v111, v35, true);
												v113 = bsl_r(v90, v112, v88);
												v116 = v113;
												break 'b21;
											} else {
												v116 = v88;
												break 'b21;
											}
										}
										v117 = bsl_r(v80, v116, v78);
										v94 = v117;
										break 'b20;
									} else {
										v94 = v78;
										break 'b20;
									}
								}
								v95 = v94;
								v96 = and_r(v61, v95);
								v97 = bsl_r(v96, splat(if true { u32::MAX } else { 0 }), v63);
								v98 = orr_r(v64, v96);
								v99 = bic_r(v61, v98);
								v100 = add_r(v62, splat(8u32 as u32));
								v103 = ld_u32(base_on(&v99, 0u64.wrapping_add((v19 as u64))), ix_on(v99, v100), 1);
								v108 = bsl_r(v99, add_r(v62, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v103)))), v62);
								v109 = any(&v99);
								if v109 {
									v119 = v65.wrapping_add(1u32);
									if v109 {
										if ((v119 < v58)) {
											(v61, v62, v63, v64, v65) = (v99, v108, v97, v98, v119);
											continue 'l15;
										} else {
											(v49, v50) = (v98, v97);
											break 'b4;
										}
									} else {
										(v49, v50) = (v98, v97);
										break 'b4;
									}
								} else {
									(v49, v50) = (v98, v97);
									break 'b4;
								}
							}
						} else {
							(v49, v50) = (v40, v39);
							break 'b4;
						}
					} else {
						(v49, v50) = (v40, v39);
						break 'b4;
					}
				} else {
					(v49, v50) = (v40, v39);
					break 'b4;
				}
			}
		}
		v51 = bic_r(v37, v49);
		v52 = any(&v51);
		if v52 {
			v127 = v38.wrapping_add(1u32);
			if v52 {
				(v37, v38, v39, v40) = (v51, v127, v50, v49);
				continue 'l1;
			} else {
				return v50;
			}
		} else {
			return v50;
		}
	}
}

/// `wn_heap`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6e0136715591cd3b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v2 = k;
	v10 = fla((fp as u64).wrapping_add(768), 8);
	v12 = (((a0.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	v13 = 384u32.wrapping_add(v12);
	v14 = add_r(a1, splat(8u32 as u32));
	v16 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	v17 = 8u32.wrapping_mul(v16);
	v19 = add_r(add_r(v14, splat(v17 as u32)), splat(12u32 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v19), 1);
	stj_u32(v2, add_r(splat(v13 as u32), v22), |j| (((fp as u64).wrapping_add(768)).wrapping_add(j as u64 * 8)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(772), 8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(772)).wrapping_add(j as u64 * 8)) as *mut u8);
	v27 = fla((fp as u64).wrapping_add(1024), 8);
	cpyb((fp as u64).wrapping_add(1024).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(768), &v2, 8);
	return ;
}

/// `enc_dict`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6e362250ad6737e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v19: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v3 = k;
		v16 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const i64).read_unaligned();
		v19 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v21 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v24 = (fp as u64).wrapping_add(8192);
		v25 = (fp as u64).wrapping_add(17920);
		ia22b85204d4c8760(cx, fp.wrapping_add(15360), v3, v16, v17, v24.wrapping_sub(v25));
		if v19 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v16 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v21 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v23)) {
					v57 = (fp as u64).wrapping_add(13312);
					v58 = a2.wrapping_add(v57);
					core::ptr::copy((v24 as u64) as *const u8, (v58 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v24 as u64)) as *mut u32).write_unaligned(5u32);
					v62 = (fp as u64).wrapping_add(8196);
					(((v62 as u64)) as *mut u32).write_unaligned(v21);
					v64 = (fp as u64).wrapping_add(8200);
					(((v64 as u64)) as *mut u32).write_unaligned(v41);
					v66 = (fp as u64).wrapping_add(8204);
					(((v66 as u64)) as *mut u32).write_unaligned(a1);
					v68 = (fp as u64).wrapping_add(8240);
					(((v68 as u64)) as *mut u64).write_unaligned(v47);
					v70 = (fp as u64).wrapping_add(8248);
					(((v70 as u64)) as *mut u64).write_unaligned(v53);
					v72 = (fp as u64).wrapping_add(13312);
					v73 = a2.wrapping_add(v72);
					core::ptr::copy((v24 as u64) as *const u8, (v73 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v29 = (fp as u64).wrapping_add(13312);
	v30 = a2.wrapping_add(v29);
	core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `rr_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6e47d5d50a6b7dfa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64) {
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
	stj_u64(v1, splat64(a0.wrapping_add(((a1 as u64))) as u64), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 184)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 184);
	stj_u64(v1, splat64(a2.wrapping_add(((a3 as u64))) as u64), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 184)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 184);
	stj_u64(v1, splat64(a5 as u64), |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 184)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 184);
	stj_u64(v1, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 184)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 184);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 184)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 184);
	i83b4914f790fbe2c(cx, fp.wrapping_add(13824), v1, v25, splat64(a4 as u64), add64(v11, splat64(40u64 as u64)));
	v28 = fla((fp as u64).wrapping_add(7680), 184);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 184);
	return ;
}

/// `wv_xfits_but`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6e9b7fff822a414c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v34: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v112: u32;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	v2 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v20 = false;
	v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v26, v27, v28, v29) = (v2, 0u32, splat(if v20 { u32::MAX } else { 0 }), v11);
	'l1: loop {
		'b6: {
			v30 = any(&v26);
			if v30 {
				v37 = add_r(a2, splat(8u32 as u32));
				v40 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v26, v37), 1);
				v42 = clt_r(splat(v27 as u32), v40);
				v43 = and_r(v26, v42);
				v44 = any(&v43);
				if v44 {
					'b9: {
						v49 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27)));
						v50 = add_r(a2, splat(v49 as u32));
						v53 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v43, v50), 1);
						v55 = ceq_r(v53, splat(3u32 as u32));
						v56 = and_r(v43, v55);
						v57 = bic_r(v43, v55);
						v58 = any(&v56);
						if v58 {
							v61 = i16e5fbe44cdb2816(cx, fp.wrapping_add(12288), v56, a0, v24, a3, a4, a5, v27);
							v62 = add_r(v50, splat(4u32 as u32));
							v65 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v56, v62), 1);
							v68 = ie0ba4d27e637fb0c(cx, fp.wrapping_add(12288), v56, a0, v24, a3, a4, a5, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v65.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
							v70 = ne64(v61, v68);
							v71 = and_r(v56, v70);
							v72 = bsl_r(v71, splat(if false { u32::MAX } else { 0 }), v28);
							v73 = orr_r(v29, v71);
							(v76, v77) = (v72, v73);
							break 'b9;
						} else {
							(v76, v77) = (v28, v29);
							break 'b9;
						}
					}
					'b14: {
						v78 = any(&v57);
						if v78 {
							'b15: {
								v80 = cne_r(splat(v27 as u32), a6);
								v81 = v80;
								v82 = and_r(v57, v81);
								v83 = any(&v82);
								if v83 {
									v91 = i8976c389e4975a85(cx, fp.wrapping_add(12288), v82, a0, a1, a2, v27);
									v92 = bsl_r(v82, v91, v80);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v80;
									break 'b15;
								}
							}
							'b20: {
								v96 = v95;
								v97 = and_r(v57, v96);
								v98 = any(&v97);
								if v98 {
									v100 = i16e5fbe44cdb2816(cx, fp.wrapping_add(12288), v97, a0, v24, a3, a4, a5, v27);
									v101 = i65d68da5f7809b68(cx, fp.wrapping_add(12288), v97, a0, a1, a2, v27);
									v103 = bsl_r(v97, ne64(v100, v101), v95);
									v106 = v103;
									break 'b20;
								} else {
									v106 = v95;
									break 'b20;
								}
							}
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v76);
							v110 = orr_r(v77, v108);
							(v86, v87) = (v110, v109);
							break 'b14;
						} else {
							(v86, v87) = (v77, v76);
							break 'b14;
						}
					}
					v88 = bic_r(v43, v86);
					v89 = any(&v88);
					if v89 {
						v112 = v27.wrapping_add(1u32);
						(v26, v27, v28, v29) = (v88, v112, v87, v86);
						continue 'l1;
					} else {
						(v32, v33) = (v86, v87);
						break 'b6;
					}
				} else {
					(v32, v33) = (v29, v28);
					break 'b6;
				}
			} else {
				(v32, v33) = (v29, v28);
				break 'b6;
			}
		}
		v34 = bic_r(v2, v32);
		return bsl_r(v34, splat(if true { u32::MAX } else { 0 }), v33);
	}
}

/// `change_rows_change_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6eaa093b69530950(cx: Cx) {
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
	ibe0bf4da784b0467(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6ebdfac2ecc5b5af(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i6ae7865b0fe9c5fe(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wv_win`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6ecacfc1ea93c695(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64) -> bool {
	let mut v5: R<2>;
	let mut v38: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v58: bool;
	let mut v51: u32;
	let mut v55: u32;
	let mut v56: bool;
	let mut v60: bool;
	let mut v63: bool;
	let mut v65: bool;
	let mut v68: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v78: u32;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u32;
	let mut v93: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v115: u32;
	let mut v120: u64;
	let mut v123: u32;
	let mut v127: u64;
	let mut v133: u32;
	'b3: {
		v5 = k;
		v38 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v38.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v46 = if309c8e2ef9f6961(cx, fp.wrapping_add(4096), v5, a0, v45, a4);
		v47 = i0a9cefb81ca4c027(cx, fp.wrapping_add(4096), v5, a0, v46);
		if ((!v47)) {
			v58 = false;
			break 'b3;
		} else {
			v51 = id8ab8ec48109f12a(cx, fp.wrapping_add(4096), v5, a0, v45);
			if ((v51 == 0u32)) {
				v58 = false;
				break 'b3;
			} else {
				'b8: {
					v55 = if724ef0aeba2bf12(cx, fp.wrapping_add(4096), v5, a0, a1, a2, a3, a4, a5);
					v56 = (v55 != 4294967295u32);
					if v56 {
						v60 = (v55 != 4294967294u32);
						v63 = v60;
						break 'b8;
					} else {
						v63 = v56;
						break 'b8;
					}
				}
				'b11: {
					if v63 {
						v65 = (v55 != 4294967293u32);
						v68 = v65;
						break 'b11;
					} else {
						v68 = v63;
						break 'b11;
					}
				}
				'b14: {
					if v68 {
						v70 = (v55 != 4294967292u32);
						v73 = v70;
						break 'b14;
					} else {
						v73 = v68;
						break 'b14;
					}
				}
				if ((!v73)) {
					v58 = false;
					break 'b3;
				} else {
					v78 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v83 = (((a0.wrapping_add(((v78.wrapping_add(4u32.wrapping_mul(v45)) as u64))) as u64)) as *const u32).read_unaligned();
					v87 = (((a0.wrapping_add(((v83.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
					v91 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v93 = ((v91 & 255u32)).checked_div(4u32).unwrap_or(0);
					v95 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
					v101 = (((a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(v87)).wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					v103 = v95.wrapping_add(184u32.wrapping_mul(v101));
					v107 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					(((a6 as u64)) as *mut u32).write_unaligned((((v107 & 234881024u32)).wrapping_shr(25u32 as u32)));
					v111 = a6.wrapping_add(4u64);
					v115 = (((a0.wrapping_add(((v46.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					(((v111 as u64)) as *mut u32).write_unaligned(v115.wrapping_sub(1u32));
					(((a6.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v91);
					v120 = a6.wrapping_add(12u64);
					v123 = if353219815566b76(cx, fp.wrapping_add(4096), v5, a1, v91.wrapping_sub(1u32).wrapping_add(0u32));
					(((v120 as u64)) as *mut u32).write_unaligned(v123);
					(((a6.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v55);
					v127 = a6.wrapping_add(20u64);
					v133 = (((a0.wrapping_add(((v103.wrapping_add(184u32.wrapping_mul(v93)).wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
					(((v127 as u64)) as *mut u32).write_unaligned(v133);
					v58 = true;
					break 'b3;
				}
			}
		}
	}
	return v58;
}

/// `po_joins`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6ed0cd00af9ba083(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v8: R<4>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i50f095d398b623c6(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `rl_head`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6edc31bc054dc548(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v37 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v34), 1);
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
							v47 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v44), 1);
							v29 = v47;
							break 'b6;
						} else {
							v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v55 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v52), 1);
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v18), 1);
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f11c02db765ad86(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i5b7ad6d9cc2dd407(cx, fp.wrapping_add(3072), v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `xt_full`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f3ef078046539a1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<2>;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	v0 = k;
	v26 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = v26.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
	v30 = (fp as u64).wrapping_add(19456);
	v31 = a11.wrapping_add(v30);
	v32 = v31.wrapping_add(0u64);
	v33 = v26.wrapping_add(0u64);
	core::ptr::copy((v33 as u64) as *const u8, (v32 as u64) as *mut u8, 176);
	v35 = v31.wrapping_add(200u64);
	core::ptr::copy((v28 as u64) as *const u8, (v35 as u64) as *mut u8, 56);
	(((v31.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v31.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v31.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v31.wrapping_add(256u64) as u64)) as *mut u32).write_unaligned(a5);
	(((v31.wrapping_add(260u64) as u64)) as *mut u32).write_unaligned(a6);
	(((v31.wrapping_add(264u64) as u64)) as *mut u32).write_unaligned(a7);
	(((v31.wrapping_add(268u64) as u64)) as *mut u32).write_unaligned(a8);
	(((v31.wrapping_add(272u64) as u64)) as *mut u32).write_unaligned(a9);
	(((v31.wrapping_add(276u64) as u64)) as *mut u32).write_unaligned(a10);
	(((v31.wrapping_add(280u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(288u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f623b3de7173914(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f7130ace36264ec(cx: Cx) {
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
	i4eeb33c62e979435(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `same_cols`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f7b9993985b69c8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<2>, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i99e1724416cc1857(cx, fp.wrapping_add(7680), v15, a0, a1, a2, v16);
				v20 = i8b65cfe230d817dd(cx, fp.wrapping_add(7680), v15, a3, a4, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `k0_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fbc7afee31de93c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: R<4>;
	'b3: {
		v0 = k;
		v14 = mul_r(splat(8u32 as u32), a3);
		v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
		v20 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
		v22 = ie57194e366189d18(cx, fp.wrapping_add(18432), v0, a0, (lo::<2, 4>(v20)));
		v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
		v28 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
		v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
		v34 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
		v36 = ie57194e366189d18(cx, fp.wrapping_add(18432), v0, a0, (lo::<2, 4>(v34)));
		v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
		v42 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
		v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
		v48 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
		v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
		v54 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
		v56 = ie57194e366189d18(cx, fp.wrapping_add(18432), v0, a0, (lo::<2, 4>(v54)));
		v57 = fla((fp as u64).wrapping_add(6400), 184);
		v58 = (l64(v22)[first(&v0) & 7] as u64);
		v60 = eq64(v22, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v36)[first(&v0) & 7] as u64);
		v64 = eq64(v36, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v56)[first(&v0) & 7] as u64);
		v69 = eq64(v56, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = any(&v71);
		if v72 {
			v74 = (fp as u64).wrapping_add(6400);
			v75 = (fp as u64).wrapping_add(26112);
			i8e69dc28d55a2785(cx, fp.wrapping_add(18432), v0, v22, v28, v36, v42, v48, v56, splat64(a2 as u64), v74.wrapping_sub(v75));
			break 'b3;
		} else {
			v79 = (fp as u64).wrapping_add(6400);
			v80 = (fp as u64).wrapping_add(26112);
			i7e43c054f71d18e5(cx, fp.wrapping_add(18432), v0, v58, v28, v62, v42, v48, v67, a2, v79.wrapping_sub(v80));
			break 'b3;
		}
	}
	v84 = fla((fp as u64).wrapping_add(12288), 184);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 184);
	return ;
}

/// `po_free`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fc50643c25d00c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = ic5ec5aaf8a144fc5(cx, fp.wrapping_add(12800), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v20, splat64((0i64 as i64) as u64), o)); }
					v26 = iece8f6b2681c14f8(cx, fp.wrapping_add(12800), v20, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fda99884060a954(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v145: u32;
	let mut v146: u32;
	let mut v147: u32;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v141: u32;
	let mut v209: u32;
	let mut v206: u32;
	let mut v156: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v170: bool;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v203: u32;
	let mut v177: u32;
	let mut v178: u32;
	let mut v204: u32;
	let mut v220: u32;
	let mut v223: u32;
	let mut v185: u32;
	let mut v194: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v233: bool;
	let mut v187: u32;
	let mut v197: u32;
	let mut v236: u32;
	let mut v237: u32;
	let mut v252: u32;
	let mut v253: u64;
	let mut v270: u32;
	let mut v262: u32;
	let mut v291: u32;
	let mut v276: u32;
	let mut v284: u32;
	let mut v297: u32;
	v8 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(40448);
	i9c8e94a77e689ade(cx, fp.wrapping_add(23552), v8, v59.wrapping_sub(v60));
	v63 = fla((fp as u64).wrapping_add(7936), 176);
	v64 = (l64(v63)[first(&v8) & 7] as u64);
	core::ptr::copy((v64 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v66 = ia215259217eebe44(cx, fp.wrapping_add(23552), v8, a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v70 = i6506bd37c82c5674(cx, fp.wrapping_add(23552), v8, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v57) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v87 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 != 0u32);
			if v88 {
				v95 = v88;
				break 'b5;
			} else {
				v92 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v93 = (v92 != 0u32);
				v95 = v93;
				break 'b5;
			}
		}
		if v95 {
			return ;
		} else {
			v100 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(8u32) as u32), a28);
			v105 = (((v84.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v107 = cge_r(v100, splat(v105 as u32));
			v108 = and_r(v8, v107);
			v109 = bic_r(v8, v108);
			v110 = any(&v109);
			if v110 {
				v113 = cne_r(v100, splat(0u32 as u32));
				v114 = and_r(v109, v113);
				v115 = orr_r(v108, v114);
				v116 = bic_r(v109, v115);
				v117 = any(&v116);
				if v117 {
					'b16: {
						v121 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v122 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v116, v59, v121);
						v124 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v125 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v116, v59, v124);
						v126 = (((v77 as u64)) as *const u32).read_unaligned();
						if v117 {
							v149 = v122.wrapping_add(320u64);
							v150 = (((v149 as u64)) as *const u32).read_unaligned();
							if ((0u32 < v150)) {
								(v129, v130, v131, v132) = (0u32, 0u32, 0u32, 0u32);
								'l17: loop {
									'b27: {
										v133 = v122.wrapping_add(324u64);
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										v141 = (((v122.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_mul(v129).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v141.wrapping_shr(28u32 as u32) == 6u32)) {
											v156 = (((v133 as u64)) as *const u32).read_unaligned();
											v163 = (((v122.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v156.wrapping_mul(v129).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v164 = if309c8e2ef9f6961(cx, fp.wrapping_add(23552), v116, v125, v163, v126);
											v168 = (((v125.wrapping_add(((v164.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v169 = v130.wrapping_add(1u32);
											v170 = i0a9cefb81ca4c027(cx, fp.wrapping_add(23552), v116, v125, v164);
											if v170 {
												'b42: {
													v177 = v131.wrapping_add(1u32);
													v178 = v168.wrapping_add(2u32);
													if ((v178 > v132)) {
														v185 = v178;
														break 'b42;
													} else {
														v185 = v132;
														break 'b42;
													}
												}
												v187 = v168.wrapping_sub(1u32).wrapping_add(11u32);
												if ((v187 > v185)) {
													(v173, v174, v175) = (v169, v177, v187);
													break 'b27;
												} else {
													(v173, v174, v175) = (v169, v177, v185);
													break 'b27;
												}
											} else {
												if ((v168 > v132)) {
													(v173, v174, v175) = (v169, v131, v168);
													break 'b27;
												} else {
													(v173, v174, v175) = (v169, v131, v132);
													break 'b27;
												}
											}
										} else {
											(v173, v174, v175) = (v130, v131, v132);
											break 'b27;
										}
									}
									if v117 {
										v194 = v129.wrapping_add(1u32);
										if v117 {
											v197 = (((v149 as u64)) as *const u32).read_unaligned();
											if ((v194 < v197)) {
												(v129, v130, v131, v132) = (v194, v173, v174, v175);
												continue 'l17;
											} else {
												(v145, v146, v147) = (v173, v174, v175);
												break 'b16;
											}
										} else {
											(v145, v146, v147) = (v173, v174, v175);
											break 'b16;
										}
									} else {
										(v145, v146, v147) = (v173, v174, v175);
										break 'b16;
									}
								}
							} else {
								(v145, v146, v147) = (0u32, 0u32, 0u32);
								break 'b16;
							}
						} else {
							(v145, v146, v147) = (0u32, 0u32, 0u32);
							break 'b16;
						}
					}
					'b24: {
						if v117 {
							v209 = 2u32.wrapping_mul(v145);
							if ((16u32 < v209)) {
								v203 = 16u32;
								'l28: loop {
									v204 = v203.wrapping_mul(2u32);
									if v117 {
										if ((v204 < v209)) {
											v203 = v204;
											continue 'l28;
										} else {
											v206 = v204;
											break 'b24;
										}
									} else {
										v206 = v204;
										break 'b24;
									}
								}
							} else {
								v206 = 16u32;
								break 'b24;
							}
						} else {
							v206 = 16u32;
							break 'b24;
						}
					}
					'b41: {
						if ((v146 > 0u32)) {
							v220 = 2u32.wrapping_mul(v146);
							if v117 {
								if ((16u32 < v220)) {
									v236 = 16u32;
									'l55: loop {
										v237 = v236.wrapping_mul(2u32);
										if v117 {
											if ((v237 < v220)) {
												v236 = v237;
												continue 'l55;
											} else {
												v223 = v237;
												break 'b41;
											}
										} else {
											v223 = v237;
											break 'b41;
										}
									}
								} else {
									v223 = 16u32;
									break 'b41;
								}
							} else {
								v223 = 16u32;
								break 'b41;
							}
						} else {
							v223 = 0u32;
							break 'b41;
						}
					}
					v225 = 384u32.wrapping_add(16u32.wrapping_mul(v206));
					v226 = 8u32.wrapping_mul(v147);
					v228 = v225.wrapping_add(v226.wrapping_mul(v206));
					v233 = i82b155760a7a5560(cx, fp.wrapping_add(23552), v116, v85, 4u32, ((v228.wrapping_add(v223.wrapping_mul(16u32.wrapping_add(v226))) as u64)));
					if ((!v233)) {
						return ;
					} else {
						if v117 {
							'b66: {
								v252 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v253 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v116, v59, v252);
								(((v253.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v206);
								(((v253.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v147);
								(((v253.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v223);
								if v117 {
									v270 = 4u32.wrapping_mul(v206);
									if ((0u32 < v270)) {
										v262 = 0u32;
										'l67: loop {
											(((v253.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v262)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
											if v117 {
												v276 = v262.wrapping_add(1u32);
												if v117 {
													if ((v276 < v270)) {
														v262 = v276;
														continue 'l67;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											} else {
												break 'b66;
											}
										}
									} else {
										break 'b66;
									}
								} else {
									break 'b66;
								}
							}
							if v117 {
								v291 = 4u32.wrapping_mul(v223);
								if ((0u32 < v291)) {
									v284 = 0u32;
									'l76: loop {
										(((v253.wrapping_add(((v228.wrapping_add(4u32.wrapping_mul(v284)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v117 {
											v297 = v284.wrapping_add(1u32);
											if v117 {
												if ((v297 < v291)) {
													v284 = v297;
													continue 'l76;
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

/// `sk_label_slot`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fe3182c734a8471(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v42: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = iab5a03801773a859(cx, fp.wrapping_add(2560), v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<2, 4>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fe365b513766df3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ia215259217eebe44(cx, fp.wrapping_add(20480), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v107 = (((v71.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v103, v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				v127 = clt_r(v94, splat(v125 as u32));
				v128 = and_r(v103, v127);
				v129 = any(&v128);
				if v129 {
					v131 = v68.wrapping_add(8u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v133 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v128, v53, v132);
					v134 = (((v131 as u64)) as *const u32).read_unaligned();
					v135 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v128, v53, v134);
					v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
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

