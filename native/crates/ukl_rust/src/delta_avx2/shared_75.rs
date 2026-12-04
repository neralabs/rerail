//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a82d029266f60f(cx: Cx) {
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
	i7eb4391c05f68ab9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6c5b46ad4959e0b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v145 = i49338a2829aa644e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id750dfe68a2c09bb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v8: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v20 = (l64(a0)[first(&v0)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = (l64(a1)[first(&v0)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = lda_u32(a1, v0);
				v33 = ceq_r(v31, splat(0u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v42 = lda_u32(add64(a1, splat64(16u64 as u64)), v34);
					v43 = add_r(v42, a2);
					v45 = lda_u32(add64(a1, splat64(4u64 as u64)), v34);
					v46 = i2c834ab7089b788c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v34, a0, v43, v45);
					(v49, v50) = (v34, v46);
					break 'b6;
				} else {
					(v49, v50) = (v4, splat64(v8 as u64));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = lda_u32(a1, v51);
					v56 = ceq_r(v54, splat(1u32 as u32));
					v57 = and_r(v51, v56);
					v58 = any(&v57);
					if v58 {
						v61 = add64(a1, splat64(12u64 as u64));
						v62 = lda_u32(v61, v57);
						v63 = i084462086c988ce8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v57, a0, v62, a2);
						v65 = lda_u64(add64(a0, splat64(216u64 as u64)), v57);
						v66 = lda_u32(v61, v57);
						v67 = ia511d54c43d8a3fb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v57, v65, v66);
						v68 = i2c834ab7089b788c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v57, a0, v63, v67);
						v69 = bsl_w(v57, v68, v50);
						v70 = orr_r(v49, v57);
						(v73, v74) = (v70, v69);
						break 'b11;
					} else {
						(v73, v74) = (v49, v50);
						break 'b11;
					}
				}
				v75 = bic_r(v51, v73);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = lda_u32(a1, v75);
						v80 = ceq_r(v78, splat(2u32 as u32));
						v81 = and_r(v75, v80);
						v82 = any(&v81);
						if v82 {
							v86 = lda_u32(add64(a1, splat64(12u64 as u64)), v81);
							v87 = i084462086c988ce8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v81, a0, v86, a2);
							v89 = bsl_w(v81, cat_w(v87, R([vdupq_n_u32(0); 1])), v74);
							v90 = orr_r(v73, v81);
							(v93, v94) = (v90, v89);
							break 'b16;
						} else {
							(v93, v94) = (v73, v74);
							break 'b16;
						}
					}
					v95 = bic_r(v75, v93);
					v96 = any(&v95);
					if v96 {
						'b21: {
							v98 = lda_u32(a1, v95);
							v100 = ceq_r(v98, splat(3u32 as u32));
							v101 = and_r(v95, v100);
							v102 = any(&v101);
							if v102 {
								v106 = lda_u64(add64(a0, splat64(248u64 as u64)), v101);
								v108 = lda_u32(add64(a0, splat64(304u64 as u64)), v101);
								v110 = lda_u32(add64(a1, splat64(12u64 as u64)), v101);
								v112 = lda_u32(add64(a0, splat64(312u64 as u64)), v101);
								v119 = lda_u64(add64(v106, cat_w(add_r(v108, mul_r(splat(8u32 as u32), add_r(mul_r(v110, v112), a2))), R([vdupq_n_u32(0); 1]))), v101);
								v120 = bsl_w(v101, v119, v94);
								v121 = orr_r(v93, v101);
								(v124, v125) = (v121, v120);
								break 'b21;
							} else {
								(v124, v125) = (v93, v94);
								break 'b21;
							}
						}
						v126 = bic_r(v95, v124);
						v127 = any(&v126);
						if v127 {
							v130 = lda_u64(add64(a0, splat64(248u64 as u64)), v126);
							v132 = lda_u32(add64(a0, splat64(300u64 as u64)), v126);
							v134 = lda_u32(add64(a1, splat64(12u64 as u64)), v126);
							v136 = lda_u32(add64(a0, splat64(312u64 as u64)), v126);
							v144 = lda_u32(add64(v130, cat_w(add_r(v132, mul_r(splat(4u32 as u32), add_r(mul_r(v134, add_r(v136, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 1]))), v126);
							v146 = bsl_w(v126, cat_w(v144, R([vdupq_n_u32(0); 1])), v125);
							v39 = v146;
							break 'b5;
						} else {
							v39 = v125;
							break 'b5;
						}
					} else {
						v39 = v94;
						break 'b5;
					}
				} else {
					v39 = v74;
					break 'b5;
				}
			} else {
				v39 = v50;
				break 'b5;
			}
		} else {
			v37 = i70f3f7f76e219baf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, v24, a2);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id79c8dd9d485f45b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v145 = ia3d0efeaec53c00d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ca4c8e4274b19f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v16: u32;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v62: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v64: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v151: R<1>;
	let mut v167: R<1>;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v220: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v335: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v337: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v352: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v284: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v373: R<1>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v35 = (l64(a0)[first(&v3)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = (l64(a1)[first(&v3)] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v3, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a3)[first(&v3)] as u64);
		v46 = eq64(a3, splat64(v44 as u64));
		v47 = bic_r(v3, v46);
		v48 = orr_r(v43, v47);
		v49 = any(&v48);
		if v49 {
			v52 = lda_u32(add64(a0, splat64(236u64 as u64)), v3);
			(v58, v59, v60, v61) = (v3, v52, v8, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v62 = any(&v58);
					if v62 {
						v71 = cgt_r(v59, splat(0u32 as u32));
						v72 = and_r(v58, v71);
						v73 = any(&v72);
						if v73 {
							'b16: {
								v76 = add64(a0, splat64(224u64 as u64));
								v77 = lda_u64(v76, v72);
								v78 = add64(a0, splat64(232u64 as u64));
								v79 = lda_u32(v78, v72);
								v82 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v79, splat(1u32 as u32))));
								v83 = lda_u64(v76, v72);
								v84 = lda_u32(v78, v72);
								v89 = lda_u32(add64(v83, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v84)), R([vdupq_n_u32(0); 1]))), v72);
								v91 = add_r(v82, mul_r(splat(36u32 as u32), v89));
								v92 = sub_r(v59, splat(1u32 as u32));
								v93 = mul_r(splat(2u32 as u32), v92);
								v99 = lda_u32(add64(v77, cat_w(add_r(v91, mul_r(splat(4u32 as u32), add_r(v93, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v72);
								v101 = lda_u32(add64(a0, splat64(240u64 as u64)), v72);
								v103 = cne_r(v99, v101);
								v104 = and_r(v72, v103);
								v105 = orr_r(v60, v104);
								v106 = bic_r(v72, v105);
								v107 = any(&v106);
								if v107 {
									v110 = lda_u64(v76, v106);
									v111 = lda_u32(v78, v106);
									v114 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v111, splat(1u32 as u32))));
									v115 = lda_u64(v76, v106);
									v116 = lda_u32(v78, v106);
									v121 = lda_u32(add64(v115, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v116)), R([vdupq_n_u32(0); 1]))), v106);
									v123 = add_r(v114, mul_r(splat(36u32 as u32), v121));
									v129 = lda_u32(add64(v110, cat_w(add_r(v123, mul_r(splat(4u32 as u32), add_r(v93, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
									v130 = i9769d874318ad4b5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v106, a0, v129);
									v131 = v130;
									v132 = and_r(v106, v131);
									v133 = bic_r(v106, v132);
									v134 = any(&v133);
									if v134 {
										v142 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v133, a0, v129);
										v145 = ceq_r(and_r(v142, splat(65535u32 as u32)), splat(21u32 as u32));
										v146 = and_r(v133, v145);
										v147 = bsl_r(v146, v129, v61);
										v148 = orr_r(v105, v133);
										(v137, v138) = (v148, v147);
										break 'b16;
									} else {
										(v137, v138) = (v105, v61);
										break 'b16;
									}
								} else {
									(v137, v138) = (v105, v61);
									break 'b16;
								}
							}
							v139 = bic_r(v72, v137);
							v140 = any(&v139);
							if v140 {
								v151 = bsl_r(v139, v92, v59);
								(v58, v59, v60, v61) = (v139, v151, v137, v138);
								continue 'l3;
							} else {
								v64 = v138;
								break 'b9;
							}
						} else {
							v64 = v61;
							break 'b9;
						}
					} else {
						v64 = v61;
						break 'b9;
					}
				}
				'b17: {
					v66 = ceq_r(v64, splat(4294967295u32 as u32));
					v67 = bic_r(v3, v66);
					v68 = any(&v67);
					if v68 {
						v154 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v67, a0, v64, 26u32);
						v155 = bsl_r(v67, v154, splat(4294967295u32 as u32));
						v158 = v155;
						break 'b17;
					} else {
						v158 = splat(4294967295u32 as u32);
						break 'b17;
					}
				}
				'b22: {
					v160 = ceq_r(v158, splat(4294967295u32 as u32));
					v161 = and_r(v3, v160);
					v162 = any(&v161);
					if v162 {
						sta_u32(a3, v161, a2);
						(v167, v168) = (v161, 14u32);
						break 'b22;
					} else {
						(v167, v168) = (v8, v16);
						break 'b22;
					}
				}
				v169 = bic_r(v3, v167);
				v170 = any(&v169);
				if v170 {
					v172 = fla(cx.fp as u64 + 1536, 8);
					v173 = i41abb8709723c5a6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v169, a0, v158, v172, a3);
					v175 = cne_r(v173, splat(4294967295u32 as u32));
					v176 = and_r(v169, v175);
					v177 = bsl_r(v176, v173, splat(v168 as u32));
					v178 = orr_r(v167, v176);
					v179 = bic_r(v169, v178);
					v180 = any(&v179);
					if v180 {
						v183 = add64(a0, splat64(8u64 as u64));
						v184 = lda_u64(v183, v179);
						v185 = add64(a0, splat64(32u64 as u64));
						v186 = lda_u64(v183, v179);
						v187 = i4f71221a7a5d2b49(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v179, v184, v185, v186, a2);
						(v190, v191, v192, v193, v194, v195, v196) = (v179, v187, v178, v177, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						'l27: loop {
							'b32: {
								v197 = any(&v190);
								if v197 {
									v208 = cne_r(v191, splat(4294967295u32 as u32));
									v209 = and_r(v190, v208);
									v210 = any(&v209);
									if v210 {
										'b37: {
											v213 = ib304a0b874d30743(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v209, a0, v191);
											v214 = ceq_r(v213, R([vdupq_n_u32(0); 1]));
											v215 = v214;
											v216 = bic_r(v209, v215);
											v217 = any(&v216);
											if v217 {
												v220 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v216, a0, v191);
												v225 = bsl_r(v216, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v220, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v214);
												v228 = v225;
												break 'b37;
											} else {
												v228 = v214;
												break 'b37;
											}
										}
										'b45: {
											v229 = v228;
											v230 = and_r(v209, v229);
											v231 = bic_r(v209, v230);
											v232 = bic_r(v231, v192);
											v233 = any(&v232);
											if v233 {
												'b48: {
													v235 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v232, a0, v191);
													v238 = cne_r(and_r(v235, splat(65535u32 as u32)), splat(41u32 as u32));
													v239 = and_r(v232, v238);
													v240 = any(&v239);
													if v240 {
														sta_u32(a3, v239, a2);
														v252 = bsl_r(v239, splat(15u32 as u32), v193);
														v253 = orr_r(v192, v239);
														(v256, v257) = (v253, v252);
														break 'b48;
													} else {
														(v256, v257) = (v192, v193);
														break 'b48;
													}
												}
												v258 = bic_r(v232, v230);
												v259 = bic_r(v258, v256);
												v260 = any(&v259);
												if v260 {
													'b61: {
														v263 = ceq_r(v194, splat(0u32 as u32));
														v264 = and_r(v259, v263);
														v265 = any(&v264);
														if v265 {
															v268 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v264, a0, v191);
															v269 = bsl_w(v264, v268, v195);
															v272 = v269;
															break 'b61;
														} else {
															v272 = v195;
															break 'b61;
														}
													}
													'b67: {
														v274 = ceq_r(v194, splat(1u32 as u32));
														v275 = and_r(v259, v274);
														v276 = any(&v275);
														if v276 {
															v278 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v275, a0, v191);
															v279 = bsl_w(v275, v278, v196);
															v282 = v279;
															break 'b67;
														} else {
															v282 = v196;
															break 'b67;
														}
													}
													v284 = bsl_r(v259, add_r(v194, splat(1u32 as u32)), v194);
													(v243, v244, v245, v246, v247) = (v256, v257, v284, v272, v282);
													break 'b45;
												} else {
													(v243, v244, v245, v246, v247) = (v256, v257, v194, v195, v196);
													break 'b45;
												}
											} else {
												(v243, v244, v245, v246, v247) = (v192, v193, v194, v195, v196);
												break 'b45;
											}
										}
										v248 = bic_r(v209, v243);
										v249 = any(&v248);
										if v249 {
											v286 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v248, a0, a2, v191);
											v287 = bsl_r(v248, v286, v191);
											(v190, v191, v192, v193, v194, v195, v196) = (v248, v287, v243, v244, v245, v246, v247);
											continue 'l27;
										} else {
											(v199, v200, v201, v202, v203) = (v243, v247, v245, v244, v246);
											break 'b32;
										}
									} else {
										(v199, v200, v201, v202, v203) = (v192, v196, v194, v193, v195);
										break 'b32;
									}
								} else {
									(v199, v200, v201, v202, v203) = (v192, v196, v194, v193, v195);
									break 'b32;
								}
							}
							v204 = bic_r(v179, v199);
							v205 = any(&v204);
							if v205 {
								'b42: {
									v290 = add64(a0, splat64(208u64 as u64));
									v291 = lda_u64(v290, v204);
									v292 = eq64(v200, v291);
									v293 = v292;
									v294 = and_r(v204, v293);
									v295 = lda_u64(v290, v294);
									v297 = and_r(v292, ne64(v295, splat64((0i64 as i64) as u64)));
									v299 = and_r(v297, ceq_r(v201, splat(3u32 as u32)));
									v300 = add64(a0, splat64(216u64 as u64));
									v301 = lda_u64(v300, v204);
									v302 = eq64(v200, v301);
									v303 = v302;
									v304 = and_r(v204, v303);
									v305 = lda_u64(v300, v304);
									v307 = and_r(v302, ne64(v305, splat64((0i64 as i64) as u64)));
									v308 = clt_r(v201, splat(3u32 as u32));
									v312 = orr_r(v308, ceq_r(orr_r(v299, v307), R([vdupq_n_u32(0); 1])));
									v313 = and_r(v204, v312);
									v314 = any(&v313);
									if v314 {
										sta_u32(a3, v313, a2);
										v318 = bsl_r(v313, splat(15u32 as u32), v202);
										v319 = orr_r(v199, v313);
										(v322, v323) = (v319, v318);
										break 'b42;
									} else {
										(v322, v323) = (v199, v202);
										break 'b42;
									}
								}
								v324 = bic_r(v204, v322);
								v325 = any(&v324);
								if v325 {
									v327 = lda_u64(v183, v324);
									v328 = lda_u64(v183, v324);
									v329 = i4f71221a7a5d2b49(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v324, v327, v185, v328, a2);
									(v332, v333, v334) = (v324, v329, splat(0u32 as u32));
									'l51: loop {
										'b60: {
											v335 = any(&v332);
											if v335 {
												v340 = cne_r(v333, splat(4294967295u32 as u32));
												v341 = and_r(v332, v340);
												v342 = any(&v341);
												if v342 {
													'b66: {
														v345 = ib304a0b874d30743(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v341, a0, v333);
														v346 = ceq_r(v345, R([vdupq_n_u32(0); 1]));
														v347 = v346;
														v348 = bic_r(v341, v347);
														v349 = any(&v348);
														if v349 {
															v352 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v348, a0, v333);
															v357 = bsl_r(v348, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v352, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v346);
															v360 = v357;
															break 'b66;
														} else {
															v360 = v346;
															break 'b66;
														}
													}
													'b72: {
														v361 = v360;
														v362 = and_r(v341, v361);
														v363 = bic_r(v341, v362);
														v364 = bic_r(v363, v322);
														v365 = any(&v364);
														if v365 {
															'b73: {
																v368 = cge_r(v334, splat(2u32 as u32));
																v369 = and_r(v364, v368);
																v370 = any(&v369);
																if v370 {
																	v378 = lda_u64(add64(a0, splat64(168u64 as u64)), v369);
																	v379 = ld64n((cx.fp as u64 + 1536) as u64);
																	v380 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v369, a0, v333);
																	i114e214e0b160e7f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v369, a1, 8u32, v378, v379, v203, v200, v380, cat_w(a2, R([vdupq_n_u32(0); 1])));
																	break 'b73;
																} else {
																	break 'b73;
																}
															}
															v386 = bsl_r(v364, add_r(v334, splat(1u32 as u32)), v334);
															v373 = v386;
															break 'b72;
														} else {
															v373 = v334;
															break 'b72;
														}
													}
													v374 = bic_r(v341, v322);
													v375 = any(&v374);
													if v375 {
														v388 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v374, a0, a2, v333);
														v389 = bsl_r(v374, v388, v333);
														(v332, v333, v334) = (v374, v389, v373);
														continue 'l51;
													} else {
														break 'b60;
													}
												} else {
													break 'b60;
												}
											} else {
												break 'b60;
											}
										}
										v337 = bsl_r(v324, splat(4294967295u32 as u32), v323);
										v56 = v337;
										break 'b4;
									}
								} else {
									v56 = v323;
									break 'b4;
								}
							} else {
								v56 = v202;
								break 'b4;
							}
						}
					} else {
						v56 = v177;
						break 'b4;
					}
				} else {
					v56 = splat(v168 as u32);
					break 'b4;
				}
			}
		} else {
			v54 = ib5fd94234f0a3630(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v35, v39, a2, v44);
			v56 = v54;
			break 'b4;
		}
	}
	return v56;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8eb236d508028b2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v120: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	v2 = k;
	v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v19, v20, v21, v22, v23, v24, v25) = (v2, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v19);
			if v26 {
				v54 = add_r(a1, splat(8u32 as u32));
				v57 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v19, v54), 1);
				v58 = clt_r(v20, v57);
				v61 = and_r(v58, clt_r(v21, splat(2u32 as u32)));
				v62 = and_r(v19, v61);
				v63 = any(&v62);
				if v63 {
					'b9: {
						v66 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v62, v17, a2, v20);
						v67 = ceq_r(v66, splat(4294967295u32 as u32));
						v68 = v67;
						v69 = bic_r(v62, v68);
						v70 = any(&v69);
						if v70 {
							v73 = (words1(v20)[first(&v69)] as u32);
							v74 = i6ea16239ee38050b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v69, a0, a1, v73);
							v76 = bsl_r(v69, ceq_r(v74, R([vdupq_n_u32(0); 1])), v67);
							v79 = v76;
							break 'b9;
						} else {
							v79 = v67;
							break 'b9;
						}
					}
					'b14: {
						v80 = v79;
						v81 = and_r(v62, v80);
						v82 = bic_r(v62, v81);
						v83 = any(&v82);
						if v83 {
							'b15: {
								v86 = ceq_r(v21, splat(0u32 as u32));
								v87 = and_r(v82, v86);
								v88 = bic_r(v82, v86);
								v89 = any(&v87);
								if v89 {
									v98 = bsl_r(v87, v66, v22);
									v99 = (words1(v20)[first(&v87)] as u32);
									v100 = i7cd7abdac9a4f8f7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v87, a0, a1, v99);
									v101 = bsl_w(v87, v100, v23);
									(v104, v105) = (v98, v101);
									break 'b15;
								} else {
									(v104, v105) = (v22, v23);
									break 'b15;
								}
							}
							'b20: {
								v106 = any(&v88);
								if v106 {
									v108 = bsl_r(v88, v66, v24);
									v109 = (words1(v20)[first(&v88)] as u32);
									v110 = i7cd7abdac9a4f8f7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v88, a0, a1, v109);
									v111 = bsl_w(v88, v110, v25);
									(v114, v115) = (v108, v111);
									break 'b20;
								} else {
									(v114, v115) = (v24, v25);
									break 'b20;
								}
							}
							v117 = bsl_r(v82, add_r(v21, splat(1u32 as u32)), v21);
							(v92, v93, v94, v95, v96) = (v117, v104, v105, v114, v115);
							break 'b14;
						} else {
							(v92, v93, v94, v95, v96) = (v21, v22, v23, v24, v25);
							break 'b14;
						}
					}
					if v63 {
						v120 = bsl_r(v62, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23, v24, v25) = (v62, v120, v92, v93, v94, v95, v96);
						continue 'l1;
					} else {
						(v28, v29, v30, v31, v32) = (v92, v93, v95, v94, v96);
						break 'b6;
					}
				} else {
					(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
					break 'b6;
				}
			} else {
				(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
				break 'b6;
			}
		}
		v33 = fla(cx.fp as u64 + 11008, 368);
		v34 = fla(cx.fp as u64 + 22784, 368);
		ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
		v36 = fla(cx.fp as u64 + 64512, 368);
		cpy(at((cx.fp as u64 + 22784), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v2, 368);
		cpy(at((cx.fp as u64 + 11008), iota(0), 368), at((cx.fp as u64 + 22784), iota(0), 368), &v2, 368);
		v39 = fla(cx.fp as u64 + 11312, 368);
		{ let i = words1(iota(0)); stj_u32(v2, v28, |j| (((cx.fp as u64 + 11312)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v41 = fla(cx.fp as u64 + 11288, 368);
		v42 = cat_w(v29, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v42, shl64(cat_w(v30, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11288)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 11272, 368);
		{ let i = words1(iota(0)); stj_u64(v2, v31, |j| (((cx.fp as u64 + 11272)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v49 = fla(cx.fp as u64 + 11280, 368);
		{ let i = words1(iota(0)); stj_u64(v2, v32, |j| (((cx.fp as u64 + 11280)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v51 = fla(cx.fp as u64 + 34816, 368);
		cpy(at((cx.fp as u64 + 34816), iota(0), 368), at((cx.fp as u64 + 11008), iota(0), 368), &v2, 368);
		return ;
	}
}

/// `digest_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id90ddbae59018860(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = lda_u64(a0, v1);
				v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v1);
				v27 = ceq_r(a2, v25);
				v28 = and_r(v1, v27);
				v29 = any(&v28);
				if v29 {
					v35 = lda_u64(a1, v28);
					v37 = lda_u32(add64(a1, splat64(12u64 as u64)), v28);
					v45 = lda_u64(add64(v35, cat_w(add_r(v37, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v25, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v28);
					(v48, v49) = (v28, v45);
					break 'b6;
				} else {
					(v48, v49) = (v5, splat64(v10 as u64));
					break 'b6;
				}
			}
			v50 = bic_r(v1, v48);
			v51 = any(&v50);
			if v51 {
				v53 = lda_u64(a1, v50);
				v55 = lda_u32(add64(a1, splat64(12u64 as u64)), v50);
				v61 = lda_u64(add64(v53, cat_w(add_r(v55, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v50);
				v62 = lda_u64(a1, v50);
				v64 = lda_u32(add64(a1, splat64(8u64 as u64)), v50);
				v69 = lda_u64(add64(v62, cat_w(add_r(v64, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v50);
				v71 = bsl_w(v50, add64(v61, v69), v49);
				v33 = v71;
				break 'b5;
			} else {
				v33 = v49;
				break 'b5;
			}
		} else {
			v31 = i1edfc97f64cb7746(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, a2);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id91ad2fe2d820d65(cx: Cx) {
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
	i3cf713aad2774ac4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id92c7b386e27ac47(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i169cb36a20f02523(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i7c8e1d5105a55b3e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `enc_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id98fba129eb903b7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<1>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v120: R<1>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i5340ab61083355c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i5340ab61083355c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i6c1ccd8afc557e80(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				iede1d64caa3529e4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v88, v99, v95, 8u32);
				ic957bdc685004f76(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						iede1d64caa3529e4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						ic957bdc685004f76(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `wv_held_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9a459a15a5278f5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	'b3: {
		v3 = k;
		v13 = ceq_r(a4, splat(4294967295u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla(cx.fp as u64 + 6656, 368);
			v20 = (((a1.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v22 = 384u32.wrapping_add(16u32.wrapping_mul(v20));
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v24) as u32), a2));
			v28 = fla(cx.fp as u64 + 18432, 368);
			id133b61e0ec5ff94(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, a0, a4, a1, v27, a3);
			v30 = fla(cx.fp as u64 + 61440, 368);
			cpy(at((cx.fp as u64 + 18432), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v15, 368);
			cpy(at((cx.fp as u64 + 6656), iota(0), 368), at((cx.fp as u64 + 18432), iota(0), 368), &v15, 368);
			v33 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, v18);
			v34 = bsl_r(v15, v33, splat(4294967295u32 as u32));
			v37 = v34;
			break 'b3;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v37;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9c0f036c2ea2e69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v194: u32;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: R<1>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v266: u64;
	let mut v267: u32;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v339: u64;
	let mut v340: R<2>;
	let mut v341: u64;
	let mut v296: u32;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v311: bool;
	let mut v328: R<1>;
	let mut v313: u32;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v324: R<1>;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64 + 7936);
	v63 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64 + 41984);
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	{ let f = [(v63 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v62 as u64) as *mut u8, 176); }
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v122);
			v125 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v125);
			v128 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v130 = (((v123.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v131 = 4u32.wrapping_add(v130);
			v132 = (((v79 as u64)) as *const u32).read_unaligned();
			(v135, v136, v137, v138, v139) = (v109, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v140 = any(&v135);
					if v140 {
						v147 = clt_r(v136, splat(v128 as u32));
						v148 = and_r(v135, v147);
						v149 = any(&v148);
						if v149 {
							'b21: {
								v153 = (((v126.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v136), splat(3u32 as u32))));
								v160 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v157), 1);
								v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
								v164 = and_r(v148, v163);
								v165 = bic_r(v148, v164);
								v166 = bic_r(v165, v108);
								v167 = any(&v166);
								if v167 {
									v170 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, splat64(v123 as u64), splat64(v126 as u64), v136, v132);
									v171 = v170;
									v172 = and_r(v166, v171);
									v173 = bic_r(v166, v171);
									v174 = and_r(v160, splat(268435455u32 as u32));
									v176 = bsl_r(v172, add_r(v137, v174), v137);
									v178 = bsl_r(v173, add_r(v138, v174), v138);
									v180 = bsl_r(v173, add_r(v139, splat(1u32 as u32)), v139);
									(v183, v184, v185) = (v176, v178, v180);
									break 'b21;
								} else {
									(v183, v184, v185) = (v137, v138, v139);
									break 'b21;
								}
							}
							v186 = bic_r(v148, v108);
							v187 = any(&v186);
							if v187 {
								v190 = bsl_r(v186, add_r(v136, splat(1u32 as u32)), v136);
								(v135, v136, v137, v138, v139) = (v186, v190, v183, v184, v185);
								continue 'l11;
							} else {
								(v142, v143, v144) = (v184, v183, v185);
								break 'b16;
							}
						} else {
							(v142, v143, v144) = (v138, v137, v139);
							break 'b16;
						}
					} else {
						(v142, v143, v144) = (v138, v137, v139);
						break 'b16;
					}
				}
				if v110 {
					'b26: {
						v194 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v194 != 0u32)) {
							v205 = 0u32;
							break 'b26;
						} else {
							v200 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v201 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v200);
							v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v205 = v203;
							break 'b26;
						}
					}
					v206 = v76.wrapping_add(28u64);
					v207 = (((v206 as u64)) as *const u32).read_unaligned();
					v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v207);
					v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v211 = 4u32.wrapping_mul(v131);
					v216 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v87, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v142))), R([vdupq_n_u32(0); 1])));
					v218 = ceq_r(v216, R([vdupq_n_u32(0); 1]));
					v219 = and_r(v109, v218);
					v220 = orr_r(v108, v219);
					v221 = bic_r(v109, v220);
					v222 = any(&v221);
					if v222 {
						v228 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v221, v87, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v143))), R([vdupq_n_u32(0); 1])));
						v230 = ceq_r(v228, R([vdupq_n_u32(0); 1]));
						v231 = and_r(v221, v230);
						v232 = orr_r(v220, v231);
						v233 = bic_r(v221, v232);
						v234 = any(&v233);
						if v234 {
							v238 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
							v239 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v238);
							i5b00107b28049993(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v123, v126, v239, v128, v132, 3u32);
							v242 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v242);
							v244 = (((v206 as u64)) as *const u32).read_unaligned();
							v245 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v244);
							v247 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v247);
							(v251, v252, v253, v254) = (v233, splat(0u32 as u32), splat(v210 as u32), splat(v205 as u32));
							'l31: loop {
								'b36: {
									v255 = any(&v251);
									if v255 {
										v261 = clt_r(v252, splat(v128 as u32));
										v262 = and_r(v251, v261);
										v263 = any(&v262);
										if v263 {
											'b43: {
												v266 = v126.wrapping_add(324u64);
												v267 = (((v266 as u64)) as *const u32).read_unaligned();
												v271 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v267 as u32), v252), splat(3u32 as u32))));
												v274 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v262, v271), 1);
												v277 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v274.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
												v278 = and_r(v262, v277);
												v279 = bic_r(v262, v278);
												v280 = bic_r(v279, v232);
												v281 = any(&v280);
												if v281 {
													'b44: {
														v284 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v280, splat64(v123 as u64), splat64(v126 as u64), v252, v132);
														v285 = v284;
														v286 = and_r(v280, v285);
														v287 = bic_r(v280, v285);
														v288 = any(&v286);
														if v288 {
															v296 = (((v266 as u64)) as *const u32).read_unaligned();
															v300 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v296 as u32), v252), splat(3u32 as u32))));
															v302 = add64(splat64(v126 as u64), cat_w(v300, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v300); stj_u32(v286, orr_r(splat(805306368u32 as u32), v253), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v307 = bsl_r(v286, add_r(v253, and_r(v274, splat(268435455u32 as u32))), v253);
															v310 = v307;
															break 'b44;
														} else {
															v310 = v253;
															break 'b44;
														}
													}
													v311 = any(&v287);
													if v311 {
														v313 = (((v266 as u64)) as *const u32).read_unaligned();
														v317 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v313 as u32), v252), splat(3u32 as u32))));
														v319 = add64(splat64(v126 as u64), cat_w(v317, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v317); stj_u32(v287, orr_r(splat(805306368u32 as u32), v254), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v324 = bsl_r(v287, add_r(v254, and_r(v274, splat(268435455u32 as u32))), v254);
														(v291, v292) = (v310, v324);
														break 'b43;
													} else {
														(v291, v292) = (v310, v254);
														break 'b43;
													}
												} else {
													(v291, v292) = (v253, v254);
													break 'b43;
												}
											}
											v293 = bic_r(v262, v232);
											v294 = any(&v293);
											if v294 {
												v328 = bsl_r(v293, add_r(v252, splat(1u32 as u32)), v252);
												(v251, v252, v253, v254) = (v293, v328, v291, v292);
												continue 'l31;
											} else {
												(v257, v258) = (v292, v291);
												break 'b36;
											}
										} else {
											(v257, v258) = (v254, v253);
											break 'b36;
										}
									} else {
										(v257, v258) = (v254, v253);
										break 'b36;
									}
								}
								if v234 {
									(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v257)[last(&v233)] as u32));
									(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v131);
									(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v258)[last(&v233)] as u32));
									(((v245.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v131);
									v339 = v248.wrapping_add(336u64);
									v340 = cat_w(v144, R([vdupq_n_u32(0); 1]));
									v341 = (((v339 as u64)) as *const u64).read_unaligned();
									(((v339 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v341 as u64), v340))[last(&v233)] as u64));
									return ;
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
	}
}

/// `consolidate_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9d703d7815a11f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25600, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28928, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
	v69 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
	v73 = cne_r(v71, splat(0u32 as u32));
	v74 = bic_r(v3, v73);
	v75 = fla(cx.fp as u64 + 25700, 104);
	v76 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v77 = fla(cx.fp as u64 + 25696, 104);
	v78 = ld_u32(((cx.fp as u64 + 25696)) as *const u8, iota(0), 104);
	return bsl_r(v74, mul_r(mul_r(v76, v78), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `runs_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9d83c6b1b0813a5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v22: R<1>;
	let mut v43: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = false;
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(v14, v15, v16, v17) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(v12 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, splat64(a0 as u64), a1, v15);
					v32 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, splat64(a0 as u64), a2, v15);
					v34 = ne64(v31, v32);
					v35 = and_r(v27, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v16);
					v37 = orr_r(v17, v35);
					v38 = bic_r(v27, v37);
					v39 = any(&v38);
					if v39 {
						v43 = bsl_r(v38, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v38, v43, v36, v37);
						continue 'l1;
					} else {
						(v20, v21) = (v37, v36);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `phase_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9ec32e95c6dbd03(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64) {
	let mut v14: R<1>;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v59: u64;
	let mut v63: u8;
	let mut v67: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u8;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: u32;
	let mut v108: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v110: u32;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: u32;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: u32;
	let mut v190: bool;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v222: u64;
	let mut v225: u64;
	let mut v228: u64;
	let mut v233: u32;
	let mut v241: u32;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v258: R<1>;
	let mut v261: u64;
	let mut v259: bool;
	let mut v267: bool;
	'b4: {
		v14 = k;
		v40 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v41 = (((a1 as u64)) as *const u64).read_unaligned();
		v43 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v41.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v52 = v49.wrapping_sub(v51);
		if ((0u32 < v47)) {
			v55 = 0u32;
			'l3: loop {
				'b9: {
					v56 = (cx.fp as u64 + 14080);
					v59 = v56.wrapping_add((((v55 as u64)).wrapping_mul(4u64)));
					v63 = (((v40.wrapping_add(((32u32.wrapping_add(v55) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v63 as u32)) == 1u32)) {
						v106 = 8u32;
						break 'b9;
					} else {
						v106 = 65540u32;
						break 'b9;
					}
				}
				(((v59 as u64)) as *mut u32).write_unaligned(v106);
				v108 = any(&v14);
				if v108 {
					v110 = v55.wrapping_add(1u32);
					if v108 {
						if ((v110 < v47)) {
							v55 = v110;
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
	v67 = (cx.fp as u64 + 16128);
	core::ptr::write_bytes((v67 as u64) as *mut u8, 0, 24);
	(((v67 as u64)) as *mut u32).write_unaligned(65540u32);
	v70 = (cx.fp as u64 + 16132);
	(((v70 as u64)) as *mut u32).write_unaligned(8u32);
	v72 = (cx.fp as u64 + 16136);
	(((v72 as u64)) as *mut u32).write_unaligned(4u32);
	v74 = (cx.fp as u64 + 16140);
	(((v74 as u64)) as *mut u32).write_unaligned(4u32);
	v76 = (cx.fp as u64 + 16144);
	(((v76 as u64)) as *mut u32).write_unaligned(4u32);
	v78 = (cx.fp as u64 + 16148);
	(((v78 as u64)) as *mut u32).write_unaligned(4u32);
	v80 = (cx.fp as u64 + 16896);
	core::ptr::write_bytes((v80 as u64) as *mut u8, 0, 8);
	(((v80 as u64)) as *mut u32).write_unaligned(65540u32);
	v83 = (cx.fp as u64 + 16900);
	(((v83 as u64)) as *mut u32).write_unaligned(4u32);
	v85 = (cx.fp as u64 + 14080);
	v87 = (((v40.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v89 = ia2297970bcfefb32(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v85, v47, ((v87 as u32)), v51);
	v90 = ia2297970bcfefb32(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v67, 6u32, 0u32, v49);
	v91 = ia2297970bcfefb32(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v80, 2u32, 0u32, v52);
	v92 = ceq_r(v89, splat(4294967295u32 as u32));
	v94 = orr_r(v92, ceq_r(v90, splat(4294967295u32 as u32)));
	v97 = orr_r(v94, ceq_r(v91, splat(4294967295u32 as u32)));
	v98 = and_r(v14, v97);
	v99 = bic_r(v14, v98);
	v100 = any(&v99);
	if v100 {
		'b14: {
			if ((v43 != 4294967295u32)) {
				v121 = fla(cx.fp as u64 + 17920, 80);
				v122 = fla(cx.fp as u64 + 20480, 80);
				i00253b3875d9d246(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a0, v43);
				v124 = fla(cx.fp as u64 + 34816, 80);
				cpy(at((cx.fp as u64 + 20480), iota(0), 80), at((cx.fp as u64 + 34816), iota(0), 80), &v99, 80);
				cpy(at((cx.fp as u64 + 17920), iota(0), 80), at((cx.fp as u64 + 20480), iota(0), 80), &v99, 80);
				v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a0, v43);
				v129 = (((v127.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
				v130 = (v129 as u32);
				v131 = fla(cx.fp as u64 + 17968, 80);
				v132 = ld_u32(((cx.fp as u64 + 17968)) as *const u8, iota(0), 80);
				v133 = add_r(v89, splat(8u32 as u32));
				{ let i = words1(v133); stj_u32(v99, v132, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v137 = add_r(v89, splat(208u32 as u32));
				{ let i = words1(v137); stj_u32(v99, splat(v43 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v141 = add_r(v89, splat(144u32 as u32));
				v143 = add64(splat64(a2 as u64), cat_w(v141, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v141); stj_u64(v99, splat64(((v130 as i64)) as u64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v146 = add_r(v89, splat(4u32 as u32));
				v148 = add64(splat64(a2 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
				v149 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v99, v146), 1);
				{ let i = words1(v146); stj_u32(v99, orr_r(v149, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b21: {
			v154 = fla(cx.fp as u64 + 17920, 216);
			ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a0);
			v156 = fla(cx.fp as u64 + 41984, 216);
			cpy(at((cx.fp as u64 + 17920), iota(0), 216), at((cx.fp as u64 + 41984), iota(0), 216), &v99, 216);
			v158 = ld_u32(((cx.fp as u64 + 17920)) as *const u8, iota(0), 216);
			v159 = (((cx.fp as u64 + 17920).wrapping_add(first(&v99) as u64 * 216)) as *const u32).read_unaligned();
			v160 = i13d8791caa1dfa60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a2, a5, 1u32, v89, v159, true);
			v161 = ceq_r(v160, R([vdupq_n_u32(0); 1]));
			v162 = v161;
			v163 = bic_r(v99, v162);
			v164 = any(&v163);
			if v164 {
				v166 = i13d8791caa1dfa60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v163, a2, a5, 1u32, v90, 0u32, false);
				v168 = bsl_r(v163, ceq_r(v166, R([vdupq_n_u32(0); 1])), v161);
				v171 = v168;
				break 'b21;
			} else {
				v171 = v161;
				break 'b21;
			}
		}
		'b24: {
			v172 = v171;
			v173 = bic_r(v99, v172);
			v174 = any(&v173);
			if v174 {
				v176 = i13d8791caa1dfa60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v173, a2, a5, 1u32, v91, 0u32, false);
				v178 = bsl_r(v173, ceq_r(v176, R([vdupq_n_u32(0); 1])), v171);
				v181 = v178;
				break 'b24;
			} else {
				v181 = v171;
				break 'b24;
			}
		}
		v182 = v181;
		v183 = and_r(v99, v182);
		v184 = orr_r(v98, v183);
		v185 = bic_r(v99, v184);
		v186 = any(&v185);
		if v186 {
			'b29: {
				v189 = (((v40.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v190 = (v189 != 0u32);
				v191 = (!v190);
				if v191 {
					v194 = i7f6800ede004d88c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v185, a2, a5, 1u32, v89, v51);
					v196 = bsl_r(v185, ceq_r(v194, R([vdupq_n_u32(0); 1])), splat(if v191 { u32::MAX } else { 0 }));
					v199 = v196;
					break 'b29;
				} else {
					v199 = splat(if v191 { u32::MAX } else { 0 });
					break 'b29;
				}
			}
			'b32: {
				v200 = v199;
				v201 = bic_r(v185, v200);
				v202 = any(&v201);
				if v202 {
					v204 = i7f6800ede004d88c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v201, a2, a5, 1u32, v91, v52);
					v206 = bsl_r(v201, ceq_r(v204, R([vdupq_n_u32(0); 1])), v199);
					v209 = v206;
					break 'b32;
				} else {
					v209 = v199;
					break 'b32;
				}
			}
			v210 = v209;
			v211 = and_r(v185, v210);
			v212 = orr_r(v184, v211);
			v213 = bic_r(v185, v212);
			v214 = any(&v213);
			if v214 {
				'b38: {
					(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
					(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
					(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
					v222 = a2.wrapping_add(336u64);
					(((v222 as u64)) as *mut u64).write_unaligned((l64(cat_w(v89, R([vdupq_n_u32(0); 1])))[last(&v213)] as u64));
					v225 = a2.wrapping_add(344u64);
					(((v225 as u64)) as *mut u64).write_unaligned((l64(cat_w(v90, R([vdupq_n_u32(0); 1])))[last(&v213)] as u64));
					v228 = a2.wrapping_add(352u64);
					(((v228 as u64)) as *mut u64).write_unaligned((l64(cat_w(v91, R([vdupq_n_u32(0); 1])))[last(&v213)] as u64));
					if v214 {
						v233 = 360u32;
						'l37: loop {
							(((a2.wrapping_add(((v233 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v214 {
								v241 = v233.wrapping_add(4u32);
								if v214 {
									if ((v241 < 432u32)) {
										v233 = v241;
										continue 'l37;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							} else {
								break 'b38;
							}
						}
					} else {
						break 'b38;
					}
				}
				'b47: {
					if v190 {
						v249 = i443f87641420ccec(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v213, a0, a2, v51, a5);
						v251 = ceq_r(v249, splat(4294967295u32 as u32));
						v252 = and_r(v213, v251);
						v253 = orr_r(v212, v252);
						v254 = bic_r(v213, v253);
						v255 = any(&v254);
						if v255 {
							v261 = a2.wrapping_add(392u64);
							(((v261 as u64)) as *mut u64).write_unaligned((l64(cat_w(v249, R([vdupq_n_u32(0); 1])))[last(&v254)] as u64));
							v258 = v254;
							break 'b47;
						} else {
							v258 = v254;
							break 'b47;
						}
					} else {
						v258 = v213;
						break 'b47;
					}
				}
				v259 = any(&v258);
				if v259 {
					v267 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v258, a5, a4, ((v45 as u64)));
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

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida0e27b687c8bc3c(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 8192, 368);
			v23 = fla(cx.fp as u64 + 19968, 368);
			i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla(cx.fp as u64 + 63488, 368);
			cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v0, 368);
			v28 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, a4), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, splat64(((a5 as i64)) as u64)), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida21a6edfb502650(cx: Cx, k: R<1>, a0: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v94: R<2>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	v2 = k;
	v12 = 0u32;
	v14 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v15 = fla(cx.fp as u64 + 1280, 4);
	{ let i = words1(iota(0)); stj_u32(v2, splat(v14 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla(cx.fp as u64 + 1536, 4);
				v32 = i1e6568adbd46ef59(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, splat64(a0 as u64), v15, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(v45, v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 1536)) as *const u32).add(8 * r))));
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v45).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v83 = bsl_r(v53, add_r(v45, splat(1u32 as u32)), v45);
									v85 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v83, v85, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v88 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v89 = bsl_w(v28, v88, v22);
				v92 = v89;
				break 'b12;
			} else {
				v92 = v22;
				break 'b12;
			}
		}
		v94 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v94;
	}
}

/// `src_diff`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idabf12c7267873fc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v88: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i32;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v2);
				v20 = ne64(v18, splat64(0u64 as u64));
				v21 = and_r(v2, v20);
				v22 = any(&v21);
				if v22 {
					v28 = lda_u64(v17, v21);
					v30 = lda_u64(add64(v28, splat64(600u64 as u64)), v21);
					v36 = lda_u32(add64(v28, add64(v30, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
					(v39, v40) = (v21, v36);
					break 'b6;
				} else {
					(v39, v40) = (v5, splat(v8 as u32));
					break 'b6;
				}
			}
			v41 = bic_r(v2, v39);
			v42 = any(&v41);
			if v42 {
				'b11: {
					v44 = fla(cx.fp as u64 + 7680, 80);
					v45 = fla(cx.fp as u64 + 7168, 4);
					v46 = fla(cx.fp as u64 + 7424, 1);
					v47 = fla(cx.fp as u64 + 10240, 80);
					v48 = (l64(a0)[first(&v41)] as u64);
					v50 = eq64(a0, splat64(v48 as u64));
					v51 = bic_r(v41, v50);
					v52 = (l64(v45)[first(&v41)] as u64);
					v54 = eq64(v45, splat64(v52 as u64));
					v55 = bic_r(v41, v54);
					v56 = orr_r(v51, v55);
					v57 = (l64(v46)[first(&v41)] as u64);
					v59 = eq64(v46, splat64(v57 as u64));
					v60 = bic_r(v41, v59);
					v61 = orr_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						i7008615afab438f1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, a0, a1, v45, v46);
						v66 = fla(cx.fp as u64 + 29696, 80);
						cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29696), iota(0), 80), &v41, 80);
						break 'b11;
					} else {
						i26b42a92c5931f53(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, v48, a1, v52, v57);
						v70 = fla(cx.fp as u64 + 29696, 80);
						cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29696), iota(0), 80), &v41, 80);
						break 'b11;
					}
				}
				'b16: {
					cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v41, 80);
					v74 = cne_r(ld_u8(((cx.fp as u64 + 7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
					v75 = v74;
					v76 = bic_r(v41, v75);
					v77 = any(&v76);
					if v77 {
						'b17: {
							v79 = fla(cx.fp as u64 + 7744, 80);
							v80 = cne_r(ld_u8(((cx.fp as u64 + 7744)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
							v81 = v80;
							v82 = and_r(v76, v81);
							v83 = bic_r(v76, v81);
							v84 = any(&v82);
							if v84 {
								v90 = ld_u64(((cx.fp as u64 + 7680)) as *const u8, iota(0), 80);
								v91 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(8 * r))));
								v92 = fla(cx.fp as u64 + 7724, 80);
								v93 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
								v94 = sub_r(v91, v93);
								v96 = lda_u64(add64(v90, splat64(600u64 as u64)), v82);
								v102 = lda_u32(add64(v90, add64(v96, cat_w(mul_r(splat(4u32 as u32), v94), R([vdupq_n_u32(0); 1])))), v82);
								v105 = v102;
								break 'b17;
							} else {
								v105 = splat(v8 as u32);
								break 'b17;
							}
						}
						v107 = bsl_r(v76, bsl_r(v83, splat((1i64 as i32) as u32), v105), splat((-1i64 as i32) as u32));
						v87 = v107;
						break 'b16;
					} else {
						v87 = splat((-1i64 as i32) as u32);
						break 'b16;
					}
				}
				v88 = bsl_r(v41, v87, v40);
				v26 = v88;
				break 'b5;
			} else {
				v26 = v40;
				break 'b5;
			}
		} else {
			v24 = ia5921520dbfa1dfd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb02e1552c603c45(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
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

/// `kill_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb3fd2cfbbdfb354(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v92: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v11); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v11);
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v17 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(a2, mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i02dd7dc3aa4626dc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v92 = bsl_r(v39, add_r(v31, a4), v31);
						(v30, v31, v32) = (v39, v92, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb43394d15e4e441(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v23: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i2cf483cd96a12ed8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, splat(0u32 as u32), v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(v19, splat(a3 as u32));
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 2u32);
					v34 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 3u32);
					v35 = i8dc8dcded580be04(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v29, a0, a1, a2, false, v33, v34);
					v36 = bsl_r(v29, v35, v20);
					if v30 {
						v40 = bsl_r(v29, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20) = (v29, v40, v36);
						continue 'l1;
					} else {
						v23 = v36;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

