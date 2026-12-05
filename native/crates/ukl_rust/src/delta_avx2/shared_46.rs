//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91c67bbadb714e02(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = i739ca91fcaa49d09(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		ie26dd7d1eb53d9ea(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((cx.fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = i0ce548eabe6418f2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(818), 56);
	v37 = i4383879b381daa25(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d3d634c8e5dfaf(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v15: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	v0 = k;
	(v10, v11, v12) = (v0, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(v11, v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v30 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v11))));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v11.0[r], vdupq_n_u32(31))))))), v12);
					if v24 {
						v47 = bsl_r(v23, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v23, v47, v43);
						continue 'l1;
					} else {
						v15 = v43;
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
		return v15;
	}
}

/// `consolidate_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91e6123d27ad9322(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ib89291c0dff487b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i920bf0cbde42ba4f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92351c4769d80798(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	'b3: {
		v2 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla((cx.fp as u64).wrapping_add(52736), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
		v23 = fla((cx.fp as u64).wrapping_add(35840), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v26);
		v28 = fla((cx.fp as u64).wrapping_add(25600), 104);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v30);
		v32 = fla((cx.fp as u64).wrapping_add(32768), 64);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v34 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
		v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
		v37 = fla((cx.fp as u64).wrapping_add(28928), 104);
		i898f5127b822d8c5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v31 as u64), v9, v36);
		v39 = fla((cx.fp as u64).wrapping_add(58880), 104);
		cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v2, 104);
		cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v2, 104);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v43 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = bic_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = fla((cx.fp as u64).wrapping_add(25680), 104);
			v52 = ld_u32(((cx.fp as u64).wrapping_add(25680)) as *const u8, iota(0), 104);
			v53 = fla((cx.fp as u64).wrapping_add(25688), 104);
			v54 = ld_u32(((cx.fp as u64).wrapping_add(25688)) as *const u8, iota(0), 104);
			v56 = cgt_r(v54, splat(1u32 as u32));
			v57 = and_r(v48, v56);
			v58 = bic_r(v48, v56);
			v59 = ld_u32(((cx.fp as u64).wrapping_add(25688)) as *const u8, iota(0), 104);
			v62 = bsl_r(v48, mul_r(v52, bsl_r(v58, splat(1u32 as u32), v59)), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v65;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i923db6f744f0592b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = if582bb21a4f42be6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v52 = bsl_r(v28, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21) = (v28, v52, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i923ec11645560da0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i924876af4d26b74a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: R<1>, a8: u64, a9: R<1>, a10: u32) -> R<1> {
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
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v71: u32;
	let mut v81: R<1>;
	let mut v83: u64;
	let mut v84: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v97: u32;
	let mut v117: R<1>;
	let mut v124: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 368);
	v25 = fla((cx.fp as u64).wrapping_add(19968), 368);
	ib95a3b1706bc596c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v27 = fla((cx.fp as u64).wrapping_add(63488), 368);
	cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v2, 368);
	v30 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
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
						v45 = i4b187975a93b44d3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v41, a0, v23, v33);
						v46 = v45;
						v47 = and_r(v41, v46);
						v48 = any(&v47);
						if v48 {
							v51 = i4b187975a93b44d3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, a0, v22, v33);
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
													v72 = add_r(a7, v34);
													v73 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v22, v33);
													v74 = fla((cx.fp as u64).wrapping_add(39680), 80);
													ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v73);
													v76 = fla((cx.fp as u64).wrapping_add(51712), 80);
													cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v59, 80);
													v78 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, v74, v33, splat(v71 as u32));
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, a6, v72, v71, v78);
													if v60 {
														v97 = v71.wrapping_add(1u32);
														if v60 {
															if ((v97 < a3)) {
																v71 = v97;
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
									v81 = add_r(a7, v34);
									v83 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v84 = mul_r(splat(4u32 as u32), v81);
									{ let i = words1(v84); stj_u32(v59, a5, |j| ((0u64.wrapping_add((v83 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v59, a6, v81, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b26: {
								v69 = (a8 != 0u64);
								if v69 {
									v107 = bsl_r(v59, ceq_r(a5, splat(a10 as u32)), splat(if v69 { u32::MAX } else { 0 }));
									v110 = v107;
									break 'b26;
								} else {
									v110 = splat(if v69 { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							'b33: {
								v111 = v110;
								v112 = and_r(v59, v111);
								v113 = any(&v112);
								if v113 {
									v117 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v34)));
									{ let i = words1(v117); stj_u64(v112, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v124 = bsl_r(v59, add_r(v34, splat(1u32 as u32)), v34);
							v65 = v124;
							break 'b14;
						} else {
							v65 = v34;
							break 'b14;
						}
					}
					if v42 {
						v126 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v41, v24);
						v127 = bsl_r(v41, v126, v33);
						(v32, v33, v34) = (v41, v127, v65);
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

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i925af070bc9e84a2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v8: R<1>;
	let mut v16: i32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v36: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v66: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v95: bool;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v97: R<1>;
	let mut v133: R<1>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v122: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v17 = (l64(a0)[first(&v4) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a1)[first(&v4) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			(v33, v34, v35) = (v4, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v36 = any(&v33);
					if v36 {
						v52 = lda_u32(add64(a1, splat64(56u64 as u64)), v33);
						v54 = clt_r(v34, v52);
						v55 = and_r(v33, v54);
						v56 = any(&v55);
						if v56 {
							v59 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, a1, a2, v34);
							v61 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, 0u64, 0u32, v35, v59);
							v62 = bsl_w(v55, v61, v35);
							if v56 {
								v66 = bsl_r(v55, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35) = (v55, v66, v62);
								continue 'l3;
							} else {
								v38 = v62;
								break 'b9;
							}
						} else {
							v38 = v35;
							break 'b9;
						}
					} else {
						v38 = v35;
						break 'b9;
					}
				}
				v39 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v38, 24301u64);
				v40 = lda_u64(a0, v4);
				v42 = lda_u64(add64(v40, splat64(616u64 as u64)), v4);
				v44 = add64(v40, v42);
				v45 = lda_u64(a0, v4);
				v47 = lda_u32(add64(v45, splat64(632u64 as u64)), v4);
				v49 = and_r((lo::<1, 2>(v39)), v47);
				(v69, v70, v71, v72) = (v4, v49, splat(v16 as u32), v8);
				'l12: loop {
					'b16: {
						v76 = { let a = l64(add64(v44, mul64(cat_w(v70, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v69); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v78 = ceq_r(v76, splat(0u32 as u32));
						v79 = and_r(v69, v78);
						v80 = bsl_r(v79, splat((0i64 as i32) as u32), v71);
						v81 = orr_r(v72, v79);
						v82 = bic_r(v69, v81);
						v83 = any(&v82);
						if v83 {
							(v92, v93, v94) = (v82, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l15: loop {
								'b23: {
									v95 = any(&v92);
									if v95 {
										v103 = lda_u32(add64(a1, splat64(56u64 as u64)), v92);
										v106 = and_r(clt_r(v93, v103), v94);
										v107 = and_r(v92, v106);
										v108 = any(&v107);
										if v108 {
											v111 = lda_u64(a0, v107);
											v113 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, v111, sub_r(v76, splat(1u32 as u32)), v93);
											v114 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, a1, a2, v93);
											v116 = bsl_r(v107, eq64(v113, v114), v94);
											v117 = bic_r(v107, v81);
											v118 = any(&v117);
											if v118 {
												v122 = bsl_r(v117, add_r(v93, splat(1u32 as u32)), v93);
												(v92, v93, v94) = (v117, v122, v116);
												continue 'l15;
											} else {
												v97 = v116;
												break 'b23;
											}
										} else {
											v97 = v94;
											break 'b23;
										}
									} else {
										v97 = v94;
										break 'b23;
									}
								}
								v98 = v97;
								v99 = and_r(v82, v98);
								v100 = any(&v99);
								if v100 {
									v125 = lda_u64(a0, v99);
									v126 = ib32c04f33a7d028a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v99, v125, v70);
									v127 = bsl_r(v99, v126, v80);
									v128 = orr_r(v81, v99);
									(v87, v88) = (v128, v127);
									break 'b16;
								} else {
									(v87, v88) = (v81, v80);
									break 'b16;
								}
							}
						} else {
							(v87, v88) = (v81, v80);
							break 'b16;
						}
					}
					v89 = bic_r(v69, v87);
					v90 = any(&v89);
					if v90 {
						v133 = bsl_r(v89, and_r(add_r(v70, splat(1u32 as u32)), v47), v70);
						if v90 {
							(v69, v70, v71, v72) = (v89, v133, v88, v87);
							continue 'l12;
						} else {
							v31 = v88;
							break 'b4;
						}
					} else {
						v31 = v88;
						break 'b4;
					}
				}
			}
		} else {
			v29 = i46d6b2555b98e94c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, v21, a2);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i927634c4d5e1c461(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = i7c736177e7d43cc2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a3, v36);
					v38 = i7c736177e7d43cc2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92795ed862819ee2(cx: Cx) {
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
	i25b960ba9e7593a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xbound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92ad3aee67e08f8c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v74: bool;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v168: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: u64;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: u64;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v331: R<2>;
	let mut v332: u64;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v357: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: u64;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v359: R<1>;
	let mut v377: R<2>;
	let mut v381: R<2>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v24 = (l64(a0)[first(&v1) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(184u64 as u64));
			v31 = lda_u64(v30, v1);
			v32 = add64(a0, splat64(176u64 as u64));
			v33 = lda_u64(v32, v1);
			v37 = lda_u32(add64(v33, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v38 = i12db7c124e0f3a5f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v31, v37);
			v39 = lda_u64(v32, v1);
			v41 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
			v43 = lda_u32(add64(v39, v41), v1);
			v45 = and_r(R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v47 = ceq_r(v38, splat(4294967295u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v48);
			v50 = any(&v49);
			if v50 {
				'b10: {
					v57 = ceq_r(v45, splat(2u32 as u32));
					v58 = and_r(v49, v57);
					v59 = bic_r(v49, v57);
					v60 = any(&v58);
					if v60 {
						'b11: {
							v63 = lda_u64(v30, v58);
							v64 = add64(a0, splat64(208u64 as u64));
							v65 = i5c1d47763806c5bd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v58, v63, v64, v38);
							v67 = cne_r(v65, splat(4294967295u32 as u32));
							v68 = and_r(v58, v67);
							v69 = any(&v68);
							if v69 {
								v76 = fla((cx.fp as u64).wrapping_add(35840), 56);
								cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v64), &v68, 56);
								v78 = fla((cx.fp as u64).wrapping_add(35848), 56);
								v79 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
								v84 = lda_u32(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v65)), R([vdupq_n_u32(0); 1]))), v68);
								v85 = i56ce19fea02987d8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v68, v64, v65);
								v87 = clt_r(v84, v85);
								v88 = bic_r(v68, v87);
								v91 = bsl_r(v68, bsl_r(v88, splat(0u32 as u32), sub_r(v85, v84)), splat(0u32 as u32));
								v92 = orr_r(v48, v68);
								(v95, v96) = (v92, v91);
								break 'b11;
							} else {
								(v95, v96) = (v48, splat(0u32 as u32));
								break 'b11;
							}
						}
						v97 = bic_r(v58, v95);
						v98 = any(&v97);
						if v98 {
							v100 = fla((cx.fp as u64).wrapping_add(35840), 56);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v64), &v97, 56);
							v102 = fla((cx.fp as u64).wrapping_add(35880), 56);
							v103 = ld_u32(((cx.fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
							v104 = cle_r(v103, splat(1u32 as u32));
							v105 = v104;
							v106 = bic_r(v97, v105);
							v107 = fla((cx.fp as u64).wrapping_add(35884), 56);
							v108 = ld_u32(((cx.fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
							v112 = ceq_r(orr_r(v104, ceq_r(v108, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
							v113 = and_r(v97, v112);
							v114 = bsl_r(v113, splat(0u32 as u32), v96);
							v115 = orr_r(v95, v113);
							(v72, v73) = (v114, v115);
							break 'b10;
						} else {
							(v72, v73) = (v96, v95);
							break 'b10;
						}
					} else {
						(v72, v73) = (splat(0u32 as u32), v48);
						break 'b10;
					}
				}
				'b18: {
					v74 = any(&v59);
					if v74 {
						'b19: {
							v118 = add64(a0, splat64(192u64 as u64));
							v119 = lda_u64(v118, v59);
							v120 = lda_u64(v118, v59);
							v122 = lda_u32(add64(a0, splat64(200u64 as u64)), v59);
							v124 = lda_u32(add64(v120, splat64(324u64 as u64)), v59);
							v131 = lda_u32(add64(v119, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v59);
							v133 = i5ad7be2a598208ee(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, a0, v38, v45, v131);
							v134 = lda_u64(v30, v59);
							v136 = i8fc3346da2c033b7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, v134, add64(a0, splat64(208u64 as u64)), v38);
							v138 = cne_r(v136, splat(4294967295u32 as u32));
							v139 = and_r(v59, v138);
							v140 = bic_r(v59, v138);
							v141 = any(&v139);
							if v141 {
								v149 = i11d0c0124493ac2e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, a0, a1, v136);
								v152 = v149;
								break 'b19;
							} else {
								v152 = splat(v12 as u32);
								break 'b19;
							}
						}
						v153 = bsl_r(v140, splat(0u32 as u32), v152);
						v155 = ceq_r(v133, splat(4294967295u32 as u32));
						v156 = and_r(v59, v155);
						v157 = bsl_r(v156, v153, v72);
						v158 = orr_r(v73, v156);
						v159 = bic_r(v59, v158);
						v160 = any(&v159);
						if v160 {
							'b31: {
								v162 = ceq_r(v45, splat(4u32 as u32));
								v163 = v162;
								v164 = and_r(v159, v163);
								v165 = any(&v164);
								if v165 {
									v168 = lda_u64(v30, v164);
									v175 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v164);
									v177 = bsl_r(v164, ceq_r(v175, splat(4294967295u32 as u32)), v162);
									v180 = v177;
									break 'b31;
								} else {
									v180 = v162;
									break 'b31;
								}
							}
							v181 = v180;
							v182 = and_r(v159, v181);
							v183 = bsl_r(v182, splat(0u32 as u32), v157);
							v184 = orr_r(v158, v182);
							v185 = bic_r(v159, v184);
							v186 = any(&v185);
							if v186 {
								'b44: {
									v188 = fla((cx.fp as u64).wrapping_add(10752), 368);
									v189 = fla((cx.fp as u64).wrapping_add(22528), 368);
									v190 = (l64(a0)[first(&v185) & 7] as u64);
									v192 = eq64(a0, splat64(v190 as u64));
									v193 = bic_r(v185, v192);
									v194 = any(&v193);
									if v194 {
										ibeba08aba06e23ae(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, a1, v38, v133);
										v198 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									} else {
										ifd1affbf6739c015(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v190, a1, v38, v133);
										v202 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22528), &v185, 368);
								i333f8871fe7b8dd9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, v188, v38, v136);
								v207 = i00e0e66ecc561dc1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v188);
								v209 = bsl_r(v185, add_r(v207, v153), v183);
								v210 = orr_r(v184, v185);
								(v144, v145) = (v210, v209);
								break 'b18;
							} else {
								(v144, v145) = (v184, v183);
								break 'b18;
							}
						} else {
							(v144, v145) = (v158, v157);
							break 'b18;
						}
					} else {
						(v144, v145) = (v73, v72);
						break 'b18;
					}
				}
				v146 = bic_r(v49, v144);
				v147 = any(&v146);
				if v147 {
					'b30: {
						v212 = lda_u64(v30, v146);
						v213 = mul_r(splat(8u32 as u32), v38);
						v219 = lda_u32(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v146);
						v220 = lda_u64(v30, v146);
						v226 = lda_u32(add64(v220, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v146);
						v227 = i3bb8809bbe597561(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0, v219);
						v228 = lda_u64(v32, v146);
						v230 = lda_u32(add64(v228, v41), v146);
						v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v235 = bic_r(v146, v234);
						v236 = bsl_r(v235, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
						v237 = ia9edb4772d3b8548(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0);
						v238 = add64(a0, splat64(208u64 as u64));
						v239 = ie0e71e62e77d9ce1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, v236, v237);
						v241 = ie0e71e62e77d9ce1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, sub_r(R([vdupq_n_u32(0); 1]), v236), v237);
						v243 = ceq_r(v226, splat(4294967295u32 as u32));
						v244 = and_r(v146, v243);
						v245 = any(&v244);
						if v245 {
							v248 = ceq_r(v219, splat(4294967295u32 as u32));
							v251 = orr_r(v248, ceq_r(v241, R([vdupq_n_u32(0); 1])));
							v252 = and_r(v244, v251);
							v253 = bsl_r(v252, splat(0u32 as u32), v145);
							v254 = orr_r(v144, v252);
							v255 = bic_r(v244, v254);
							v256 = any(&v255);
							if v256 {
								'b38: {
									v264 = fla((cx.fp as u64).wrapping_add(11776), 368);
									v265 = fla((cx.fp as u64).wrapping_add(23552), 368);
									v266 = (l64(a0)[first(&v255) & 7] as u64);
									v268 = eq64(a0, splat64(v266 as u64));
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, a0, v219);
										v274 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									} else {
										i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v266, v219);
										v278 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v255, 368);
								v282 = i00e0e66ecc561dc1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v264);
								v283 = bsl_r(v255, v282, v253);
								v284 = orr_r(v254, v255);
								(v259, v260) = (v284, v283);
								break 'b30;
							} else {
								(v259, v260) = (v254, v253);
								break 'b30;
							}
						} else {
							(v259, v260) = (v144, v145);
							break 'b30;
						}
					}
					v261 = bic_r(v146, v259);
					v262 = any(&v261);
					if v262 {
						'b43: {
							v286 = v239;
							v287 = and_r(v261, v286);
							v288 = bic_r(v261, v286);
							v289 = any(&v287);
							if v289 {
								v292 = i3bb8809bbe597561(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v287, a0, v226);
								v293 = sub_r(v292, v227);
								v296 = v293;
								break 'b43;
							} else {
								v296 = splat(v12 as u32);
								break 'b43;
							}
						}
						v297 = bsl_r(v288, splat(0u32 as u32), v296);
						v298 = ceq_r(v219, splat(4294967295u32 as u32));
						v301 = orr_r(v298, ceq_r(v241, R([vdupq_n_u32(0); 1])));
						v302 = and_r(v261, v301);
						v303 = bsl_r(v302, v297, v260);
						v304 = orr_r(v259, v302);
						v305 = bic_r(v261, v304);
						v306 = any(&v305);
						if v306 {
							(v310, v311) = (v305, v226);
							'l47: loop {
								'b52: {
									v312 = any(&v310);
									if v312 {
										v323 = cne_r(v311, splat(4294967295u32 as u32));
										v326 = and_r(v323, cne_r(v311, v219));
										v327 = and_r(v310, v326);
										v328 = any(&v327);
										if v328 {
											'b57: {
												v331 = fla((cx.fp as u64).wrapping_add(12288), 80);
												v332 = (l64(a0)[first(&v327) & 7] as u64);
												v334 = eq64(a0, splat64(v332 as u64));
												v335 = bic_r(v327, v334);
												v336 = any(&v335);
												if v336 {
													if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, a0, v311);
													v340 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												} else {
													ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, v332, v311);
													v344 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												}
											}
											v348 = ld_u32(((cx.fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
											v349 = bsl_r(v327, v348, v311);
											v350 = bic_r(v327, v304);
											(v310, v311) = (v350, v349);
											continue 'l47;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								}
								v315 = cne_r(v311, v219);
								v316 = and_r(v305, v315);
								v318 = bsl_r(v316, add_r(v297, v227), v303);
								v319 = orr_r(v304, v316);
								v320 = bic_r(v305, v319);
								v321 = any(&v320);
								if v321 {
									(v354, v355, v356) = (v320, v226, v297);
									'l58: loop {
										'b63: {
											v357 = any(&v354);
											if v357 {
												v362 = cne_r(v355, v219);
												v363 = and_r(v354, v362);
												v364 = any(&v363);
												if v364 {
													'b66: {
														v367 = fla((cx.fp as u64).wrapping_add(12288), 80);
														v368 = fla((cx.fp as u64).wrapping_add(14848), 80);
														v369 = (l64(a0)[first(&v363) & 7] as u64);
														v371 = eq64(a0, splat64(v369 as u64));
														v372 = bic_r(v363, v371);
														v373 = any(&v372);
														if v373 {
															if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, a0, v355);
															v377 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														} else {
															ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v369, v355);
															v381 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														}
													}
													cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(14848), &v363, 80);
													v385 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v367);
													v387 = bsl_r(v363, add_r(v356, v385), v356);
													v388 = fla((cx.fp as u64).wrapping_add(12340), 80);
													v389 = ld_u32(((cx.fp as u64).wrapping_add(12340)) as *const u8, iota(0), 80);
													v390 = bsl_r(v363, v389, v355);
													v391 = bic_r(v363, v319);
													(v354, v355, v356) = (v391, v390, v387);
													continue 'l58;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										v359 = bsl_r(v320, v356, v318);
										v54 = v359;
										break 'b5;
									}
								} else {
									v54 = v318;
									break 'b5;
								}
							}
						} else {
							v54 = v303;
							break 'b5;
						}
					} else {
						v54 = v260;
						break 'b5;
					}
				} else {
					v54 = v145;
					break 'b5;
				}
			} else {
				v54 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v52 = i099df15c0aa1c98a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92baad7e19270434(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i932503a7cceed80e(cx: Cx) {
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
	if09a882cc7f8ca44(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i932933706886ed91(cx: Cx, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words1(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `semi_change_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9336cee080246a52(cx: Cx) {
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
	id87c1fd00b50f3d8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i937328be186093af(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = iccc2d282a7d97505(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i9d8bfc0d70f331c7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i7de819f4235580f4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93e6b2b6f90e51f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i9637584f8c867a9d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rel_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9403162b5acd01c2(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9403676859ec8fe0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words1(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `enc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94136ea543843865(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v28: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v10 = fla((cx.fp as u64).wrapping_add(12544), 360);
		v11 = fla((cx.fp as u64).wrapping_add(24064), 248);
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			i72fb49bcbbd1279e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, a0, a2);
			v24 = fla((cx.fp as u64).wrapping_add(61440), 248);
			cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(61440), &v1, 248);
			break 'b3;
		} else {
			ib7a0613eb14068d4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, v12, v16);
			v28 = (cx.fp as u64).wrapping_add(61440);
			cpy(at((cx.fp as u64).wrapping_add(24064), iota(0), 248), [(v28 as u64); 8], &v1, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(12544), iota(0), 360), at((cx.fp as u64).wrapping_add(24064), iota(0), 248), &v1, 248);
	cpy(at((cx.fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), l64(a3), &v1, 104);
	v34 = fla((cx.fp as u64).wrapping_add(12896), 360);
	v35 = lda_u64(a1, v1);
	v37 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v39 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v41 = lda_u32(add64(v35, splat64(36u64 as u64)), v1);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v1, v43);
	{ let i = words1(iota(0)); stj_u32(v1, bsl_r(v44, v37, v39), |j| (((cx.fp as u64).wrapping_add(12896)).wrapping_add(i[j] as u64 * 360)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(32256), 360);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(12544), &v1, 360);
	return ;
}

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i946c35a37d2e14f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v167: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = if0320ad89935f246(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, a1, a3, a5, a6, v48);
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
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, splat(0u32 as u32));
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(v83, v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((cx.fp as u64).wrapping_add(9728), 128);
							v105 = add64(v102, mul64(cat_w(v83, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
							v106 = if0320ad89935f246(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v98, a0, a1, a3, a5, a6, v83);
							sta_u64(v105, v98, v106);
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v113 = bsl_r(v108, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83) = (v108, v113);
								continue 'l16;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v86 = fla((cx.fp as u64).wrapping_add(9728), 128);
				v87 = ib5c7a6c8d54a50c4(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v64, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v86, v48);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v118 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v119 = and_r(v93, v118);
					v121 = bsl_r(v119, ceq_r(v80, R([vdupq_n_u32(0); 1])), v91);
					v122 = orr_r(v92, v119);
					v123 = bic_r(v93, v122);
					v124 = any(&v123);
					if v124 {
						'b30: {
							v128 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v129 = a7;
							v130 = and_r(v123, v129);
							v131 = any(&v130);
							if v131 {
								v135 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v138 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v135), 1);
								v140 = bsl_r(v130, cge_r(v128, v138), a7);
								v143 = v140;
								break 'b30;
							} else {
								v143 = a7;
								break 'b30;
							}
						}
						'b33: {
							v144 = v143;
							v145 = and_r(v123, v144);
							v146 = any(&v145);
							if v146 {
								v150 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v153 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v145, v150), 1);
								v155 = bsl_r(v145, clt_r(v128, v153), v143);
								v158 = v155;
								break 'b33;
							} else {
								v158 = v143;
								break 'b33;
							}
						}
						'b38: {
							v159 = v158;
							v160 = and_r(v123, v159);
							v161 = any(&v160);
							if v161 {
								'b39: {
									v163 = (v29 == 2u32);
									if v163 {
										v170 = bsl_r(v160, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v163 { u32::MAX } else { 0 }));
										v173 = v170;
										break 'b39;
									} else {
										v173 = splat(if v163 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v175 = and_r(v173, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v176 = v175;
									v177 = bic_r(v160, v176);
									v178 = any(&v177);
									if v178 {
										v180 = add_r(splat(v40 as u32), a4);
										v184 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v177, v180), 4);
										v185 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v177, a0, v184);
										v187 = lda_u64(add64(v185, splat64(600u64 as u64)), v177);
										v193 = lda_u32(add64(v185, add64(v187, cat_w(mul_r(splat(4u32 as u32), v128), R([vdupq_n_u32(0); 1])))), v177);
										v195 = bsl_r(v177, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v193.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
										v198 = v195;
										break 'b42;
									} else {
										v198 = v175;
										break 'b42;
									}
								}
								v199 = bsl_r(v160, v198, v158);
								v166 = v199;
								break 'b38;
							} else {
								v166 = v158;
								break 'b38;
							}
						}
						v167 = bsl_r(v123, v166, v121);
						v69 = v167;
						break 'b11;
					} else {
						v69 = v121;
						break 'b11;
					}
				} else {
					v69 = v91;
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

/// `ch_reads_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i947ebbcffbaaa3b0(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v2 = k;
		v6 = (((a0.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v8 = eq64(a1, splat64(((v6 as i64)) as u64));
		v9 = v8;
		v10 = bic_r(v2, v9);
		v11 = any(&v10);
		if v11 {
			v14 = (((a0.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v17 = bsl_r(v10, eq64(a1, splat64(((v14 as i64)) as u64)), v8);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v8;
			break 'b3;
		}
	}
	return v20;
}

/// `i128_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94967fa277feca8a(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64).wrapping_add(3328);
		if v15 {
			v23 = v8;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64).wrapping_add(3336);
		if v15 {
			v29 = v5;
			break 'b11;
		} else {
			v29 = v7;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64).wrapping_add(4096);
	core::ptr::copy((v16 as u64) as *const u8, (v31 as u64) as *mut u8, 16);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v31 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94b902f41ca95cbe(cx: Cx) {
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
	ief6c7c376af159a7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94da69377466ab79(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), l64(a0), &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words1(iota(0)); stj_u64(v0, a1, |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), l64(a5), &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94dd386279dbaff9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words1(v74); stj_u64(v93, mul64(v123, v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94e9160e58d96ba2(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: bool;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v160: R<2>;
	let mut v164: u64;
	let mut v154: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	let mut v171: R<1>;
	let mut v173: u64;
	let mut v174: R<1>;
	let mut v180: u32;
	let mut v184: R<1>;
	let mut v186: u32;
	let mut v189: i64;
	let mut v192: i32;
	let mut v196: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(208u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v36, a0, v39);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<1, 2>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 1]))), v36);
				v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v94 = lda_u32(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 1]))), v86);
				v99 = bsl_r(v86, (lo::<1, 2>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 7] as u64);
			v109 = (words1(v67)[first(&v72) & 7] as u32);
			v110 = (words1(v69)[first(&v72) & 7] as u32);
			ie9919f3602f11460(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, v31, v108, v109, v110, a4, a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v123, v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v139 = (l64(v68)[first(&v127) & 7] as u64);
						v140 = (words1(v67)[first(&v127) & 7] as u32);
						v141 = (words1(v69)[first(&v127) & 7] as u32);
						v142 = i531f16558b584082(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v127, v31, v139, v140, v141, true);
						v143 = (!v142);
						if v143 {
							icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v127, v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v154 = bsl_r(v127, splat(if v143 { u32::MAX } else { 0 }), v70);
					v146 = v154;
					break 'b19;
				} else {
					v146 = v70;
					break 'b19;
				}
			}
			v147 = v146;
			v148 = and_r(v123, v147);
			v149 = any(&v148);
			if v149 {
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v148, v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((cx.fp as u64).wrapping_add(10496), 248);
		v133 = (l64(a0)[first(&v6) & 7] as u64);
		v135 = eq64(a0, splat64(v133 as u64));
		v136 = bic_r(v6, v135);
		v137 = any(&v136);
		if v137 {
			i72fb49bcbbd1279e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, a0, splat64(a1 as u64));
			v160 = fla((cx.fp as u64).wrapping_add(36864), 248);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(36864), &v6, 248);
			break 'b25;
		} else {
			ib7a0613eb14068d4(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v133, a1);
			v164 = (cx.fp as u64).wrapping_add(36864);
			cpy(at((cx.fp as u64).wrapping_add(10496), iota(0), 248), [(v164 as u64); 8], &v6, 248);
			break 'b25;
		}
	}
	'b28: {
		ia16b5b21e1e181cd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, v132, a3, a4, a5, a6);
		v168 = lda_u32(v32, v6);
		v169 = (words1(v168)[first(&v6) & 7] as u32);
		ie0ed1ea42a617a94(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, a0, v169, a1, v120, a3, a4, a5, a6);
		v171 = i147da96fff5f0efa(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, 0u64, 0u32, a4, a5, a6);
		if v124 {
			v173 = a7.wrapping_add(0u64);
			v174 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v123, a8, 1u32, v171, 8u32);
			(((v173 as u64)) as *mut u32).write_unaligned((words1(v174)[last(&v123)] as u32));
			break 'b28;
		} else {
			break 'b28;
		}
	}
	v180 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v180 == 4294967295u32)) {
		return ;
	} else {
		v184 = i147da96fff5f0efa(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, a1, v180, a4, a5, a6);
		if v124 {
			v186 = v117.wrapping_add(216u32);
			v189 = (((v186 & ((!0u32)))) as i64);
			v192 = (((a1.wrapping_add(((v186 as u64))) as u64)) as *const i32).read_unaligned();
			v196 = (v189.wrapping_add((((v192 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			i6a2e8c0e25130b5a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v123, a1, v196.wrapping_add(8u32.wrapping_mul(a3)), v180, v171, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

