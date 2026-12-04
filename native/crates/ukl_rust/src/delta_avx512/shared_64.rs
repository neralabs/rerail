//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2ce8475c927efc7(cx: Cx) {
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
	i86b14dec61ee0335(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `kept_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2d021c092139322(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<1>;
	let mut v69: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v71: u32;
	let mut v76: R<1>;
	let mut v78: u64;
	let mut v79: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v92: u32;
	let mut v112: R<1>;
	let mut v119: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla(cx.fp as u64 + 8192, 368);
	v25 = fla(cx.fp as u64 + 19968, 368);
	if8d42ebc3be1bcfb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v27 = fla(cx.fp as u64 + 63488, 368);
	cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v2, 368);
	cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v2, 368);
	v30 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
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
						v45 = ib5b33d5351b3ce2b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v41, a0, v23, v33);
						v46 = v45;
						v47 = and_r(v41, v46);
						v48 = any(&v47);
						if v48 {
							v51 = ib5b33d5351b3ce2b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, a0, v22, v33);
							v52 = bsl_r(v47, v51, v45);
							v55 = v52;
							break 'b9;
						} else {
							v55 = v45;
							break 'b9;
						}
					}
					'b14: {
						v57 = ceq_r(v55, R([vdupq_n_u32(0); 1]));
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
													v72 = add_r(splat(a7 as u32), v34);
													v73 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, a0, v22, v33, v71);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, splat64(a6 as u64), v72, splat(v71 as u32), v73);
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
									v76 = add_r(splat(a7 as u32), v34);
									v78 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v79 = mul_r(splat(4u32 as u32), v76);
									{ let i = words1(v79); stj_u32(v59, a5, |j| ((0u64.wrapping_add((v78 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v59, splat64(a6 as u64), v76, a5);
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
									v112 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v34)));
									{ let i = words1(v112); stj_u64(v107, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
						v121 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v41, v24);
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

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2d27a62454c434e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = ied64cc12e35c6142(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `pl_fold`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36d1bb22d2f4f8a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v10: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: u64;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: u64;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v164: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v181: R<1>;
	let mut v183: R<2>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v210: R<2>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v219: R<2>;
	let mut v323: bool;
	let mut v235: bool;
	let mut v223: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v237: R<1>;
	let mut v318: R<1>;
	let mut v338: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v353: R<1>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v285: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v299: R<1>;
	let mut v302: R<2>;
	let mut v305: R<1>;
	let mut v309: R<2>;
	let mut v313: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v382: R<1>;
	let mut v282: R<1>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v383: bool;
	let mut v404: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v468: R<1>;
	let mut v409: bool;
	let mut v473: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v411: R<1>;
	let mut v500: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v524: R<1>;
	let mut v529: R<1>;
	let mut v530: R<2>;
	let mut v531: u32;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v541: R<2>;
	let mut v542: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v445: R<1>;
	let mut v446: u32;
	let mut v447: R<2>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v592: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v603: R<2>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v457: R<1>;
	let mut v609: R<1>;
	v10 = k;
	v44 = (l64(a0)[first(&v10)] as u64);
	v46 = eq64(a0, splat64(v44 as u64));
	v47 = bic_r(v10, v46);
	v48 = (l64(a1)[first(&v10)] as u64);
	v50 = eq64(a1, splat64(v48 as u64));
	v51 = bic_r(v10, v50);
	v52 = orr_r(v47, v51);
	v53 = (l64(a2)[first(&v10)] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v10, v55);
	v57 = orr_r(v52, v56);
	v58 = (l64(a3)[first(&v10)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v10, v60);
	v62 = orr_r(v57, v61);
	v63 = any(&v62);
	if v63 {
		v66 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
		v68 = lda_u32(add64(a1, splat64(488u64 as u64)), v10);
		v73 = lda_u32(add64(a1, cat_w(add_r(v68, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v10);
		v76 = add64(a3, cat_w(add_r(v66, splat(416u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v76, v10, splat(0u32 as u32));
		v81 = lda_u32(add64(a1, cat_w(add_r(v73, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
		v85 = lda_u32(add64(a1, cat_w(add_r(v73, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
		v89 = lda_u32(add64(a1, cat_w(add_r(v73, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
		v93 = lda_u32(add64(a1, cat_w(add_r(v73, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
		v94 = ceq_r(v85, splat(0u32 as u32));
		v95 = v94;
		v96 = bic_r(v10, v95);
		v102 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v89)), splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v96);
		v105 = orr_r(v94, cne_r(v102, splat(0u32 as u32)));
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v106);
		v108 = any(&v107);
		if v108 {
			'b7: {
				v112 = fla(cx.fp as u64 + 9472, 64);
				v113 = fla(cx.fp as u64 + 11520, 64);
				v114 = (l64(a0)[first(&v107)] as u64);
				v116 = eq64(a0, splat64(v114 as u64));
				v117 = bic_r(v107, v116);
				v118 = (l64(a1)[first(&v107)] as u64);
				v120 = eq64(a1, splat64(v118 as u64));
				v121 = bic_r(v107, v120);
				v122 = orr_r(v117, v121);
				v123 = (l64(a2)[first(&v107)] as u64);
				v125 = eq64(a2, splat64(v123 as u64));
				v126 = bic_r(v107, v125);
				v127 = orr_r(v122, v126);
				v128 = (l64(a3)[first(&v107)] as u64);
				v130 = eq64(a3, splat64(v128 as u64));
				v131 = bic_r(v107, v130);
				v132 = orr_r(v127, v131);
				v133 = any(&v132);
				if v133 {
					i1c4fbdddbf84b685(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v107, a0, a1, a2, a3, a4, v73);
					v137 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v107, 64);
					break 'b7;
				} else {
					ic4e3b11a8bc76b1b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v107, v114, v118, v123, v128, a4, v73);
					v141 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v107, 64);
					break 'b7;
				}
			}
			cpy(at((cx.fp as u64 + 9472), iota(0), 64), at((cx.fp as u64 + 11520), iota(0), 64), &v107, 64);
			v145 = add_r(v66, splat(424u32 as u32));
			v149 = lda_u32(add64(a3, cat_w(add_r(v145, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
			v151 = ne64(cat_w(v149, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
			v155 = lda_u32(add64(a3, cat_w(add_r(v145, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
			v156 = add_r(v73, splat(48u32 as u32));
			(v158, v159, v160, v161) = (v107, splat(0u32 as u32), splat64(0u64 as u64), v156);
			'l8: loop {
				'b13: {
					v162 = any(&v158);
					if v162 {
						v166 = clt_r(v159, v93);
						v167 = clt_r(v159, splat(64u32 as u32));
						v169 = and_r(v166, v167);
						v170 = and_r(v158, v169);
						v171 = any(&v170);
						if v171 {
							'b18: {
								v174 = v167;
								v175 = and_r(v170, v174);
								v176 = bic_r(v170, v174);
								v177 = mul_r(splat(4u32 as u32), v159);
								v181 = lda_u32(add64(a3, cat_w(add_r(v145, v177), R([vdupq_n_u32(0); 1]))), v175);
								v183 = bsl_w(v176, splat64(0u64 as u64), cat_w(v181, R([vdupq_n_u32(0); 1])));
								v188 = lda_u32(add64(a3, cat_w(add_r(add_r(v66, splat(680u32 as u32)), v177), R([vdupq_n_u32(0); 1]))), v170);
								v189 = cat_w(v188, R([vdupq_n_u32(0); 1]));
								v191 = lt64(splat64(0u64 as u64), v183);
								v192 = and_r(v170, v191);
								v193 = any(&v192);
								if v193 {
									v196 = add64(v183, v189);
									v198 = v160;
									v199 = add64(v198, v196);
									v201 = lt64(v199, v198);
									v202 = bic_r(v192, v201);
									v204 = bsl_w(v192, bsl_w(v202, v199, splat64(18446744073709551615u64 as u64)), v160);
									v208 = lda_u32(add64(a1, cat_w(add_r(v161, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v192);
									v210 = sx64(v208);
									v214 = lda_u32(add64(a1, cat_w(add_r(v161, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v192);
									v216 = sx64(v214);
									(v232, v233, v234) = (v192, splat(0u32 as u32), splat(4294967295u32 as u32));
									'l17: loop {
										'b30: {
											v235 = any(&v232);
											if v235 {
												v244 = fla(cx.fp as u64 + 9524, 64);
												v245 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
												v246 = clt_r(v233, v245);
												v249 = and_r(v246, ceq_r(v234, splat(4294967295u32 as u32)));
												v250 = and_r(v232, v249);
												v251 = any(&v250);
												if v251 {
													'b40: {
														v254 = fla(cx.fp as u64 + 9496, 64);
														v255 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 64);
														v256 = fla(cx.fp as u64 + 9504, 64);
														v257 = ld_u64(((cx.fp as u64 + 9504)) as *const u8, iota(0), 64);
														v258 = iadac063d3d1f303e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v250, a0, v255, v257, v233);
														v259 = add64(a0, splat64(180u64 as u64));
														v260 = lda_u32(v259, v250);
														v261 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v250, a0, v260, v258, splat(2u32 as u32));
														v262 = eq64(v261, v210);
														v263 = v262;
														v264 = and_r(v250, v263);
														v265 = any(&v264);
														if v265 {
															v268 = lda_u32(v259, v264);
															v269 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v264, a0, v268, v258, splat(3u32 as u32));
															v271 = bsl_r(v264, eq64(v269, v216), v262);
															v274 = v271;
															break 'b40;
														} else {
															v274 = v262;
															break 'b40;
														}
													}
													v275 = v274;
													v276 = and_r(v250, v275);
													v277 = bsl_r(v276, v233, v234);
													v278 = bic_r(v250, v106);
													v279 = any(&v278);
													if v279 {
														v282 = bsl_r(v278, add_r(v233, splat(1u32 as u32)), v233);
														(v232, v233, v234) = (v278, v282, v277);
														continue 'l17;
													} else {
														v237 = v277;
														break 'b30;
													}
												} else {
													v237 = v234;
													break 'b30;
												}
											} else {
												v237 = v234;
												break 'b30;
											}
										}
										v238 = bic_r(v192, v106);
										v240 = cne_r(v237, splat(4294967295u32 as u32));
										v241 = and_r(v238, v240);
										v242 = any(&v241);
										if v242 {
											v285 = add_r(v66, splat(936u32 as u32));
											v289 = add64(a3, cat_w(add_r(v285, mul_r(splat(8u32 as u32), v237)), R([vdupq_n_u32(0); 1])));
											v290 = add_r(v159, splat(1u32 as u32));
											v292 = clt_r(v290, splat(64u32 as u32));
											v293 = and_r(v241, v292);
											v294 = bic_r(v241, v292);
											v299 = lda_u32(add64(a3, cat_w(add_r(v145, mul_r(splat(4u32 as u32), v290)), R([vdupq_n_u32(0); 1]))), v293);
											v302 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v241, bsl_w(v294, splat64(0u64 as u64), cat_w(v299, R([vdupq_n_u32(0); 1]))), 65536u64);
											sta_u64(v289, v241, bsl_w(v241, { let w0 = l64(v302); let w1 = l64(v183); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
											v305 = add_r(v66, splat(1448u32 as u32));
											v309 = add64(a3, cat_w(add_r(v305, mul_r(splat(4u32 as u32), v237)), R([vdupq_n_u32(0); 1])));
											v313 = lda_u32(add64(a1, cat_w(add_r(v161, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v241);
											sta_u32(v309, v241, v313);
											v219 = v204;
											break 'b18;
										} else {
											v219 = v204;
											break 'b18;
										}
									}
								} else {
									v219 = v160;
									break 'b18;
								}
							}
							v223 = lda_u32(add64(a1, cat_w(add_r(v161, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v170);
							v228 = bsl_r(v170, add_r(v161, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v223)))), v161);
							v229 = bic_r(v170, v106);
							v230 = any(&v229);
							if v230 {
								v318 = bsl_r(v229, add_r(v159, splat(1u32 as u32)), v159);
								(v158, v159, v160, v161) = (v229, v318, v219, v228);
								continue 'l8;
							} else {
								v164 = v219;
								break 'b13;
							}
						} else {
							v164 = v160;
							break 'b13;
						}
					} else {
						v164 = v160;
						break 'b13;
					}
				}
				(v321, v322) = (v107, splat(0u32 as u32));
				'l16: loop {
					'b27: {
						v323 = any(&v321);
						if v323 {
							v330 = clt_r(v322, add_r(v93, splat(1u32 as u32)));
							v333 = and_r(v330, clt_r(v322, splat(64u32 as u32)));
							v334 = and_r(v321, v333);
							v335 = any(&v334);
							if v335 {
								v338 = mul_r(splat(4u32 as u32), v322);
								sta_u32(add64(a3, cat_w(add_r(v145, v338), R([vdupq_n_u32(0); 1]))), v334, splat(0u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(add_r(v66, splat(680u32 as u32)), v338), R([vdupq_n_u32(0); 1]))), v334, splat(0u32 as u32));
								v348 = bic_r(v334, v106);
								v349 = any(&v348);
								if v349 {
									v353 = bsl_r(v348, add_r(v322, splat(1u32 as u32)), v322);
									(v321, v322) = (v348, v353);
									continue 'l16;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					'b39: {
						v325 = v151;
						v326 = and_r(v107, v325);
						v327 = any(&v326);
						if v327 {
							sta_u32(add64(a3, cat_w(add_r(v66, splat(420u32 as u32)), R([vdupq_n_u32(0); 1]))), v326, v155);
							sta_u64(add64(a3, cat_w(add_r(v66, splat(408u32 as u32)), R([vdupq_n_u32(0); 1]))), v326, v164);
							break 'b39;
						} else {
							break 'b39;
						}
					}
					'b47: {
						v369 = lda_u32(add64(a3, cat_w(add_r(v66, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
						v371 = ceq_r(v369, splat(0u32 as u32));
						v372 = and_r(v107, v371);
						v373 = bic_r(v107, v371);
						v374 = any(&v372);
						if v374 {
							'b48: {
								v377 = cne_r(v81, splat(4294967295u32 as u32));
								v378 = and_r(v372, v377);
								v379 = any(&v378);
								if v379 {
									v385 = fla(cx.fp as u64 + 15360, 4);
									v386 = fla(cx.fp as u64 + 15616, 4);
									v387 = i8c8d62d33648623e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v378, a0, v112, v81, v385, v386);
									v388 = cne_r(v387, splat(4294967295u32 as u32));
									v389 = v388;
									v390 = and_r(v378, v389);
									v391 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(16 * r))));
									v393 = and_r(v388, cne_r(v391, splat(4294967295u32 as u32)));
									v394 = v393;
									v395 = and_r(v378, v394);
									v396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(16 * r))));
									v397 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
									v400 = bsl_r(v378, and_r(v393, cne_r(v396, v397)), splat(if false { u32::MAX } else { 0 }));
									v403 = v400;
									break 'b48;
								} else {
									v403 = splat(if false { u32::MAX } else { 0 });
									break 'b48;
								}
							}
							v404 = fla(cx.fp as u64 + 15360, 4);
							{ let i = words1(iota(0)); stj_u32(v372, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v407, v408) = (v372, v403);
							'l51: loop {
								'b62: {
									v409 = any(&v407);
									if v409 {
										v417 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
										v418 = fla(cx.fp as u64 + 9524, 64);
										v419 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
										v420 = clt_r(v417, v419);
										v423 = and_r(v420, ceq_r(v408, R([vdupq_n_u32(0); 1])));
										v424 = and_r(v407, v423);
										v425 = any(&v424);
										if v425 {
											'b70: {
												v428 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
												v429 = cne_r(v428, v81);
												v430 = v429;
												v431 = and_r(v424, v430);
												v432 = any(&v431);
												if v432 {
													v435 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
													v436 = ibfda3fd9cd8cfe9f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v431, a0, v112, v435);
													v437 = bsl_r(v431, v436, v429);
													v440 = v437;
													break 'b70;
												} else {
													v440 = v429;
													break 'b70;
												}
											}
											'b82: {
												v441 = v440;
												v442 = and_r(v424, v441);
												v443 = any(&v442);
												if v443 {
													v445 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
													v446 = (((cx.fp as u64 + 15360).wrapping_add(first(&v442) as u64 * 4)) as *const u32).read_unaligned();
													v447 = i976338bd80ecea72(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v442, a0, v112, v446);
													v449 = bsl_r(v442, lt64(splat64(0u64 as u64), v447), v440);
													v452 = v449;
													break 'b82;
												} else {
													v452 = v440;
													break 'b82;
												}
											}
											v453 = bsl_r(v424, v452, v408);
											v454 = bic_r(v424, v106);
											v455 = any(&v454);
											if v455 {
												v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v454, add_r(v457, splat(1u32 as u32)), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v407, v408) = (v454, v453);
												continue 'l51;
											} else {
												v411 = v453;
												break 'b62;
											}
										} else {
											v411 = v408;
											break 'b62;
										}
									} else {
										v411 = v408;
										break 'b62;
									}
								}
								v412 = bic_r(v372, v106);
								v413 = v411;
								v414 = and_r(v412, v413);
								v415 = bsl_r(v414, splat(1u32 as u32), splat(0u32 as u32));
								v382 = v415;
								break 'b47;
							}
						} else {
							v382 = splat(0u32 as u32);
							break 'b47;
						}
					}
					'b54: {
						v383 = any(&v373);
						if v383 {
							v463 = cne_r(v369, splat(4u32 as u32));
							v464 = and_r(v373, v463);
							v465 = any(&v464);
							if v465 {
								v473 = lda_u64(add64(a3, cat_w(add_r(v66, splat(408u32 as u32)), R([vdupq_n_u32(0); 1]))), v464);
								v477 = lda_u64(add64(a3, cat_w(add_r(v66, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v464);
								v478 = v477;
								v482 = lda_u32(add64(a3, cat_w(add_r(v66, splat(420u32 as u32)), R([vdupq_n_u32(0); 1]))), v464);
								v483 = cat_w(v482, R([vdupq_n_u32(0); 1]));
								v484 = v478;
								v486 = lt64(splat64(1u64 as u64), v483);
								v487 = bic_r(v464, v486);
								v489 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v464, v484, bsl_w(v487, splat64(1u64 as u64), v483));
								v491 = lt64(splat64(1u64 as u64), v473);
								v492 = bic_r(v464, v491);
								v493 = bsl_w(v492, splat64(1u64 as u64), v473);
								(v496, v497, v498, v499) = (v464, splat(0u32 as u32), v493, splat(if false { u32::MAX } else { 0 }));
								'l57: loop {
									'b69: {
										v500 = any(&v496);
										if v500 {
											v507 = fla(cx.fp as u64 + 9524, 64);
											v508 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
											v510 = clt_r(v497, v508);
											v511 = and_r(v496, v510);
											v512 = any(&v511);
											if v512 {
												'b79: {
													v515 = ibfda3fd9cd8cfe9f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v511, a0, v112, v497);
													v517 = ceq_r(v515, R([vdupq_n_u32(0); 1]));
													v518 = and_r(v511, v517);
													v519 = bic_r(v511, v518);
													v520 = bic_r(v519, v106);
													v521 = any(&v520);
													if v521 {
														'b83: {
															v524 = add_r(v66, splat(152u32 as u32));
															v529 = lda_u32(add64(a3, cat_w(add_r(v524, mul_r(splat(4u32 as u32), v497)), R([vdupq_n_u32(0); 1]))), v520);
															v530 = cat_w(v529, R([vdupq_n_u32(0); 1]));
															v531 = (words1(v497)[first(&v520)] as u32);
															v532 = i976338bd80ecea72(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v520, a0, v112, v531);
															v533 = lt64(splat64(0u64 as u64), v530);
															v536 = and_r(v533, lt64(v530, v532));
															v537 = and_r(v520, v536);
															v538 = any(&v537);
															if v538 {
																v546 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v537, v498, v532);
																v548 = bsl_w(v537, bsl_w(v537, { let w0 = l64(v546); let w1 = l64(v530); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v498);
																v551 = v548;
																break 'b83;
															} else {
																v551 = v498;
																break 'b83;
															}
														}
														v552 = eq64(v473, splat64(0u64 as u64));
														v553 = v552;
														v554 = and_r(v520, v553);
														v559 = lda_u8(add64(a3, cat_w(add_r(add_r(v66, splat(88u32 as u32)), v497), R([vdupq_n_u32(0); 1]))), v554);
														v562 = and_r(v552, cne_r(v559, splat(0u32 as u32)));
														v563 = v562;
														v564 = and_r(v520, v563);
														v566 = lt64(splat64(1u64 as u64), v530);
														v567 = bic_r(v564, v566);
														v572 = and_r(v562, ge64(v532, mul64(splat64(2u64 as u64), bsl_w(v567, splat64(1u64 as u64), v530))));
														v573 = and_r(v520, v572);
														v574 = bsl_r(v573, splat(if true { u32::MAX } else { 0 }), v499);
														(v541, v542) = (v551, v574);
														break 'b79;
													} else {
														(v541, v542) = (v498, v499);
														break 'b79;
													}
												}
												v543 = bic_r(v511, v106);
												v544 = any(&v543);
												if v544 {
													v577 = bsl_r(v543, add_r(v497, splat(1u32 as u32)), v497);
													(v496, v497, v498, v499) = (v543, v577, v541, v542);
													continue 'l57;
												} else {
													(v502, v503) = (v541, v542);
													break 'b69;
												}
											} else {
												(v502, v503) = (v498, v499);
												break 'b69;
											}
										} else {
											(v502, v503) = (v498, v499);
											break 'b69;
										}
									}
									v504 = bic_r(v464, v106);
									v505 = any(&v504);
									if v505 {
										'b88: {
											v580 = and_r(v504, v325);
											v581 = any(&v580);
											if v581 {
												'b91: {
													v584 = lt64(v489, splat64(250u64 as u64));
													v586 = and_r(v584, ge64(v473, splat64(250u64 as u64)));
													v587 = v586;
													v588 = bic_r(v580, v587);
													v589 = any(&v588);
													if v589 {
														v603 = i4cc07dd432118dc9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v588, 8u64, v489);
														v605 = bsl_r(v588, lt64(v603, v473), v586);
														v608 = v605;
														break 'b91;
													} else {
														v608 = v586;
														break 'b91;
													}
												}
												v609 = bsl_r(v580, v608, v151);
												v592 = v609;
												break 'b88;
											} else {
												v592 = v151;
												break 'b88;
											}
										}
										v593 = v592;
										v594 = and_r(v504, v593);
										v595 = bic_r(v504, v593);
										v596 = bsl_r(v594, splat(2u32 as u32), v382);
										v599 = orr_r(ge64(v502, splat64(250u64 as u64)), v503);
										v600 = and_r(v595, v599);
										v601 = bsl_r(v600, splat(1u32 as u32), v596);
										v468 = v601;
										break 'b54;
									} else {
										v468 = v382;
										break 'b54;
									}
								}
							} else {
								v468 = v382;
								break 'b54;
							}
						} else {
							v468 = v382;
							break 'b54;
						}
					}
					if v108 {
						sta_u32(v76, v107, v468);
						return ;
					} else {
						return ;
					}
				}
			}
		} else {
			return ;
		}
	} else {
		iad4527b33ab845e5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v44, v48, v53, v58, a4);
		return ;
	}
}

/// `ch_single`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36f0dd466864b9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v38: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	v4 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v20 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v21 = if308e6282d16aead(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v23, v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v4, v21, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v9, splat(if v18 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v33 = any(&v23);
			if v33 {
				v42 = cne_r(v24, splat(4294967295u32 as u32));
				v43 = and_r(v23, v42);
				v44 = any(&v43);
				if v44 {
					'b11: {
						v47 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v43, a0, v20, v24, 2u32);
						v48 = bsl_w(v43, v47, v25);
						v49 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v43, a0, v20, v24, 3u32);
						v50 = bsl_w(v43, v49, v26);
						v51 = bsl_r(v43, splat(if false { u32::MAX } else { 0 }), v27);
						v52 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v43, a0, v20, v24, 4u32);
						v54 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
						v57 = eq64(v52, splat64(((v54 as i64)) as u64));
						v58 = and_r(v43, v57);
						v59 = bic_r(v43, v58);
						v60 = bic_r(v59, v28);
						v61 = any(&v60);
						if v61 {
							v64 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v60, a0, v20, v24, 5u32);
							v65 = i253d0639bc91fe91(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v60, a0, a2, a3, v48, v50);
							v66 = if8e659a83e534253(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v60, splat64(a1 as u64), v64, v65);
							v68 = ceq_r(v66, splat(4294967295u32 as u32));
							v69 = and_r(v60, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v29);
							v71 = orr_r(v28, v69);
							v72 = bic_r(v60, v58);
							v73 = bic_r(v72, v71);
							v74 = any(&v73);
							if v74 {
								v85 = i4eafa61c48e5982a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v73, a0, a2, a3, v48, v50, 0u32);
								v87 = ceq_r(v85, splat(4294967295u32 as u32));
								v88 = and_r(v73, v87);
								v89 = bsl_r(v88, splat(if false { u32::MAX } else { 0 }), v70);
								v90 = orr_r(v71, v88);
								v91 = bic_r(v73, v58);
								v92 = bic_r(v91, v90);
								v93 = any(&v92);
								if v93 {
									v96 = cat_w(v85, R([vdupq_n_u32(0); 1]));
									v97 = fla(cx.fp as u64 + 9728, 8);
									v98 = i1491ebf692042eaf(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v92, splat64(a0 as u64), a2, v96, v97);
									v100 = cne_r(v98, splat(1u32 as u32));
									v101 = and_r(v92, v100);
									v102 = bsl_r(v101, splat(if false { u32::MAX } else { 0 }), v89);
									v103 = orr_r(v90, v101);
									v104 = bic_r(v92, v58);
									v105 = bic_r(v104, v103);
									v106 = v30;
									v107 = and_r(v105, v106);
									v108 = ld64n((cx.fp as u64 + 9728) as u64);
									v111 = and_r(v30, ne64(v31, v108));
									v112 = and_r(v105, v111);
									v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v102);
									v114 = orr_r(v103, v112);
									v115 = bic_r(v105, v58);
									v116 = bic_r(v115, v114);
									v117 = bsl_r(v116, splat(if true { u32::MAX } else { 0 }), v32);
									v118 = bsl_r(v116, splat(if true { u32::MAX } else { 0 }), v30);
									v119 = ld64n((cx.fp as u64 + 9728) as u64);
									v120 = bsl_w(v116, v119, v31);
									(v77, v78, v79, v80, v81) = (v114, v113, v118, v120, v117);
									break 'b11;
								} else {
									(v77, v78, v79, v80, v81) = (v90, v89, v30, v31, v32);
									break 'b11;
								}
							} else {
								(v77, v78, v79, v80, v81) = (v71, v70, v30, v31, v32);
								break 'b11;
							}
						} else {
							(v77, v78, v79, v80, v81) = (v28, v29, v30, v31, v32);
							break 'b11;
						}
					}
					v82 = bic_r(v43, v77);
					v83 = any(&v82);
					if v83 {
						v123 = i97e950eb01a85238(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v82, a0, a2, a3, v51, v48, v50);
						v124 = bsl_r(v82, v123, v24);
						(v23, v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v82, v124, v48, v50, v51, v77, v78, v79, v80, v81);
						continue 'l1;
					} else {
						(v35, v36, v37) = (v77, v81, v78);
						break 'b6;
					}
				} else {
					(v35, v36, v37) = (v28, v32, v29);
					break 'b6;
				}
			} else {
				(v35, v36, v37) = (v28, v32, v29);
				break 'b6;
			}
		}
		v38 = bic_r(v4, v35);
		return bsl_r(v38, v36, v37);
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia384f51661950c24(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a2)[first(&v0)] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v34 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v38 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v34)), a4), 1u32);
			v39 = lo::<1, 2>(v38);
			v41 = cne_r(v39, splat(255u32 as u32));
			v42 = bic_r(v0, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i0927504ebd372922(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, a0, a1, a2, a6, a7);
				v50 = bsl_r(v42, v49, v39);
				v47 = v50;
				break 'b5;
			} else {
				v47 = v39;
				break 'b5;
			}
		} else {
			v45 = i27689bd3ca5cdefd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, v23, a3, a4, a5, a6, a7);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

