//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `cache_reindex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i982950b989a6362f(cx: Cx, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								ic3c9c5b1021de3fe(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
								continue 'l30;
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
	}
}

/// `merge_encruns_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98355b56eb7b2fa0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = if757e0356cab3d4c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i984d9c23b66beba6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: u32;
	let mut v77: R<2>;
	let mut v79: u32;
	let mut v82: R<2>;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v92: R<1>;
	let mut v95: R<1>;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = mul_r(splat(2u32 as u32), a3);
	v50 = add_r(splat(v46 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(0u32 as u32))));
	v53 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v50), 1);
	sta_u32(a5, v8, v53);
	v55 = lda_u32(a5, v8);
	v56 = fla((cx.fp as u64).wrapping_add(7936), 168);
	i934faf4ddcae8973(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = fla((cx.fp as u64).wrapping_add(25600), 168);
	cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(25600), &v8, 168);
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(7936), iota(0), 168), &v8, 168);
	v61 = add64(a4, splat64(168u64 as u64));
	v62 = lda_u32(a5, v8);
	v66 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v62), splat(0u32 as u32))));
	v69 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v8, v66), 1);
	sta_u64(v61, v8, v69);
	v72 = add64(a4, splat64(176u64 as u64));
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v72, v8, splat64(((v74 as i64)) as u64));
	v77 = add64(a4, splat64(184u64 as u64));
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v77, v8, splat64(((v79 as i64)) as u64));
	v82 = add64(a4, splat64(192u64 as u64));
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v82, v8, splat64(((v84 as i64)) as u64));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v92 = add_r(splat(v89 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32))));
	v95 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v92), 1);
	return v95;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9878a2428fbc1c96(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v38: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v38 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, 0u32, a3);
			v36 = v34.wrapping_add(v35);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `sk_label_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i989b1fd69af54802(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) -> bool {
	let mut v6: R<1>;
	let mut v19: bool;
	let mut v22: bool;
	let mut v25: bool;
	let mut v33: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: i64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: i64;
	let mut v60: u64;
	let mut v65: i64;
	let mut v68: u64;
	let mut v69: i64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: i64;
	let mut v80: i64;
	let mut v84: u64;
	let mut v85: u64;
	'b3: {
		v6 = k;
		v19 = (a1 >= (0i64 as i64));
		if v19 {
			v22 = (((a1 as u64)) < 4294967296u64);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v19;
			break 'b3;
		}
	}
	'b6: {
		if ((!v25)) {
			v33 = false;
			break 'b6;
		} else {
			'b11: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				if ((v30 >= 1024u64)) {
					v35 = a0.wrapping_add(18768u64);
					v36 = if48e2bf030296a06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, a1);
					v41 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
					if ((v41 == (-1i64 as i64))) {
						v33 = false;
						break 'b6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			'b14: {
				i64e93c8b4e15de86(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0);
				v48 = if48e2bf030296a06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, a1);
				v49 = a0.wrapping_add(18768u64);
				v52 = v49.wrapping_add((((v48 as u64)).wrapping_mul(16u64)));
				v53 = v52.wrapping_add(0u64);
				v54 = (((v53 as u64)) as *const i64).read_unaligned();
				if ((v54 == (-1i64 as i64))) {
					(((v53 as u64)) as *mut i64).write_unaligned(a1);
					(((v52.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
					v60 = (((v29 as u64)) as *const u64).read_unaligned();
					(((v29 as u64)) as *mut u64).write_unaligned(v60.wrapping_add(1u64));
					break 'b14;
				} else {
					v65 = (((v52.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
					if ((v65 == (0i64 as i64))) {
						v84 = a0.wrapping_add(72u64);
						v85 = (((v84 as u64)) as *const u64).read_unaligned();
						(((v84 as u64)) as *mut u64).write_unaligned(v85.wrapping_sub(1u64));
						break 'b14;
					} else {
						break 'b14;
					}
				}
			}
			v68 = v52.wrapping_add(8u64);
			v69 = (((v68 as u64)) as *const i64).read_unaligned();
			v70 = (v69 as u64);
			v71 = a0.wrapping_add(64u64);
			v73 = 2u64.wrapping_mul(v70).wrapping_mul(a2);
			v75 = v73.wrapping_add(a2.wrapping_mul(a2));
			v76 = (((v71 as u64)) as *const u64).read_unaligned();
			(((v71 as u64)) as *mut u64).write_unaligned(v76.wrapping_add(v75));
			v79 = (a2 as i64);
			v80 = (((v68 as u64)) as *const i64).read_unaligned();
			(((v68 as u64)) as *mut i64).write_unaligned(v80.wrapping_add(v79));
			v33 = true;
			break 'b6;
		}
	}
	return v33;
}

/// `delta_group_scan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98af71254c6699dc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v35: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	'b4: {
		v0 = k;
		v8 = 0u32;
		if ((0u32 < a2)) {
			(v12, v13, v14) = (0u32, splat(v8 as u32), splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v15 = add_r(splat(v12 as u32), a3);
					v17 = clt_r(v15, splat(a2 as u32));
					v18 = and_r(v0, v17);
					v19 = bic_r(v0, v17);
					v21 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v15));
					v23 = add64(splat64(a0 as u64), cat_w(v21, R([vdupq_n_u32(0); 1])));
					v24 = ld_u32(base_on(&v18, 0u64.wrapping_add((a0 as u64))), ix_on(v18, v21), 1);
					v26 = bsl_r(v19, splat(0u32 as u32), bsl_r(v18, v24, v13));
					v27 = fla((cx.fp as u64).wrapping_add(2560), 8);
					v28 = fla((cx.fp as u64).wrapping_add(2816), 8);
					ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, v26, a3, a4, a5);
					v30 = fla((cx.fp as u64).wrapping_add(6656), 8);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(6656), &v0, 8);
					cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(2816), &v0, 8);
					v33 = any(&v18);
					if v33 {
						v39 = ld_u32(((cx.fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words1(v21); stj_u32(v18, add_r(v14, v39), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v44 = fla((cx.fp as u64).wrapping_add(2564), 8);
				v45 = ld_u32(((cx.fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v46 = add_r(v14, v45);
				v47 = any(&v0);
				if v47 {
					v49 = v12.wrapping_add(a4);
					if v47 {
						if ((v49 < a2)) {
							(v12, v13, v14) = (v49, v26, v46);
							continue 'l3;
						} else {
							v35 = v46;
							break 'b4;
						}
					} else {
						v35 = v46;
						break 'b4;
					}
				} else {
					v35 = v46;
					break 'b4;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v35;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98b3388de3986c5d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v70: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v163: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v184: u32;
	let mut v187: u32;
	let mut v191: u32;
	let mut v195: u32;
	let mut v219: R<1>;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v211: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v222: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: u32;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v231: bool;
	let mut v232: R<1>;
	let mut v235: u32;
	let mut v263: u32;
	let mut v268: u32;
	let mut v272: u32;
	let mut v273: R<1>;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v296: u32;
	let mut v297: R<1>;
	let mut v280: u32;
	let mut v299: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v288: u32;
	let mut v316: u32;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v344: u32;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v346: u32;
	let mut v350: u32;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v325: bool;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v330: u64;
	let mut v331: u32;
	let mut v386: u32;
	let mut v389: u32;
	let mut v393: u32;
	let mut v397: u32;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v336: u32;
	let mut v367: u32;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v425: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v427: bool;
	let mut v575: R<1>;
	let mut v576: u32;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v559: u32;
	let mut v595: u32;
	let mut v598: u32;
	let mut v602: u32;
	let mut v606: u32;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: bool;
	let mut v430: R<1>;
	let mut v431: u32;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v645: R<1>;
	let mut v646: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v651: u64;
	let mut v653: i64;
	let mut v654: R<2>;
	let mut v656: i32;
	let mut v658: u32;
	let mut v661: i64;
	let mut v662: R<2>;
	let mut v664: u32;
	let mut v665: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v624: R<1>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v678: bool;
	let mut v445: u32;
	let mut v449: u32;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v680: bool;
	let mut v1077: u64;
	let mut v1079: u32;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: bool;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v1030: u32;
	let mut v1087: u64;
	let mut v464: R<1>;
	let mut v469: u32;
	let mut v683: R<1>;
	let mut v684: u32;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v472: R<1>;
	let mut v476: R<1>;
	let mut v474: R<1>;
	let mut v696: u32;
	let mut v701: u32;
	let mut v705: u32;
	let mut v706: u32;
	let mut v710: u32;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v477: R<1>;
	let mut v718: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v725: R<1>;
	let mut v730: u32;
	let mut v527: u32;
	let mut v531: u32;
	let mut v532: bool;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v741: R<1>;
	let mut v744: R<1>;
	let mut v733: R<1>;
	let mut v737: R<1>;
	let mut v735: R<1>;
	let mut v546: R<1>;
	let mut v543: bool;
	let mut v544: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v551: u32;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: bool;
	let mut v738: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v549: R<1>;
	let mut v753: u64;
	let mut v754: u32;
	let mut v769: R<1>;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v772: bool;
	let mut v766: R<1>;
	let mut v767: bool;
	let mut v801: bool;
	let mut v774: R<1>;
	let mut v1022: u32;
	let mut v805: R<1>;
	let mut v808: R<1>;
	let mut v775: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v789: u64;
	let mut v790: u32;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: u32;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v844: R<1>;
	let mut v845: bool;
	let mut v821: u32;
	let mut v828: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v825: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v870: R<1>;
	let mut v859: bool;
	let mut v832: u32;
	let mut v871: bool;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: u32;
	let mut v978: R<1>;
	let mut v882: u32;
	let mut v883: u32;
	let mut v884: bool;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v966: R<1>;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v1014: R<1>;
	let mut v1016: R<2>;
	let mut v1017: R<1>;
	let mut v898: R<1>;
	let mut v895: bool;
	let mut v896: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v986: R<1>;
	let mut v987: u32;
	let mut v988: u32;
	let mut v989: bool;
	let mut v990: R<1>;
	let mut v993: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v912: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v997: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v913: bool;
	let mut v1006: u32;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: bool;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v929: R<1>;
	let mut v930: bool;
	let mut v933: R<1>;
	let mut v935: R<1>;
	v28 = k;
	v58 = 0u32;
	v70 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				'b17: {
					v161 = (cx.fp as u64).wrapping_add(26624);
					icff40814113aaee5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
					v163 = (cx.fp as u64).wrapping_add(59904);
					core::ptr::copy((v163 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
					v166 = (((v161.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
					v170 = i409ae13297ac7cd4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
					v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v177 = v169.wrapping_add(504u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					if v158 {
						if ((0u32 < v170)) {
							(v181, v182) = (0u32, splat(v58 as u32));
							'l18: loop {
								'b28: {
									v184 = 1200u32.wrapping_add(16u32.wrapping_mul(v181));
									v187 = (((v169.wrapping_add(((v184 as u64))) as u64)) as *const u32).read_unaligned();
									v191 = (((v169.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v195 = (((v169.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v195 == 0u32)) {
										if ((v191 > 0u32)) {
											v211 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v187)) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = (((v169.wrapping_add(((v211.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v216 = (v215 != 0u32);
											if v216 {
												v231 = i06550a3b0b7c5cad(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v169, v211);
												v232 = bsl_r(v157, splat(if v231 { u32::MAX } else { 0 }), splat(if v216 { u32::MAX } else { 0 }));
												v219 = v232;
												break 'b28;
											} else {
												v219 = splat(if v216 { u32::MAX } else { 0 });
												break 'b28;
											}
										} else {
											v219 = splat(if false { u32::MAX } else { 0 });
											break 'b28;
										}
									} else {
										v219 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v222 = v169.wrapping_add(((v184.wrapping_add(8u32) as u64)));
								v223 = v219;
								v224 = and_r(v157, v223);
								v225 = bic_r(v157, v223);
								v227 = bsl_r(v225, splat(0u32 as u32), bsl_r(v224, splat(1u32 as u32), v182));
								v228 = (words1(v227)[first(&v157) & 7] as u32);
								(((v222 as u64)) as *mut u32).write_unaligned(v228);
								if v158 {
									v235 = v181.wrapping_add(1u32);
									if v158 {
										if ((v235 < v170)) {
											(v181, v182) = (v235, v227);
											continue 'l18;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				'b25: {
					if v158 {
						if ((0u32 < v170)) {
							(v243, v244, v245) = (0u32, splat(v58 as u32), splat(if v70 { u32::MAX } else { 0 }));
							'l29: loop {
								'b45: {
									v247 = 1200u32.wrapping_add(16u32.wrapping_mul(v243));
									v250 = v169.wrapping_add(((v247.wrapping_add(8u32) as u64)));
									v251 = (((v250 as u64)) as *const u32).read_unaligned();
									if ((((v251 & 1u32)) != 0u32)) {
										v263 = (((v169.wrapping_add(((v247 as u64))) as u64)) as *const u32).read_unaligned();
										v268 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v263)) as u64))) as u64)) as *const u32).read_unaligned();
										v272 = (((v169.wrapping_add(((v268.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v273 = bsl_r(v157, splat(v272 as u32), v244);
										v274 = v272;
										v275 = i31554fa0fdc4d050(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v157, v169, v170, v176, v274, v274);
										v276 = bsl_r(v157, splat(if v275 { u32::MAX } else { 0 }), v245);
										v277 = v275;
										if v277 {
											v280 = (((v250 as u64)) as *const u32).read_unaligned();
											(((v250 as u64)) as *mut u32).write_unaligned(((v280 | 2u32)));
											(v285, v286) = (v273, v276);
											break 'b45;
										} else {
											(v285, v286) = (v273, v276);
											break 'b45;
										}
									} else {
										(v285, v286) = (v244, v245);
										break 'b45;
									}
								}
								if v158 {
									v288 = v243.wrapping_add(1u32);
									if v158 {
										if ((v288 < v170)) {
											(v243, v244, v245) = (v288, v285, v286);
											continue 'l29;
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
					} else {
						break 'b25;
					}
				}
				'b40: {
					if v158 {
						if ((0u32 < v170)) {
							(v296, v297) = (0u32, splat(if v70 { u32::MAX } else { 0 }));
							'l46: loop {
								'b60: {
									v299 = 1200u32.wrapping_add(16u32.wrapping_mul(v296));
									v303 = (((v169.wrapping_add(((v299.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v304 = (v303 == 0u32);
									if v304 {
										v316 = (((v169.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = bsl_r(v157, splat(if ((v316 > 0u32)) { u32::MAX } else { 0 }), splat(if v304 { u32::MAX } else { 0 }));
										v321 = v318;
										break 'b60;
									} else {
										v321 = splat(if v304 { u32::MAX } else { 0 });
										break 'b60;
									}
								}
								'b75: {
									v322 = bsl_r(v157, v321, v297);
									v323 = (words1(v322)[first(&v157) & 7] != 0);
									if v323 {
										v325 = ifc154baf5920aa0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v169, v170, v176, v296);
										if v325 {
											v330 = v169.wrapping_add(((v299.wrapping_add(8u32) as u64)));
											v331 = (((v330 as u64)) as *const u32).read_unaligned();
											(((v330 as u64)) as *mut u32).write_unaligned(((v331 | 8u32)));
											break 'b75;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								}
								if v158 {
									v336 = v296.wrapping_add(1u32);
									if v158 {
										if ((v336 < v170)) {
											(v296, v297) = (v336, v322);
											continue 'l46;
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								} else {
									break 'b40;
								}
							}
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b57: {
					if v158 {
						if ((0u32 < v170)) {
							v344 = 0u32;
							'l61: loop {
								'b76: {
									v346 = 1200u32.wrapping_add(16u32.wrapping_mul(v344));
									v350 = (((v169.wrapping_add(((v346.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((((v350 & 8u32)) != 0u32)) {
										(((v169.wrapping_add(((v346.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b76;
									} else {
										break 'b76;
									}
								}
								if v158 {
									v367 = v344.wrapping_add(1u32);
									if v158 {
										if ((v367 < v170)) {
											v344 = v367;
											continue 'l61;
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
					} else {
						break 'b57;
					}
				}
				'b72: {
					if v158 {
						if ((0u32 < v170)) {
							(v375, v376, v377, v378, v379, v380, v381, v382, v383, v384) = (v157, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v70 { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l77: loop {
								'b92: {
									v386 = 1200u32.wrapping_add(16u32.wrapping_mul(v376));
									v389 = (((base_on(&v375, (v169.wrapping_add(((v386 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v393 = (((base_on(&v375, (v169.wrapping_add(((v386.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v397 = (((base_on(&v375, (v169.wrapping_add(((v386.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v397 != 0u32)) {
										(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
										break 'b92;
									} else {
										v425 = any(&v375);
										if v425 {
											v427 = i48d3091e30572c3d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v375, v169, v170, v176, v376);
											if v425 {
												if ((0u32 < v393)) {
													(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v375, 0u32, v377, v378, v379, v380, v381, v382, v383, v384);
													'l119: loop {
														'b132: {
															v445 = (((base_on(&v430, (v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v389.wrapping_add(v431))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v449 = (((base_on(&v430, (v169.wrapping_add(((v445.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v449 == 0u32)) {
																v457 = bsl_r(v430, splat(0u32 as u32), v432);
																(v461, v462) = (v457, v433);
																break 'b132;
															} else {
																if ((v449 == 2u32)) {
																	v464 = bsl_r(v430, splat(3u32 as u32), v432);
																	(v461, v462) = (v464, v433);
																	break 'b132;
																} else {
																	'b147: {
																		v469 = (((base_on(&v430, (v169.wrapping_add(((v445.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		if ((v469 == 4294967295u32)) {
																			v472 = bsl_r(v430, splat(1u32 as u32), v433);
																			v476 = v472;
																			break 'b147;
																		} else {
																			v474 = bsl_r(v430, splat(2u32 as u32), v433);
																			v476 = v474;
																			break 'b147;
																		}
																	}
																	v477 = bsl_r(v430, v476, v432);
																	(v461, v462) = (v477, v476);
																	break 'b132;
																}
															}
														}
														'b146: {
															if v427 {
																v480 = bsl_r(v430, ceq_r(v461, splat(3u32 as u32)), splat(if v427 { u32::MAX } else { 0 }));
																v483 = v480;
																break 'b146;
															} else {
																v483 = splat(if v427 { u32::MAX } else { 0 });
																break 'b146;
															}
														}
														'b157: {
															v484 = v483;
															v485 = and_r(v430, v484);
															v486 = bic_r(v430, v485);
															v487 = bic_r(v486, v156);
															v488 = any(&v487);
															if v488 {
																'b164: {
																	v491 = ceq_r(v461, splat(0u32 as u32));
																	v492 = and_r(v487, v491);
																	v493 = bic_r(v487, v491);
																	v495 = bsl_r(v492, add_r(v434, splat(1u32 as u32)), v434);
																	v497 = ceq_r(v461, splat(1u32 as u32));
																	v498 = and_r(v493, v497);
																	v499 = bic_r(v493, v497);
																	v501 = bsl_r(v498, add_r(v435, splat(1u32 as u32)), v435);
																	v502 = ceq_r(v461, splat(2u32 as u32));
																	v503 = v502;
																	v504 = and_r(v499, v503);
																	v505 = bic_r(v499, v503);
																	v507 = bsl_r(v504, add_r(v436, splat(1u32 as u32)), v436);
																	v509 = bsl_r(v505, add_r(v437, splat(1u32 as u32)), v437);
																	v510 = and_r(v487, v503);
																	v511 = any(&v510);
																	if v511 {
																		'b169: {
																			v527 = (((v169.wrapping_add(((v445.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v531 = (((v169.wrapping_add(((v445.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v532 = (v527 == v531);
																			if v532 {
																				v546 = splat(if v532 { u32::MAX } else { 0 });
																				break 'b169;
																			} else {
																				v543 = i31554fa0fdc4d050(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v510, v169, v170, v176, v527, v531);
																				v544 = bsl_r(v510, splat(if v543 { u32::MAX } else { 0 }), splat(if v532 { u32::MAX } else { 0 }));
																				v546 = v544;
																				break 'b169;
																			}
																		}
																		v547 = bsl_r(v510, v546, v438);
																		v548 = (words1(v547)[first(&v510) & 7] != 0);
																		v549 = bsl_r(v510, splat(if v548 { u32::MAX } else { 0 }), v502);
																		(v535, v536) = (v549, v547);
																		break 'b164;
																	} else {
																		(v535, v536) = (v502, v438);
																		break 'b164;
																	}
																}
																v537 = v535;
																v538 = and_r(v487, v537);
																v540 = bsl_r(v538, add_r(v439, splat(1u32 as u32)), v439);
																(v514, v515, v516, v517, v518, v519) = (v495, v501, v507, v509, v536, v540);
																break 'b157;
															} else {
																(v514, v515, v516, v517, v518, v519) = (v434, v435, v436, v437, v438, v439);
																break 'b157;
															}
														}
														v520 = bic_r(v430, v156);
														v521 = any(&v520);
														if v521 {
															v551 = v431.wrapping_add(1u32);
															if v521 {
																if ((v551 < v393)) {
																	(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v520, v551, v461, v462, v514, v515, v516, v517, v518, v519);
																	continue 'l119;
																} else {
																	(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
																	break 'b92;
																}
															} else {
																(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
																break 'b92;
															}
														} else {
															(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
															break 'b92;
														}
													}
												} else {
													(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
													break 'b92;
												}
											} else {
												(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
												break 'b92;
											}
										} else {
											(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
											break 'b92;
										}
									}
								}
								v421 = bic_r(v375, v156);
								v422 = any(&v421);
								if v422 {
									v559 = v376.wrapping_add(1u32);
									if v422 {
										if ((v559 < v170)) {
											(v375, v376, v377, v378, v379, v380, v381, v382, v383, v384) = (v421, v559, v413, v414, v415, v416, v417, v418, v419, v420);
											continue 'l77;
										} else {
											(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
											break 'b72;
										}
									} else {
										(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
										break 'b72;
									}
								} else {
									(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
									break 'b72;
								}
							}
						} else {
							(v400, v401, v402, v403, v404) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b72;
						}
					} else {
						(v400, v401, v402, v403, v404) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b72;
					}
				}
				v405 = bic_r(v157, v156);
				v406 = any(&v405);
				if v406 {
					'b97: {
						v568 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v400));
						v570 = add_r(v568, mul_r(splat(4u32 as u32), v401));
						v572 = add_r(v570, mul_r(splat(4u32 as u32), v402));
						if v406 {
							if ((0u32 < v170)) {
								(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v405, 0u32, splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v70 { u32::MAX } else { 0 }), splat(0u32 as u32), v403, splat(0u32 as u32), splat(0u32 as u32));
								'l106: loop {
									'b120: {
										v595 = 1200u32.wrapping_add(16u32.wrapping_mul(v576));
										v598 = (((base_on(&v575, (v169.wrapping_add(((v595 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v602 = (((base_on(&v575, (v169.wrapping_add(((v595.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v606 = (((base_on(&v575, (v169.wrapping_add(((v595.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v606 != 0u32)) {
											v645 = bsl_r(v575, add_r(v577, splat(1u32 as u32)), v577);
											v646 = (cx.fp as u64).wrapping_add(45568);
											if any(&v575) { core::ptr::copy((v94 as u64) as *const u8, (v646 as u64) as *mut u8, 176); }
											v648 = i3002f9cd48532301(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v166, v576);
											v649 = (cx.fp as u64).wrapping_add(51968);
											if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v648);
											v651 = (cx.fp as u64).wrapping_add(64000);
											if any(&v575) { core::ptr::copy((v651 as u64) as *const u8, (v649 as u64) as *mut u8, 80); }
											v653 = i4b91373c10531201(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v649, v576, 0u32);
											v654 = bsl_w(v575, splat64(v653 as u64), v578);
											v656 = (words1((lo::<1, 2>(v654)))[first(&v575) & 7] as i32);
											if any(&v575) { core::ptr::copy((v94 as u64) as *const u8, (v646 as u64) as *mut u8, 176); }
											v658 = i3002f9cd48532301(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v166, v576);
											if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v658);
											if any(&v575) { core::ptr::copy((v651 as u64) as *const u8, (v649 as u64) as *mut u8, 80); }
											v661 = i4b91373c10531201(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v649, v576, 1u32);
											v662 = bsl_w(v575, splat64(v661 as u64), v579);
											v664 = (words1((lo::<1, 2>(v662)))[first(&v575) & 7] as u32);
											v665 = ceq_r(v580, splat(0u32 as u32));
											v667 = orr_r(v665, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v656 as u32).0[r]), vreinterpretq_s32_u32(v581.0[r])))));
											v668 = ceq_r(splat(v656 as u32), v581);
											v672 = orr_r(v667, and_r(v668, clt_r(splat(v664 as u32), v582)));
											v673 = and_r(v575, v672);
											v674 = bsl_r(v673, splat(v656 as u32), v581);
											v675 = bsl_r(v673, splat(v664 as u32), v582);
											v676 = bsl_r(v673, splat(v606 as u32), v580);
											(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v645, v654, v662, v676, v674, v675, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
											break 'b120;
										} else {
											v678 = any(&v575);
											if v678 {
												v680 = i48d3091e30572c3d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v575, v169, v170, v176, v576);
												if v678 {
													if ((0u32 < v602)) {
														(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695) = (v575, 0u32, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
														'l145: loop {
															'b152: {
																v696 = v598.wrapping_add(v684);
																v701 = (((base_on(&v683, (v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v696)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v705 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v706 = v701.wrapping_add(48u32);
																v710 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((v710 == 0u32)) {
																	v718 = bsl_r(v683, splat(0u32 as u32), v685);
																	(v722, v723) = (v718, v686);
																	break 'b152;
																} else {
																	if ((v710 == 2u32)) {
																		v725 = bsl_r(v683, splat(3u32 as u32), v685);
																		(v722, v723) = (v725, v686);
																		break 'b152;
																	} else {
																		'b168: {
																			v730 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			if ((v730 == 4294967295u32)) {
																				v733 = bsl_r(v683, splat(1u32 as u32), v686);
																				v737 = v733;
																				break 'b168;
																			} else {
																				v735 = bsl_r(v683, splat(2u32 as u32), v686);
																				v737 = v735;
																				break 'b168;
																			}
																		}
																		v738 = bsl_r(v683, v737, v685);
																		(v722, v723) = (v738, v737);
																		break 'b152;
																	}
																}
															}
															'b167: {
																if v680 {
																	v741 = bsl_r(v683, ceq_r(v722, splat(3u32 as u32)), splat(if v680 { u32::MAX } else { 0 }));
																	v744 = v741;
																	break 'b167;
																} else {
																	v744 = splat(if v680 { u32::MAX } else { 0 });
																	break 'b167;
																}
															}
															'b177: {
																v745 = v744;
																v746 = and_r(v683, v745);
																v747 = bic_r(v683, v746);
																v748 = bic_r(v747, v156);
																v749 = any(&v748);
																if v749 {
																	v753 = v169.wrapping_add(((v701.wrapping_add(8u32) as u64)));
																	v754 = (((v753 as u64)) as *const u32).read_unaligned();
																	(v769, v770, v771) = (v748, 0u32, splat(4294967295u32 as u32));
																	'l176: loop {
																		'b184: {
																			v772 = any(&v769);
																			if v772 {
																				'b187: {
																					v801 = (v770 < 8u32);
																					if v801 {
																						v805 = bsl_r(v769, ceq_r(v771, splat(4294967295u32 as u32)), splat(if v801 { u32::MAX } else { 0 }));
																						v808 = v805;
																						break 'b187;
																					} else {
																						v808 = splat(if v801 { u32::MAX } else { 0 });
																						break 'b187;
																					}
																				}
																				v809 = v808;
																				v810 = and_r(v769, v809);
																				v811 = any(&v810);
																				if v811 {
																					'b201: {
																						if ((v754 != 0u32)) {
																							v821 = (((v169.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v770))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v821 == v754)) {
																								v825 = bsl_r(v810, splat(v770 as u32), v771);
																								v828 = v825;
																								break 'b201;
																							} else {
																								v828 = v771;
																								break 'b201;
																							}
																						} else {
																							v828 = v771;
																							break 'b201;
																						}
																					}
																					v829 = bic_r(v810, v156);
																					v830 = any(&v829);
																					if v830 {
																						v832 = v770.wrapping_add(1u32);
																						(v769, v770, v771) = (v829, v832, v828);
																						continue 'l176;
																					} else {
																						v774 = v828;
																						break 'b184;
																					}
																				} else {
																					v774 = v771;
																					break 'b184;
																				}
																			} else {
																				v774 = v771;
																				break 'b184;
																			}
																		}
																		'b194: {
																			v775 = bic_r(v748, v156);
																			if any(&v775) { (((v169.wrapping_add(((v701.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v774)[last(&v775)] as u32)); }
																			v780 = ceq_r(v774, splat(4294967295u32 as u32));
																			v781 = ceq_r(v722, splat(0u32 as u32));
																			v783 = and_r(v780, v781);
																			v784 = and_r(v775, v783);
																			v786 = bsl_r(v784, add_r(v687, splat(1u32 as u32)), v687);
																			v789 = v169.wrapping_add(((v701.wrapping_add(28u32) as u64)));
																			v790 = (((base_on(&v775, (v789 as u64)) as u64)) as *const u32).read_unaligned();
																			v792 = cgt_r(splat(v790 as u32), v688);
																			v793 = and_r(v775, v792);
																			v794 = (((base_on(&v793, (v789 as u64)) as u64)) as *const u32).read_unaligned();
																			v795 = bsl_r(v793, splat(v794 as u32), v688);
																			v796 = v781;
																			v797 = and_r(v775, v796);
																			v798 = bic_r(v775, v796);
																			v799 = any(&v797);
																			if v799 {
																				v836 = bsl_r(v797, add_r(v689, splat(1u32 as u32)), v689);
																				v838 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v689));
																				{ let i = words1(v838); stj_u32(v797, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v844 = v836;
																				break 'b194;
																			} else {
																				v844 = v689;
																				break 'b194;
																			}
																		}
																		'b204: {
																			v845 = any(&v798);
																			if v845 {
																				'b207: {
																					v848 = ceq_r(v722, splat(1u32 as u32));
																					v849 = and_r(v798, v848);
																					v850 = bic_r(v798, v848);
																					v851 = any(&v849);
																					if v851 {
																						v862 = bsl_r(v849, add_r(v690, splat(1u32 as u32)), v690);
																						v864 = add_r(v568, mul_r(splat(4u32 as u32), v690));
																						{ let i = words1(v864); stj_u32(v849, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v870 = v862;
																						break 'b207;
																					} else {
																						v870 = v690;
																						break 'b207;
																					}
																				}
																				v871 = any(&v850);
																				if v871 {
																					'b222: {
																						v873 = ceq_r(v722, splat(2u32 as u32));
																						v874 = v873;
																						v875 = and_r(v850, v874);
																						v876 = any(&v875);
																						if v876 {
																							'b225: {
																								v882 = (((v169.wrapping_add(((v706.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																								v883 = (((v753 as u64)) as *const u32).read_unaligned();
																								v884 = (v882 == v883);
																								if v884 {
																									v898 = splat(if v884 { u32::MAX } else { 0 });
																									break 'b225;
																								} else {
																									v895 = i31554fa0fdc4d050(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v875, v169, v170, v176, v882, v883);
																									v896 = bsl_r(v875, splat(if v895 { u32::MAX } else { 0 }), splat(if v884 { u32::MAX } else { 0 }));
																									v898 = v896;
																									break 'b225;
																								}
																							}
																							v899 = bsl_r(v875, v898, v691);
																							v900 = (words1(v899)[first(&v875) & 7] != 0);
																							v901 = bsl_r(v875, splat(if v900 { u32::MAX } else { 0 }), v873);
																							(v887, v888) = (v901, v899);
																							break 'b222;
																						} else {
																							(v887, v888) = (v873, v691);
																							break 'b222;
																						}
																					}
																					'b229: {
																						v889 = v887;
																						v890 = and_r(v850, v889);
																						v891 = bic_r(v850, v889);
																						v892 = any(&v890);
																						if v892 {
																							v904 = bsl_r(v890, add_r(v692, splat(1u32 as u32)), v692);
																							v906 = add_r(v570, mul_r(splat(4u32 as u32), v692));
																							{ let i = words1(v906); stj_u32(v890, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v912 = v904;
																							break 'b229;
																						} else {
																							v912 = v692;
																							break 'b229;
																						}
																					}
																					v913 = any(&v891);
																					if v913 {
																						'b240: {
																							v915 = and_r(v891, v874);
																							v916 = bic_r(v891, v874);
																							v917 = any(&v915);
																							if v917 {
																								v921 = bsl_r(v915, add_r(v693, splat(1u32 as u32)), v693);
																								v923 = add_r(v570, mul_r(splat(4u32 as u32), v693));
																								{ let i = words1(v923); stj_u32(v915, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v929 = v921;
																								break 'b240;
																							} else {
																								v929 = v693;
																								break 'b240;
																							}
																						}
																						v930 = any(&v916);
																						if v930 {
																							v933 = bsl_r(v916, add_r(v694, splat(1u32 as u32)), v694);
																							v935 = add_r(v572, mul_r(splat(4u32 as u32), v694));
																							{ let i = words1(v935); stj_u32(v916, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v854, v855, v856, v857, v858) = (v870, v888, v912, v929, v933);
																							break 'b204;
																						} else {
																							(v854, v855, v856, v857, v858) = (v870, v888, v912, v929, v694);
																							break 'b204;
																						}
																					} else {
																						(v854, v855, v856, v857, v858) = (v870, v888, v912, v693, v694);
																						break 'b204;
																					}
																				} else {
																					(v854, v855, v856, v857, v858) = (v870, v691, v692, v693, v694);
																					break 'b204;
																				}
																			} else {
																				(v854, v855, v856, v857, v858) = (v690, v691, v692, v693, v694);
																				break 'b204;
																			}
																		}
																		'b214: {
																			v859 = any(&v775);
																			if v859 {
																				if ((0u32 < v705)) {
																					(v941, v942, v943, v944) = (v775, splat(v706 as u32), v695, 0u32);
																					'l217: loop {
																						'b228: {
																							v947 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v942), 1);
																							v948 = add_r(v942, splat(4u32 as u32));
																							v951 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v948), 1);
																							v952 = add_r(v942, splat(8u32 as u32));
																							v955 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v952), 1);
																							v956 = add_r(v942, splat(12u32 as u32));
																							v959 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v956), 1);
																							v960 = add_r(v942, splat(28u32 as u32));
																							v963 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v960), 1);
																							v964 = cne_r(v947, splat(5u32 as u32));
																							v966 = and_r(v964, cne_r(v947, splat(7u32 as u32)));
																							v969 = and_r(v966, ceq_r(and_r(v959, splat(255u32 as u32)), splat(255u32 as u32)));
																							v971 = and_r(v969, cne_r(v963, splat(0u32 as u32)));
																							v972 = v971;
																							v973 = and_r(v941, v972);
																							v974 = any(&v973);
																							if v974 {
																								v986 = orr_r(v955, R(core::array::from_fn(|r| vshlq_u32(v963.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																								v987 = (words1(v951)[first(&v973) & 7] as u32);
																								v988 = (words1(v986)[first(&v973) & 7] as u32);
																								v989 = i303887a79701027f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v973, v169, v172, v174, v987, v988);
																								v990 = bsl_r(v973, splat(if v989 { u32::MAX } else { 0 }), v971);
																								v993 = v990;
																								break 'b228;
																							} else {
																								v993 = v971;
																								break 'b228;
																							}
																						}
																						v994 = v993;
																						v995 = and_r(v941, v994);
																						v997 = bsl_r(v995, add_r(v943, splat(1u32 as u32)), v943);
																						v1002 = bsl_r(v941, add_r(v942, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v955)))), v942);
																						v1003 = bic_r(v941, v156);
																						v1004 = any(&v1003);
																						if v1004 {
																							v1006 = v944.wrapping_add(1u32);
																							if v1004 {
																								if ((v1006 < v705)) {
																									(v941, v942, v943, v944) = (v1003, v1002, v997, v1006);
																									continue 'l217;
																								} else {
																									(v976, v977) = (v1002, v997);
																									break 'b214;
																								}
																							} else {
																								(v976, v977) = (v1002, v997);
																								break 'b214;
																							}
																						} else {
																							(v976, v977) = (v1002, v997);
																							break 'b214;
																						}
																					}
																				} else {
																					(v976, v977) = (splat(v706 as u32), v695);
																					break 'b214;
																				}
																			} else {
																				(v976, v977) = (splat(v706 as u32), v695);
																				break 'b214;
																			}
																		}
																		v978 = bic_r(v775, v156);
																		if v680 {
																			v1014 = add_r(v976, splat(12u32 as u32));
																			v1016 = add64(splat64(v169 as u64), cat_w(v1014, R([vdupq_n_u32(0); 1])));
																			v1017 = ld_u32(base_on(&v978, 0u64.wrapping_add((v169 as u64))), ix_on(v978, v1014), 1);
																			{ let i = words1(v1014); stj_u32(v978, orr_r(v1017, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v786, v795, v844, v854, v855, v856, v857, v858, v977);
																			break 'b177;
																		} else {
																			(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v786, v795, v844, v854, v855, v856, v857, v858, v977);
																			break 'b177;
																		}
																	}
																} else {
																	(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v687, v688, v689, v690, v691, v692, v693, v694, v695);
																	break 'b177;
																}
															}
															v766 = bic_r(v683, v156);
															v767 = any(&v766);
															if v767 {
																v1022 = v684.wrapping_add(1u32);
																if v767 {
																	if ((v1022 < v602)) {
																		(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695) = (v766, v1022, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																		continue 'l145;
																	} else {
																		(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																		break 'b120;
																	}
																} else {
																	(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																	break 'b120;
																}
															} else {
																(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																break 'b120;
															}
														}
													} else {
														(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
														break 'b120;
													}
												} else {
													(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
													break 'b120;
												}
											} else {
												(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
												break 'b120;
											}
										}
									}
									v641 = bic_r(v575, v156);
									v642 = any(&v641);
									if v642 {
										v1030 = v576.wrapping_add(1u32);
										if v642 {
											if ((v1030 < v170)) {
												(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v641, v1030, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640);
												continue 'l106;
											} else {
												(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
												break 'b97;
											}
										} else {
											(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
											break 'b97;
										}
									} else {
										(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
										break 'b97;
									}
								}
							} else {
								(v609, v610, v611, v612, v613, v614, v615) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b97;
							}
						} else {
							(v609, v610, v611, v612, v613, v614, v615) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b97;
						}
					}
					v616 = bic_r(v405, v156);
					v617 = any(&v616);
					if v617 {
						'b123: {
							(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v609)[last(&v616)] as u32));
							(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v610)[last(&v616)] as u32));
							(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v611)[last(&v616)] as u32));
							(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v400)[last(&v616)] as u32));
							(((v177 as u64)) as *mut u32).write_unaligned(v178);
							(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v401)[last(&v616)] as u32));
							(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v568)[last(&v616)] as u32));
							(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v402)[last(&v616)] as u32));
							(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v570)[last(&v616)] as u32));
							(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v404)[last(&v616)] as u32));
							(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v572)[last(&v616)] as u32));
							(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v612)[last(&v616)] as u32));
							(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v403)[last(&v616)] as u32));
							v1064 = cne_r(v613, splat(0u32 as u32));
							v1065 = and_r(v616, v1064);
							v1066 = any(&v1065);
							if v1066 {
								(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v613)[last(&v1065)] as u32));
								(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v614)[last(&v1065)] as i32));
								(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v615)[last(&v1065)] as u32));
								break 'b123;
							} else {
								break 'b123;
							}
						}
						v1077 = v119.wrapping_add(408u64);
						v1079 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
						(((v1077 as u64)) as *mut u32).write_unaligned(v1079.wrapping_sub(320u32));
						v1083 = cne_r(v610, splat(0u32 as u32));
						v1084 = and_r(v616, v1083);
						v1085 = any(&v1084);
						if v1085 {
							v1087 = v119.wrapping_add(360u64);
							(((v1087 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v613))[last(&v1084)] as u32));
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
		} else {
			return ;
		}
	}
}

/// `live_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i990f490093ea02d7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v16: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b9: {
						v25 = fla((cx.fp as u64).wrapping_add(7424), 80);
						v26 = fla((cx.fp as u64).wrapping_add(9984), 80);
						i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v21, splat64(a0 as u64), v10);
						v28 = fla((cx.fp as u64).wrapping_add(22016), 80);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v21, 80);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v21, 80);
						v32 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v33 = bsl_r(v21, v32, v11);
						v34 = i5568dc915b5d40bb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v21, splat64(a0 as u64), v25, a2);
						v35 = cne_r(v34, splat(4294967295u32 as u32));
						v36 = v35;
						v37 = and_r(v21, v36);
						v38 = any(&v37);
						if v38 {
							v41 = iec7209e79656b63b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v37, a0, a1, v34);
							v42 = bsl_r(v37, v41, v35);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v35;
							break 'b9;
						}
					}
					v46 = v45;
					v47 = and_r(v21, v46);
					v48 = bsl_r(v47, v34, v12);
					v49 = orr_r(v13, v47);
					v50 = bic_r(v21, v49);
					v51 = bsl_r(v50, v33, v10);
					(v9, v10, v11, v12, v13) = (v50, v51, v33, v48, v49);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i991d91fa7bfbb73f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v148: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v160: u32;
	let mut v154: bool;
	let mut v156: R<1>;
	let mut v166: u32;
	let mut v168: u32;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v255: R<1>;
	let mut v357: u64;
	let mut v358: u64;
	let mut v173: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v185: u32;
	let mut v186: bool;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v251: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v252: u32;
	let mut v289: u32;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v204: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v303: bool;
	let mut v210: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v305: R<1>;
	let mut v306: u32;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v349: u32;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v214: R<1>;
	let mut v277: u32;
	let mut v309: u32;
	let mut v227: u32;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v323: bool;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v341: u32;
	v10 = k;
	v40 = 0u32;
	v42 = R([vdupq_n_u32(0); 1]);
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v10, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v10, v110);
		v112 = bic_r(v10, v111);
		v113 = any(&v112);
		if v113 {
			v125 = cne_r(v93, splat(0u32 as u32));
			v126 = and_r(v112, v125);
			v127 = orr_r(v111, v126);
			v128 = bic_r(v112, v127);
			v129 = any(&v128);
			if v129 {
				'b17: {
					v133 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v128, v65, v133);
					v136 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v128, v65, v136);
					v139 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v143 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v141 == 4u32)) {
						'b18: {
							v148 = (((v137.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							if ((v148 == 0u32)) {
								break 'b18;
							} else {
								v160 = (((v137.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								if ((v160 != 0u32)) {
									break 'b18;
								} else {
									if v129 {
										v166 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v168 = (((v137.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
										if v129 {
											if ((0u32 < v143)) {
												(v171, v172) = (0u32, splat(v40 as u32));
												'l37: loop {
													'b67: {
														'b48: {
															v173 = 8u32.wrapping_mul(v171);
															v178 = v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v173.wrapping_add(5u32))) as u64)));
															v179 = (((v178 as u64)) as *const u32).read_unaligned();
															v185 = (((v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v173.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v186 = (v185 != 0u32);
															if ((v166 == 1u32)) {
																if ((v179 == 1u32)) {
																	v204 = (((v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v173.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v204 == v168)) {
																		'b73: {
																			if v186 {
																				v212 = bsl_r(v128, splat(2u32 as u32), v172);
																				v216 = v212;
																				break 'b73;
																			} else {
																				v214 = bsl_r(v128, splat(5u32 as u32), v172);
																				v216 = v214;
																				break 'b73;
																			}
																		}
																		(((v178 as u64)) as *mut u32).write_unaligned((words1(v216)[last(&v128)] as u32));
																		v210 = v216;
																		break 'b67;
																	} else {
																		break 'b48;
																	}
																} else {
																	break 'b48;
																}
															} else {
																break 'b48;
															}
														}
														if ((v166 == 2u32)) {
															if ((v179 == 3u32)) {
																if v186 {
																	(((v178 as u64)) as *mut u32).write_unaligned(6u32);
																	v210 = v172;
																	break 'b67;
																} else {
																	v210 = v172;
																	break 'b67;
																}
															} else {
																v210 = v172;
																break 'b67;
															}
														} else {
															v210 = v172;
															break 'b67;
														}
													}
													if v129 {
														v227 = v171.wrapping_add(1u32);
														if v129 {
															if ((v227 < v143)) {
																(v171, v172) = (v227, v210);
																continue 'l37;
															} else {
																(v152, v153) = (v128, v127);
																break 'b17;
															}
														} else {
															(v152, v153) = (v128, v127);
															break 'b17;
														}
													} else {
														(v152, v153) = (v128, v127);
														break 'b17;
													}
												}
											} else {
												(v152, v153) = (v128, v127);
												break 'b17;
											}
										} else {
											(v152, v153) = (v128, v127);
											break 'b17;
										}
									} else {
										(v152, v153) = (v128, v127);
										break 'b17;
									}
								}
							}
						}
						v156 = orr_r(v127, v128);
						(v152, v153) = (v42, v156);
						break 'b17;
					} else {
						(v152, v153) = (v128, v127);
						break 'b17;
					}
				}
				v154 = any(&v152);
				if v154 {
					'b30: {
						if v154 {
							(v237, v238, v239, v240) = (v152, 0u32, splat(v40 as u32), splat64(0u64 as u64));
							'l29: loop {
								'b40: {
									v241 = any(&v237);
									if v241 {
										if ((0u32 < v143)) {
											(v249, v250, v251) = (v237, 0u32, splat(0u32 as u32));
											'l43: loop {
												'b58: {
													v252 = i1bdddb32a3fcd9f2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v249, v134, v137, v250, v139, v141);
													if ((v252 == v238)) {
														v270 = bsl_r(v249, add_r(v251, splat(1u32 as u32)), v251);
														v273 = v270;
														break 'b58;
													} else {
														v273 = v251;
														break 'b58;
													}
												}
												v274 = bic_r(v249, v153);
												v275 = any(&v274);
												if v275 {
													v277 = v250.wrapping_add(1u32);
													if v275 {
														if ((v277 < v143)) {
															(v249, v250, v251) = (v274, v277, v273);
															continue 'l43;
														} else {
															v255 = v273;
															break 'b40;
														}
													} else {
														v255 = v273;
														break 'b40;
													}
												} else {
													v255 = v273;
													break 'b40;
												}
											}
										} else {
											v255 = splat(0u32 as u32);
											break 'b40;
										}
									} else {
										v255 = splat(0u32 as u32);
										break 'b40;
									}
								}
								'b53: {
									v256 = bic_r(v237, v153);
									v258 = ceq_r(v255, splat(0u32 as u32));
									v259 = and_r(v256, v258);
									v260 = bic_r(v256, v259);
									v261 = bic_r(v260, v153);
									v262 = any(&v261);
									if v262 {
										v289 = (((v79.wrapping_add((((2u32.wrapping_add(v238) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										v290 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v261, v65, v289);
										v291 = (words1(v255)[first(&v261) & 7] as u32);
										v292 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v261, v290, v291);
										v294 = ceq_r(v292, splat(4294967295u32 as u32));
										v295 = and_r(v261, v294);
										v296 = bic_r(v261, v294);
										v298 = bsl_r(v296, v292, bsl_r(v295, splat(268435455u32 as u32), v239));
										if v262 {
											if ((0u32 < v143)) {
												(v305, v306, v307, v308) = (v261, 0u32, v298, v240);
												'l70: loop {
													'b88: {
														v309 = i1bdddb32a3fcd9f2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v305, v134, v137, v306, v139, v141);
														if ((v309 != v238)) {
															(v317, v318) = (v307, v308);
															break 'b88;
														} else {
															v323 = any(&v305);
															if v323 {
																(((v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v306).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v307)[last(&v305)] as u32));
																v333 = cne_r(v307, splat(268435455u32 as u32));
																v334 = and_r(v305, v333);
																v336 = bsl_r(v334, add_r(v307, splat(1u32 as u32)), v307);
																v338 = bsl_w(v334, add64(v308, splat64(1u64 as u64)), v308);
																(v317, v318) = (v336, v338);
																break 'b88;
															} else {
																(v317, v318) = (v307, v308);
																break 'b88;
															}
														}
													}
													v319 = bic_r(v305, v153);
													v320 = any(&v319);
													if v320 {
														v341 = v306.wrapping_add(1u32);
														if v320 {
															if ((v341 < v143)) {
																(v305, v306, v307, v308) = (v319, v341, v317, v318);
																continue 'l70;
															} else {
																(v301, v302) = (v298, v318);
																break 'b53;
															}
														} else {
															(v301, v302) = (v298, v318);
															break 'b53;
														}
													} else {
														(v301, v302) = (v298, v318);
														break 'b53;
													}
												}
											} else {
												(v301, v302) = (v298, v240);
												break 'b53;
											}
										} else {
											(v301, v302) = (v298, v240);
											break 'b53;
										}
									} else {
										(v301, v302) = (v239, v240);
										break 'b53;
									}
								}
								v303 = any(&v256);
								if v303 {
									v349 = v238.wrapping_add(1u32);
									if v303 {
										if ((v349 < 8u32)) {
											(v237, v238, v239, v240) = (v256, v349, v301, v302);
											continue 'l29;
										} else {
											v243 = v302;
											break 'b30;
										}
									} else {
										v243 = v302;
										break 'b30;
									}
								} else {
									v243 = v302;
									break 'b30;
								}
							}
						} else {
							v243 = splat64(0u64 as u64);
							break 'b30;
						}
					}
					v244 = bic_r(v152, v153);
					v245 = any(&v244);
					if v245 {
						v357 = v137.wrapping_add(344u64);
						v358 = (((v357 as u64)) as *const u64).read_unaligned();
						(((v357 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v358 as u64), v243))[last(&v244)] as u64));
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

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i992161e2b8aa0bb2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9922e478a8660207(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v16 = 0u32;
		v18 = R([vdupq_n_u32(0); 1]);
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i15c9dc268f85c45f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v16 as u32), v18, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = ifaeb142af3e2b91b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, a1, a2, a3, a4, a5, a6, splat(a8 as u32), splat(a9 as u32), splat(a10 as u32), sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v18, splat(v16 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99296d28017a5fd9(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

