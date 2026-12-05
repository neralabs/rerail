//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_seal_items_inner`, called.
pub(super) unsafe fn i8cd3cd3512278bbc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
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

/// `k0_args`, called.
pub(super) unsafe fn i8cd8f6d4ca32da05(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: i32, a4: R<2>, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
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
	let mut v52: i64;
	let mut v53: i64;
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
	let mut v75: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(40u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i39171da231cefe6e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v52 = (a2 as i64);
							v53 = (a3 as i64);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							id9267f57bbb9cfde(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, splat64(v51 as u64), splat64(v52 as u64), splat64(v53 as u64), splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 2])));
							v60 = i5157047f752da76b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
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
						v74 = ia17ea73a029a856b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, a0, a4, v24);
						v75 = bsl_r(v71, v74, v24);
						(v23, v24, v25, v26, v27) = (v71, v75, v68, v69, v70);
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

/// `wv_rfits`, called.
pub(super) unsafe fn i8d758ab8a3c853d3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v39: bool;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	'b4: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v19 = (l64(a0)[first(&v2) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = (l64(a2)[first(&v2) & 7] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			(v35, v36, v37, v38) = (v2, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v39 = any(&v35);
					if v39 {
						v46 = add64(a0, splat64(176u64 as u64));
						v47 = lda_u64(v46, v35);
						v51 = lda_u32(add64(v47, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
						v53 = clt_r(v36, v51);
						v54 = and_r(v35, v53);
						v55 = any(&v54);
						if v55 {
							'b12: {
								v61 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))));
								v62 = lda_u64(v46, v54);
								v63 = cat_w(v61, R([vdupq_n_u32(0); 2]));
								v65 = lda_u32(add64(v62, v63), v54);
								v67 = ceq_r(v65, splat(3u32 as u32));
								v68 = and_r(v54, v67);
								v69 = bic_r(v54, v67);
								v70 = any(&v68);
								if v70 {
									v73 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v68, a2, a3, v36);
									v74 = lda_u64(v46, v68);
									v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v68);
									v81 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v68, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v83 = ne64(v73, v81);
									v84 = and_r(v68, v83);
									v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v37);
									v86 = orr_r(v38, v84);
									(v89, v90) = (v85, v86);
									break 'b12;
								} else {
									(v89, v90) = (v37, v38);
									break 'b12;
								}
							}
							'b17: {
								v91 = any(&v69);
								if v91 {
									'b18: {
										v93 = lda_u64(v46, v69);
										v95 = lda_u32(add64(v93, v63), v69);
										v96 = ceq_r(v95, splat(2u32 as u32));
										v98 = orr_r(v96, ceq_r(v95, splat(4u32 as u32)));
										v100 = orr_r(v98, ceq_r(v95, splat(5u32 as u32)));
										v101 = v100;
										v102 = and_r(v69, v101);
										v103 = any(&v102);
										if v103 {
											v111 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, a2, a3, v36);
											v112 = i47258e557e2d96e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, a0, v61);
											v114 = bsl_r(v102, ne64(v111, v112), v100);
											v117 = v114;
											break 'b18;
										} else {
											v117 = v100;
											break 'b18;
										}
									}
									v118 = v117;
									v119 = and_r(v69, v118);
									v120 = bsl_r(v119, splat(if false { u32::MAX } else { 0 }), v89);
									v121 = orr_r(v90, v119);
									(v106, v107) = (v121, v120);
									break 'b17;
								} else {
									(v106, v107) = (v90, v89);
									break 'b17;
								}
							}
							v108 = bic_r(v54, v106);
							v109 = any(&v108);
							if v109 {
								v124 = bsl_r(v108, add_r(v36, splat(1u32 as u32)), v36);
								(v35, v36, v37, v38) = (v108, v124, v107, v106);
								continue 'l3;
							} else {
								(v41, v42) = (v106, v107);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v2, v41);
				v44 = bsl_r(v43, splat(if true { u32::MAX } else { 0 }), v42);
				v33 = v44;
				break 'b4;
			}
		} else {
			v31 = i0f1f59b165077843(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v19, a1, v23, a3);
			v33 = v31;
			break 'b4;
		}
	}
	return v33;
}

/// `wave_filter_write_inner`, called.
pub(super) unsafe fn i8d89eca3e8c26374(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v55: u64;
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
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v239: R<2>;
	v11 = k;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v11, v97);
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
		v108 = and_r(v11, v107);
		v109 = bic_r(v11, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v122);
			v125 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v125);
			v128 = (((v126.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v128 as u32), v90), splat(3u32 as u32))));
			v135 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v109, v132), 1);
			v136 = (((v79 as u64)) as *const u32).read_unaligned();
			v139 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v140 = and_r(v109, v139);
			v141 = orr_r(v108, v140);
			v142 = bic_r(v109, v141);
			v143 = any(&v142);
			if v143 {
				v146 = v76.wrapping_add(20u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v62, v147);
				v149 = if66e40041b6a9ec0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v123, v148, v126, v90, v136, 5u32);
				v151 = ceq_r(v149, splat(4294967295u32 as u32));
				v152 = and_r(v142, v151);
				v153 = orr_r(v141, v152);
				v154 = bic_r(v142, v153);
				v155 = any(&v154);
				if v155 {
					'b17: {
						v158 = (cx.fp as u64).wrapping_add(21248);
						v159 = v76.wrapping_add(24u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v160);
						v163 = (((v76.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v164 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v163);
						v166 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v168 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v170 = (((v76.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v170);
						v172 = (cx.fp as u64).wrapping_add(23040);
						i14c1448e0c9a08b0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v76, v161, v164, 8u32, v166, v168, v171);
						v174 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v174 as u64) as *const u8, (v172 as u64) as *mut u8, 56);
						core::ptr::copy((v172 as u64) as *const u8, (v158 as u64) as *mut u8, 56);
						v177 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v123, v126, v90, v136);
						v178 = v177;
						v179 = and_r(v154, v178);
						v180 = bic_r(v154, v178);
						v181 = any(&v179);
						if v181 {
							v185 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v186 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v179, v62, v185);
							v189 = v186;
							break 'b17;
						} else {
							v189 = v55;
							break 'b17;
						}
					}
					'b20: {
						v190 = any(&v180);
						if v190 {
							v193 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v194 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v62, v193);
							v195 = bsl_w(v180, splat64(v194 as u64), splat64(v189 as u64));
							v198 = v195;
							break 'b20;
						} else {
							v198 = splat64(v189 as u64);
							break 'b20;
						}
					}
					v199 = and_r(v135, splat(268435455u32 as u32));
					v200 = v76.wrapping_add(8u64);
					v201 = (((v200 as u64)) as *const u32).read_unaligned();
					v202 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v201);
					v203 = v76.wrapping_add(12u64);
					v204 = (((v203 as u64)) as *const u32).read_unaligned();
					v205 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v204);
					v206 = (((v146 as u64)) as *const u32).read_unaligned();
					v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v206);
					v208 = (((v159 as u64)) as *const u32).read_unaligned();
					v209 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v208);
					v210 = i55a4147d6721abce(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v123, v202, v205, v207, v209, v158, v126, v90, v149, 5u32);
					v211 = (((v200 as u64)) as *const u32).read_unaligned();
					v212 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v211);
					v213 = (((v203 as u64)) as *const u32).read_unaligned();
					v214 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v213);
					v215 = (((v146 as u64)) as *const u32).read_unaligned();
					v216 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v215);
					v217 = (((v159 as u64)) as *const u32).read_unaligned();
					v218 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v217);
					v219 = i5c2cacb30d769186(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, splat64(v62 as u64), splat64(v123 as u64), splat64(v212 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), splat64(v158 as u64), splat64(v126 as u64), v90, v149, 5u32, v198, v199);
					v220 = add_r(v199, v219);
					(v222, v223) = (v154, v220);
					'l21: loop {
						v224 = any(&v222);
						if v224 {
							v228 = clt_r(v223, add_r(v199, v210));
							v229 = and_r(v222, v228);
							v230 = any(&v229);
							if v230 {
								i8a1aec6d735f3f1f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v229, v198, v223);
								v234 = bic_r(v229, v153);
								v235 = any(&v234);
								if v235 {
									v239 = bsl_r(v234, add_r(v223, splat(1u32 as u32)), v223);
									(v222, v223) = (v234, v239);
									continue 'l21;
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
}

/// `merge_ranks_items_n`, called.
pub(super) unsafe fn i8da5fb3f436b2391(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	'b3: {
		v3 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, a1, a2, false);
		v13 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v33 = lda_u32(add64(v31, splat64(8u64 as u64)), v3);
		v35 = cne_r(v33, splat(0u32 as u32));
		v36 = bic_r(v3, v35);
		v37 = any(&v36);
		if v37 {
			v39 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			v41 = lda_u32(add64(v39, splat64(20u64 as u64)), v36);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v36, 64);
			v43 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v45 = lda_u32(add64(v43, splat64(0u64 as u64)), v36);
			v47 = cgt_r(v41, v45);
			v48 = bic_r(v36, v47);
			v49 = bsl_r(v48, v45, v41);
			v50 = fla((cx.fp as u64).wrapping_add(25600), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			v52 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v54 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v55 = fla((cx.fp as u64).wrapping_add(32512), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v59 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v60 = add_r(v54, v59);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v36, 64);
			v62 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v64 = lda_u32(add64(v62, splat64(4u64 as u64)), v36);
			v65 = mul_r(v60, v64);
			v67 = cgt_r(v49, v65);
			v68 = bic_r(v36, v67);
			v70 = bsl_r(v36, bsl_r(v68, v65, v49), splat(0u32 as u32));
			v73 = v70;
			break 'b3;
		} else {
			v73 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v73;
}

/// `enc_raw`, called.
pub(super) unsafe fn i8df10c72552638ed(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v8: i64;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v22 = (l64(a0)[first(&v0) & 7] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = (l64(a1)[first(&v0) & 7] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			'b6: {
				v33 = lda_u32(a1, v0);
				v35 = ceq_r(v33, splat(0u32 as u32));
				v36 = and_r(v0, v35);
				v37 = any(&v36);
				if v37 {
					v44 = lda_u32(add64(a1, splat64(16u64 as u64)), v36);
					v45 = add_r(v44, a2);
					v47 = lda_u32(add64(a1, splat64(4u64 as u64)), v36);
					v48 = ife86544aec6f8fdb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, a0, v45, v47);
					(v51, v52) = (v36, v48);
					break 'b6;
				} else {
					(v51, v52) = (v4, splat64(v8 as u64));
					break 'b6;
				}
			}
			v53 = bic_r(v0, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u32(a1, v53);
					v58 = ceq_r(v56, splat(1u32 as u32));
					v59 = and_r(v53, v58);
					v60 = any(&v59);
					if v60 {
						v63 = add64(a1, splat64(12u64 as u64));
						v64 = lda_u32(v63, v59);
						v66 = lda_u64(add64(a0, splat64(248u64 as u64)), v59);
						v68 = lda_u32(add64(a0, splat64(352u64 as u64)), v59);
						v70 = lda_u32(add64(a0, splat64(332u64 as u64)), v59);
						v71 = add_r(v70, v64);
						v72 = add64(a0, splat64(312u64 as u64));
						v73 = lda_u32(v72, v59);
						v80 = lda_u32(add64(v66, cat_w(add_r(v68, mul_r(splat(4u32 as u32), add_r(mul_r(v71, v73), a2))), R([vdupq_n_u32(0); 2]))), v59);
						v81 = lda_u32(v72, v59);
						v82 = bsl_r(v59, { let w0 = words2(v80); let w1 = words2(v81); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
						v84 = lda_u64(add64(a0, splat64(216u64 as u64)), v59);
						v85 = lda_u32(v63, v59);
						v86 = ia8355f60b049fa3d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v59, v84, v85);
						v87 = ife86544aec6f8fdb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v59, a0, v82, v86);
						v88 = bsl_w(v59, v87, v52);
						v89 = orr_r(v51, v59);
						(v92, v93) = (v89, v88);
						break 'b11;
					} else {
						(v92, v93) = (v51, v52);
						break 'b11;
					}
				}
				v94 = bic_r(v53, v92);
				v95 = any(&v94);
				if v95 {
					'b16: {
						v97 = lda_u32(a1, v94);
						v99 = ceq_r(v97, splat(2u32 as u32));
						v100 = and_r(v94, v99);
						v101 = any(&v100);
						if v101 {
							v105 = lda_u32(add64(a1, splat64(12u64 as u64)), v100);
							v107 = lda_u64(add64(a0, splat64(248u64 as u64)), v100);
							v109 = lda_u32(add64(a0, splat64(352u64 as u64)), v100);
							v111 = lda_u32(add64(a0, splat64(332u64 as u64)), v100);
							v112 = add_r(v111, v105);
							v113 = add64(a0, splat64(312u64 as u64));
							v114 = lda_u32(v113, v100);
							v121 = lda_u32(add64(v107, cat_w(add_r(v109, mul_r(splat(4u32 as u32), add_r(mul_r(v112, v114), a2))), R([vdupq_n_u32(0); 2]))), v100);
							v122 = lda_u32(v113, v100);
							v125 = bsl_w(v100, cat_w(bsl_r(v100, { let w0 = words2(v121); let w1 = words2(v122); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2])), v93);
							v126 = orr_r(v92, v100);
							(v129, v130) = (v126, v125);
							break 'b16;
						} else {
							(v129, v130) = (v92, v93);
							break 'b16;
						}
					}
					v131 = bic_r(v94, v129);
					v132 = any(&v131);
					if v132 {
						'b21: {
							v134 = lda_u32(a1, v131);
							v136 = ceq_r(v134, splat(3u32 as u32));
							v137 = and_r(v131, v136);
							v138 = any(&v137);
							if v138 {
								v142 = lda_u64(add64(a0, splat64(248u64 as u64)), v137);
								v144 = lda_u32(add64(a0, splat64(304u64 as u64)), v137);
								v146 = lda_u32(add64(a1, splat64(12u64 as u64)), v137);
								v148 = lda_u32(add64(a0, splat64(312u64 as u64)), v137);
								v155 = lda_u64(add64(v142, cat_w(add_r(v144, mul_r(splat(8u32 as u32), add_r(mul_r(v146, v148), a2))), R([vdupq_n_u32(0); 2]))), v137);
								v156 = bsl_w(v137, v155, v130);
								v157 = orr_r(v129, v137);
								(v160, v161) = (v157, v156);
								break 'b21;
							} else {
								(v160, v161) = (v129, v130);
								break 'b21;
							}
						}
						v162 = bic_r(v131, v160);
						v163 = any(&v162);
						if v163 {
							v166 = lda_u64(add64(a0, splat64(248u64 as u64)), v162);
							v168 = lda_u32(add64(a0, splat64(300u64 as u64)), v162);
							v170 = lda_u32(add64(a1, splat64(12u64 as u64)), v162);
							v172 = lda_u32(add64(a0, splat64(312u64 as u64)), v162);
							v180 = lda_u32(add64(v166, cat_w(add_r(v168, mul_r(splat(4u32 as u32), add_r(mul_r(v170, add_r(v172, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 2]))), v162);
							v182 = bsl_w(v162, cat_w(v180, R([vdupq_n_u32(0); 2])), v161);
							v41 = v182;
							break 'b5;
						} else {
							v41 = v161;
							break 'b5;
						}
					} else {
						v41 = v130;
						break 'b5;
					}
				} else {
					v41 = v93;
					break 'b5;
				}
			} else {
				v41 = v52;
				break 'b5;
			}
		} else {
			v39 = id7282548087efcd4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v22, v26, a2);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `own_get`, called.
pub(super) unsafe fn i8df78996780a94e8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = i4704ce96438e6424(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i1597ec7d6b356d1a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wave_retract_write`'s chunk of every lane.
pub(super) unsafe fn i8e6468d98d628588(cx: Cx) {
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
	ie1535c5e7a7ddbec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_pcol`, called.
pub(super) unsafe fn i8e6dda87893f8a01(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v76: u32;
	let mut v79: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35, v36) = (v0, 0u32, v10, v5);
					'l6: loop {
						'b12: {
							v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v34))));
							v44 = (((base_on(&v33, (v19.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v47 = (((base_on(&v33, (v19.wrapping_add(((v40 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((v47 == 2u32)) {
								if ((((v44 & 255u32)) == v21)) {
									if ((((v44.wrapping_shr(16u32 as u32) & 255u32)) == a1)) {
										v66 = if any(&v33) { v34 } else { v35 };
										v67 = orr_r(v36, v33);
										(v70, v71) = (v67, v66);
										break 'b12;
									} else {
										(v70, v71) = (v36, v35);
										break 'b12;
									}
								} else {
									(v70, v71) = (v36, v35);
									break 'b12;
								}
							} else {
								(v70, v71) = (v36, v35);
								break 'b12;
							}
						}
						v72 = bic_r(v33, v70);
						v73 = any(&v72);
						if v73 {
							v76 = if any(&v72) { v34.wrapping_add(1u32) } else { v34 };
							if v73 {
								v79 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v76 < v79)) {
									(v33, v34, v35, v36) = (v72, v76, v71, v70);
									continue 'l6;
								} else {
									(v50, v51) = (v70, v71);
									break 'b7;
								}
							} else {
								(v50, v51) = (v70, v71);
								break 'b7;
							}
						} else {
							(v50, v51) = (v70, v71);
							break 'b7;
						}
					}
				} else {
					(v50, v51) = (v5, v10);
					break 'b7;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = if any(&v52) { 4294967295u32 } else { v51 };
			v31 = v53;
			break 'b3;
		}
	}
	return v31;
}

/// `member_kill`, called.
pub(super) unsafe fn i8e8b774ae00a81ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v86: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = i3d4217c1ccc96c88(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<2, 4>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i4fcd2a7fdb73b3b8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 2]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla((cx.fp as u64).wrapping_add(8448), 368);
				v54 = fla((cx.fp as u64).wrapping_add(20224), 368);
				i5e311af68d4aa602(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a0, v22, v20, a2, v24);
				v56 = fla((cx.fp as u64).wrapping_add(52224), 368);
				cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(52224), &v50, 368);
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(20224), &v50, 368);
				v59 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											v97 = and_r(clt_r(v82, splat(v24 as u32)), v83);
											v98 = and_r(v81, v97);
											v99 = any(&v98);
											if v99 {
												v103 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, add64(v53, splat64(184u64 as u64)), v63, v82);
												v104 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, v20, a2, v82);
												v106 = bsl_r(v98, eq64(v103, v104), v83);
												v107 = bic_r(v98, v64);
												v108 = any(&v107);
												if v108 {
													v112 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
													(v81, v82, v83) = (v107, v112, v106);
													continue 'l15;
												} else {
													v86 = v106;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v115 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v92, v53);
										v116 = bsl_r(v92, v115, v63);
										(v62, v63, v64, v65) = (v92, v116, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `sk_label_grow`, called.
pub(super) unsafe fn i8ec0376e3cec7632(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v48: u32;
	let mut v93: u32;
	let mut v49: u64;
	let mut v52: u64;
	let mut v56: i64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v94: u64;
	let mut v97: u64;
	let mut v102: bool;
	let mut v77: u32;
	let mut v85: u32;
	let mut v108: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: i64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v143: u32;
	let mut v148: u64;
	let mut v156: bool;
	let mut v153: bool;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v173: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						'b14: {
							v38 = any(&v4);
							if v38 {
								v48 = 0u32;
								'l13: loop {
									v49 = a0.wrapping_add(18768u64);
									v52 = v49.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
									v56 = (((v52.wrapping_add((((v48 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v57 = (v56 as u64);
									v58 = a0.wrapping_add(51536u64);
									v59 = 4u32.wrapping_mul(v37);
									v61 = v59.wrapping_add(2u32.wrapping_mul(v48));
									v64 = v58.wrapping_add((((v61 as u64)).wrapping_mul(4u64)));
									(((v64 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
									v70 = v58.wrapping_add((((v61.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v70 as u64)) as *mut u32).write_unaligned(((v57.wrapping_shr(32u64 as u32) as u32)));
									if v38 {
										v77 = v48.wrapping_add(1u32);
										if v38 {
											if ((v77 < 2u32)) {
												v48 = v77;
												continue 'l13;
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
						}
						if v38 {
							v85 = v37.wrapping_add(1u32);
							if v38 {
								if ((v85 < v23)) {
									v37 = v85;
									continue 'l7;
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
				} else {
					break 'b8;
				}
			}
			'b16: {
				v40 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v40 as u64)));
				if ((0u32 < v40)) {
					v93 = 0u32;
					'l15: loop {
						v94 = a0.wrapping_add(18768u64);
						v97 = v94.wrapping_add((((v93 as u64)).wrapping_mul(16u64)));
						(((v97.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v97.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v102 = any(&v4);
						if v102 {
							v108 = v93.wrapping_add(1u32);
							if v102 {
								if ((v108 < v40)) {
									v93 = v108;
									continue 'l15;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
				} else {
					break 'b16;
				}
			}
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v116 = 0u32;
				'l31: loop {
					'b40: {
						v117 = a0.wrapping_add(51536u64);
						v118 = 4u32.wrapping_mul(v116);
						v122 = (((v117.wrapping_add((((v118 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v123 = (v122 as u64);
						v128 = (((v117.wrapping_add((((v118.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v132 = (((v123 | (((v128 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v137 = (((v117.wrapping_add((((v118.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 as u64);
						v143 = (((v117.wrapping_add((((v118.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v148 = (((((v138 | (((v143 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v132 == (-1i64 as i64))) {
							break 'b40;
						} else {
							v156 = any(&v4);
							if v156 {
								v158 = i1df203ae2c2f6d8a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v132);
								v159 = a0.wrapping_add(18768u64);
								v162 = v159.wrapping_add((((v158 as u64)).wrapping_mul(16u64)));
								(((v162.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v132);
								v165 = v162.wrapping_add(8u64);
								(((v165 as u64)) as *mut i64).write_unaligned(((v148 as i64)));
								v168 = (((v24 as u64)) as *const u64).read_unaligned();
								(((v24 as u64)) as *mut u64).write_unaligned(v168.wrapping_add(1u64));
								break 'b40;
							} else {
								break 'b40;
							}
						}
					}
					v153 = any(&v4);
					if v153 {
						v173 = v116.wrapping_add(1u32);
						if v153 {
							if ((v173 < v23)) {
								v116 = v173;
								continue 'l31;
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

/// `consolidate_enc_items_inner`, called.
pub(super) unsafe fn i8ee43cee9b2ab95b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i6979777e9da8a8d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `span_set`, called.
pub(super) unsafe fn i8f04f6fd7a8904ad(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<2>;
	let mut v20: R<4>;
	let mut v21: i64;
	let mut v23: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<2, 4>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `clif_f16_side`, called.
pub(super) unsafe fn i8f64d356b2b4fffc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v47: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v94: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v162: R<2>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v166: R<2>;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v38 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37, 4u32);
		v39 = lo::<2, 4>(v38);
		v41 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, add_r(v37, splat(4u32 as u32)), 4u32);
		v42 = lo::<2, 4>(v41);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = sub_r(splat(v47.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v37);
		v52 = clt_r(splat(4u32 as u32), v50);
		v53 = bic_r(v5, v52);
		v54 = bsl_r(v53, v50, splat(4u32 as u32));
		v56 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v58 = ceq_r(v56, splat(0u32 as u32));
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			v64 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v66 = clt_r(v64, v42);
			v67 = bic_r(v59, v66);
			v69 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v59, a0, v29, bsl_r(v67, v42, v64), 2u32);
			v71 = bsl_r(v59, (lo::<2, 4>(v69)), splat(0u32 as u32));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v76 = add_r(v39, mul_r(splat(2u32 as u32), v56));
	v78 = clt_r(v76, v42);
	v79 = bic_r(v5, v78);
	v81 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v79, v42, v76), 2u32);
	v82 = lo::<2, 4>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v124 = clt_r(v90, v82);
				v125 = and_r(v89, v124);
				v126 = any(&v125);
				if v126 {
					v129 = add_r(v84, v90);
					v131 = clt_r(v129, v42);
					v132 = bic_r(v125, v131);
					v134 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v125, a0, v29, bsl_r(v132, v42, v129), 8u32);
					v135 = orr_r(v134, splat64(9259542123273814144u64 as u64));
					v138 = sub64(v135, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v140 = and_r(mvn_r(v134), v87);
					v142 = mvn_r(eor_r(v134, v87));
					v146 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v140, and_r(v142, mvn_r(v138))));
					v147 = sub_r(v82, v90);
					v149 = cge_r(v147, splat(8u32 as u32));
					v150 = bic_r(v125, v149);
					v158 = bsl_w(v150, and_r(v146, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v147), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v146);
					v159 = { let w0 = l64(v158); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v162 = bsl_r(v125, add_r(v91, (lo::<2, 4>(v159))), v91);
					if v126 {
						v166 = bsl_r(v125, add_r(v90, splat(8u32 as u32)), v90);
						(v89, v90, v91) = (v125, v166, v162);
						continue 'l4;
					} else {
						v94 = v162;
						break 'b9;
					}
				} else {
					v94 = v91;
					break 'b9;
				}
			} else {
				v94 = v91;
				break 'b9;
			}
		}
		'b14: {
			v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
			v108 = clt_r(v106, v42);
			v109 = bic_r(v5, v108);
			v111 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v109, v42, v106), 2u32);
			v113 = add_r(v84, (lo::<2, 4>(v111)));
			v115 = add_r(v113, mul_r(v94, splat(v103 as u32)));
			v117 = clt_r(v115, v42);
			v118 = bic_r(v5, v117);
			v120 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v118, v42, v115), 8u32);
			if ((v103 >= 8u32)) {
				v169 = (!0u64);
				v176 = v169;
				break 'b14;
			} else {
				v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v176 = v174;
				break 'b14;
			}
		}
		return and_r(v120, splat64(v176 as u64));
	}
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i8f710e8b2f2947a3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v78: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: bool;
	let mut v117: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v138: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v167: R<2>;
	let mut v152: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v210: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = cat_w(a3, R([vdupq_n_u32(0); 2]));
		v24 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
		v26 = add64(shrv64(v22, and_r(lo::<2, 4>(v24), splat(63))), splat64(1u64 as u64));
		v27 = { let w0 = l64(v26); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v29 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v27)));
		v35 = sub64(v22, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v29, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v24), splat(63))));
		v36 = add_r(a2, v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = add_r(v36, splat(v37 as u32));
		v39 = and_r(v38, splat(63u32 as u32));
		v42 = lo::<2, 4>(shrv64(v35, and_r(lo::<2, 4>(cat_w(v39, R([vdupq_n_u32(0); 2]))), splat(63))));
		v44 = add_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v42);
		v46 = clt_r(v39, splat(32u32 as u32));
		v47 = bic_r(v4, v46);
		v50 = bsl_r(v47, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v38, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v52 = add_r(v50, splat(((18446744073709551615u64 as u32)) as u32));
		v54 = and_r((lo::<2, 4>(v35)), v52);
		v57 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v60 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v57), 1);
		v65 = cne_r(and_r(ne64(and_r(v60, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v66 = and_r(v4, v65);
		v67 = bic_r(v4, v65);
		v68 = any(&v66);
		if v68 {
			v73 = iad459fdf1b96b1f2(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v66, a0, add_r(a1, and_r((lo::<2, 4>(v60)), splat(v37 as u32))), v54);
			v74 = bsl_w(v66, v73, splat64(0u64 as u64));
			v77 = v74;
			break 'b3;
		} else {
			v77 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v78 = any(&v67);
		if v78 {
			'b11: {
				v82 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, a1), 1);
				v83 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, a1, a2, a3);
				v84 = bsl_r(v67, v83, splat(0u32 as u32));
				v88 = cne_r(and_r(ceq_r(v82, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v89 = and_r(v67, v88);
				v90 = bic_r(v67, v88);
				v91 = any(&v89);
				if v91 {
					'b14: {
						v98 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v84), 1);
						v99 = bsl_r(v89, v98, splat(0u32 as u32));
						v101 = bsl_w(v89, cat_w(v99, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
						v102 = add_r(a1, splat(4u32 as u32));
						v105 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v102), 1);
						v106 = bsl_r(v89, v105, splat(0u32 as u32));
						v110 = cne_r(and_r(ceq_r(v106, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v111 = and_r(v89, v110);
						v112 = bic_r(v89, v110);
						v113 = bsl_w(v111, v101, splat64(0u64 as u64));
						v114 = any(&v112);
						if v114 {
							'b17: {
								v128 = cne_r(and_r(ceq_r(v106, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v129 = and_r(v112, v128);
								v130 = bic_r(v112, v128);
								v133 = bsl_w(v129, sx64(v99), splat64(0u64 as u64));
								v134 = any(&v130);
								if v134 {
									'b19: {
										v144 = bsl_r(v130, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v106.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v147 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v130, v144), 1);
										v148 = bsl_r(v130, v147, splat(0u32 as u32));
										if v134 {
											(v154, v155, v156, v157, v158) = (v130, splat(0u32 as u32), v148, splat(0u32 as u32), v12);
											'l18: loop {
												'b24: {
													v162 = cne_r(and_r(clt_r(v155, v156), splat(1)), splat((0i64 as i32) as u32));
													v163 = and_r(v154, v162);
													v164 = bic_r(v154, v162);
													v165 = any(&v163);
													if v165 {
														v173 = add_r(v155, R(core::array::from_fn(|r| vshlq_u32(sub_r(v156, v155).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v176 = add_r(add_r(v144, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
														v179 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v163, v176), 1);
														v181 = and_r(cle_r(v179, a3), splat(1));
														v182 = add_r(v173, splat(1u32 as u32));
														v184 = cne_r(v181, splat((0i64 as i32) as u32));
														v185 = bic_r(v163, v184);
														v186 = bsl_r(v185, v155, v182);
														v187 = bsl_r(v185, v173, v156);
														v188 = bsl_r(v163, v186, v155);
														v189 = bsl_r(v163, v187, v156);
														(v192, v193) = (v188, v189);
														break 'b24;
													} else {
														(v192, v193) = (v155, v156);
														break 'b24;
													}
												}
												v194 = bsl_r(v164, v192, v157);
												v195 = orr_r(v158, v164);
												v196 = bic_r(v154, v195);
												v197 = any(&v196);
												if v197 {
													(v154, v155, v156, v157, v158) = (v196, v192, v193, v194, v195);
													continue 'l18;
												} else {
													v167 = v194;
													break 'b19;
												}
											}
										} else {
											v167 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v134 {
										v203 = add_r(add_r(v144, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v206 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v130, v203), 1);
										v210 = bsl_w(v130, orr_r(shl64(cat_w(v206, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v101), v133);
										v151 = v210;
										break 'b17;
									} else {
										v151 = v133;
										break 'b17;
									}
								} else {
									v151 = v133;
									break 'b17;
								}
							}
							v152 = bsl_w(v112, v151, v113);
							v137 = v152;
							break 'b14;
						} else {
							v137 = v113;
							break 'b14;
						}
					}
					v138 = bsl_w(v89, v137, splat64(0u64 as u64));
					v117 = v138;
					break 'b11;
				} else {
					v117 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v120 = ld_u64(base_on(&v90, 0u64.wrapping_add((a0 as u64))), ix_on(v90, v84), 1);
			v122 = bsl_w(v67, bsl_w(v90, v120, v117), v77);
			v94 = v122;
			break 'b8;
		} else {
			v94 = v77;
			break 'b8;
		}
	}
	return v94;
}

/// `intern_scan`'s chunk of every lane.
pub(super) unsafe fn i8f900d1a9c2876fc(cx: Cx) {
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
	i06a960fc1dd4b4bd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `text_hex`, called.
pub(super) unsafe fn i8fc7418562f9f219(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v37: R<2>;
	let mut v44: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v95: R<2>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = ld_u8(base_on(&v18, 0u64.wrapping_add((a0 as u64))), ix_on(v18, a1), 1);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v40), 1);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 2]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<2, 4>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `own_bloom_hash`, called.
pub(super) unsafe fn i8ff25d4acd8eb3ad(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v34: R<4>;
	let mut v41: bool;
	let mut v36: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v66: R<2>;
	'b4: {
		v2 = k;
		v15 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v16 = add_r(v15, splat(4u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v16), 1);
		v20 = add_r(v15, splat(8u32 as u32));
		v21 = add_r(v20, splat(0u32 as u32));
		v24 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v21), 1);
		v26 = ia73b35ea113d18cb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v24);
		v28 = cgt_r(v19, splat(1u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			(v38, v39, v40) = (v29, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v41 = any(&v38);
					if v41 {
						v49 = clt_r(v39, v19);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							v54 = add_r(v20, v39);
							v57 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v50, v54), 1);
							v59 = ia73b35ea113d18cb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, a0, a3, v57);
							v61 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, 0u64, 0u32, v40, v59);
							v62 = bsl_w(v50, v61, v40);
							if v51 {
								v66 = bsl_r(v50, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40) = (v50, v66, v62);
								continue 'l3;
							} else {
								v43 = v62;
								break 'b9;
							}
						} else {
							v43 = v40;
							break 'b9;
						}
					} else {
						v43 = v40;
						break 'b9;
					}
				}
				v44 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v29, 0u64, 0u32, v43, 24301u64);
				v46 = bsl_w(v29, v44, v26);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = v26;
			break 'b4;
		}
	}
	v36 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v34);
	return v36;
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn i905467efb8796150(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v124: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v141: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v136: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v167: bool;
	let mut v199: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<4>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v223: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<4>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v249: R<4>;
	let mut v211: R<4>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v268: R<4>;
	let mut v250: bool;
	let mut v259: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v283: R<4>;
	let mut v287: R<4>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<4>;
	let mut v331: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v343: R<4>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v366: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v382: R<4>;
	let mut v386: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v419: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v356: R<4>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v435: bool;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v445: R<4>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v455: R<2>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v481: R<4>;
	let mut v485: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v495: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v506: R<4>;
	let mut v510: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v522: R<4>;
	let mut v525: R<4>;
	let mut v530: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v545: R<4>;
	let mut v549: R<4>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v559: R<4>;
	let mut v562: R<4>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v33 = (l64(a0)[first(&v8) & 7] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v8, v35);
		v37 = any(&v36);
		if v37 {
			v39 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v42 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v8);
			v46 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
			v51 = lda_u64(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v55 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v46, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
			v59 = cne_r(and_r(ge64(v47, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v60 = bic_r(v8, v59);
			v61 = bsl_w(v60, v55, splat64(18446744073709551615u64 as u64));
			v65 = cne_r(and_r(ceq_r(v42, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
			v66 = and_r(v8, v65);
			v67 = bic_r(v8, v65);
			v68 = bsl_w(v66, v51, splat64(0u64 as u64));
			v69 = any(&v67);
			if v69 {
				'b8: {
					v75 = add_r(a1, splat(48u32 as u32));
					v78 = lda_u32(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 2]))), v67);
					v80 = v78;
					v81 = (18446744073709551608u64 as u32);
					v82 = and_r(v75, splat(v81 as u32));
					v85 = bsl_r(v67, add_r(v82, mul_r(v80, splat(8u32 as u32))), splat(0u32 as u32));
					v89 = cne_r(and_r(ceq_r(v42, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v90 = and_r(v67, v89);
					v91 = bic_r(v67, v89);
					v92 = any(&v90);
					if v92 {
						v95 = mul64(v39, v47);
						v97 = lo::<2, 4>(shr64(v95, (6u64 as u32) % 64));
						v99 = and_r((lo::<2, 4>(v95)), splat(63u32 as u32));
						v101 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
						v104 = lda_u64(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 2]))), v90);
						v108 = lda_u64(add64(a0, cat_w(add_r(v101, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
						v111 = shrv64(v104, and_r(lo::<2, 4>(cat_w(and_r(v99, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v112 = shl64(v108, (1u64 as u32) % 64);
						v120 = bsl_w(v90, add64(v51, and_r(orr_r(v111, shlv64(v112, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v99), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
						v123 = v120;
						break 'b8;
					} else {
						v123 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				'b13: {
					v124 = any(&v91);
					if v124 {
						'b16: {
							v129 = cne_r(and_r(ceq_r(v42, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v130 = and_r(v91, v129);
							v131 = bic_r(v91, v129);
							v132 = any(&v130);
							if v132 {
								'b17: {
									v141 = lda_u64(add64(a0, cat_w(add_r(a1, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
									v145 = lda_u64(add64(a0, cat_w(add_r(a1, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
									v146 = bsl_w(v130, v145, splat64(0u64 as u64));
									v149 = sar64(v141, ((16i64 as i64) as u32) % 64);
									v150 = and_r(v141, splat64(65535u64 as u64));
									v151 = mul64(v39, v149);
									v155 = bsl_w(v130, add64(v151, shr64(mul64(v39, v150), (16u64 as u32) % 64)), splat64(0u64 as u64));
									v157 = and_r(eq64(v47, splat64(0u64 as u64)), splat(1));
									v159 = bsl_w(v130, mul64(v39, v47), splat64(0u64 as u64));
									v161 = cne_r(v157, splat((0i64 as i32) as u32));
									v162 = bic_r(v130, v161);
									v163 = any(&v162);
									if v163 {
										v170 = lo::<2, 4>(shr64(v159, (6u64 as u32) % 64));
										v172 = and_r((lo::<2, 4>(v159)), splat(63u32 as u32));
										v174 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v177 = lda_u64(add64(a0, cat_w(v174, R([vdupq_n_u32(0); 2]))), v162);
										v181 = lda_u64(add64(a0, cat_w(add_r(v174, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v162);
										v184 = shrv64(v177, and_r(lo::<2, 4>(cat_w(and_r(v172, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v185 = shl64(v181, (1u64 as u32) % 64);
										v192 = bsl_w(v162, and_r(orr_r(v184, shlv64(v185, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v172), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61), splat64(0u64 as u64));
										v195 = v192;
										break 'b17;
									} else {
										v195 = splat64(0u64 as u64);
										break 'b17;
									}
								}
								v199 = bsl_w(v130, add64(add64(add64(v51, v155), v146), v195), splat64(0u64 as u64));
								v166 = v199;
								break 'b16;
							} else {
								v166 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						'b22: {
							v167 = any(&v131);
							if v167 {
								'b25: {
									v204 = cne_r(and_r(ceq_r(v42, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
									v205 = and_r(v131, v204);
									v206 = bic_r(v131, v204);
									v207 = any(&v205);
									if v207 {
										'b27: {
											v216 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v218 = bsl_w(v205, cat_w(v216, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
											v223 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v218)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v227 = cne_r(and_r(ge64(v218, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v228 = bic_r(v205, v227);
											v230 = bsl_w(v205, bsl_w(v228, v223, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
											v234 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v235 = cat_w(v234, R([vdupq_n_u32(0); 2]));
											v236 = add_r(a1, splat(56u32 as u32));
											v239 = lda_u32(add64(a0, cat_w(v236, R([vdupq_n_u32(0); 2]))), v205);
											v241 = v239;
											v242 = and_r(v236, splat(v81 as u32));
											v245 = bsl_r(v205, add_r(v242, mul_r(v241, splat(8u32 as u32))), splat(0u32 as u32));
											v246 = bsl_w(v205, v235, splat64(0u64 as u64));
											if v207 {
												(v252, v253, v254, v255, v256, v257) = (v205, v246, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v12);
												'l26: loop {
													'b37: {
														v259 = bsl_w(v252, sub64(v253, v254), v255);
														v263 = cne_r(and_r(lt64(splat64(1u64 as u64), v259), splat(1)), splat((0i64 as i32) as u32));
														v264 = and_r(v252, v263);
														v265 = bic_r(v252, v263);
														v266 = any(&v264);
														if v266 {
															v273 = add64(v254, shr64(v259, (1u64 as u32) % 64));
															v274 = mul64(v273, v218);
															v276 = lo::<2, 4>(shr64(v274, (6u64 as u32) % 64));
															v278 = and_r((lo::<2, 4>(v274)), splat(63u32 as u32));
															v280 = add_r(v245, R(core::array::from_fn(|r| vshlq_u32(v276.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
															v283 = lda_u64(add64(a0, cat_w(v280, R([vdupq_n_u32(0); 2]))), v264);
															v287 = lda_u64(add64(a0, cat_w(add_r(v280, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
															v290 = shrv64(v283, and_r(lo::<2, 4>(cat_w(and_r(v278, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
															v291 = shl64(v287, (1u64 as u32) % 64);
															v301 = cne_r(and_r(ge64(v39, and_r(orr_r(v290, shlv64(v291, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v278), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v230)), splat(1)), splat((0i64 as i32) as u32));
															v302 = bic_r(v264, v301);
															v303 = bsl_w(v302, v254, v273);
															v304 = bsl_w(v302, v273, v253);
															v305 = bsl_w(v264, v303, v254);
															v306 = bsl_w(v264, v304, v253);
															(v309, v310) = (v305, v306);
															break 'b37;
														} else {
															(v309, v310) = (v254, v253);
															break 'b37;
														}
													}
													v311 = bsl_w(v265, v309, v256);
													v312 = orr_r(v257, v265);
													v313 = bic_r(v252, v312);
													v314 = any(&v313);
													if v314 {
														(v252, v253, v254, v255, v256, v257) = (v313, v310, v309, v259, v311, v312);
														continue 'l26;
													} else {
														v268 = v311;
														break 'b27;
													}
												}
											} else {
												v268 = splat64(0u64 as u64);
												break 'b27;
											}
										}
										if v207 {
											v318 = mul64(v268, v47);
											v320 = lo::<2, 4>(shr64(v318, (6u64 as u32) % 64));
											v322 = and_r((lo::<2, 4>(v318)), splat(63u32 as u32));
											v324 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v327 = lda_u64(add64(a0, cat_w(v324, R([vdupq_n_u32(0); 2]))), v205);
											v331 = lda_u64(add64(a0, cat_w(add_r(v324, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
											v334 = shrv64(v327, and_r(lo::<2, 4>(cat_w(and_r(v322, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v335 = shl64(v331, (1u64 as u32) % 64);
											v343 = bsl_w(v205, add64(v51, and_r(orr_r(v334, shlv64(v335, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v322), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
											v249 = v343;
											break 'b25;
										} else {
											v249 = splat64(0u64 as u64);
											break 'b25;
										}
									} else {
										v249 = splat64(0u64 as u64);
										break 'b25;
									}
								}
								'b36: {
									v250 = any(&v206);
									if v250 {
										'b38: {
											v349 = cne_r(and_r(ceq_r(v42, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
											v350 = and_r(v206, v349);
											v351 = bic_r(v206, v349);
											v352 = any(&v350);
											if v352 {
												v361 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v362 = cat_w(v361, R([vdupq_n_u32(0); 2]));
												v366 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v361, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v370 = cne_r(and_r(ge64(v362, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v371 = bic_r(v350, v370);
												v372 = bsl_w(v371, v366, splat64(18446744073709551615u64 as u64));
												v373 = mul64(v39, v362);
												v375 = lo::<2, 4>(shr64(v373, (6u64 as u32) % 64));
												v377 = and_r((lo::<2, 4>(v373)), splat(63u32 as u32));
												v379 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v375.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v382 = lda_u64(add64(a0, cat_w(v379, R([vdupq_n_u32(0); 2]))), v350);
												v386 = lda_u64(add64(a0, cat_w(add_r(v379, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v389 = shrv64(v382, and_r(lo::<2, 4>(cat_w(and_r(v377, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v390 = shl64(v386, (1u64 as u32) % 64);
												v396 = and_r(orr_r(v389, shlv64(v390, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v377), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v372);
												v397 = add_r(a1, splat(56u32 as u32));
												v400 = lda_u32(add64(a0, cat_w(v397, R([vdupq_n_u32(0); 2]))), v350);
												v402 = v400;
												v403 = and_r(v397, splat(v81 as u32));
												v405 = add_r(v403, mul_r(v402, splat(8u32 as u32)));
												v406 = mul64(v396, v47);
												v408 = lo::<2, 4>(shr64(v406, (6u64 as u32) % 64));
												v410 = and_r((lo::<2, 4>(v406)), splat(63u32 as u32));
												v412 = add_r(v405, R(core::array::from_fn(|r| vshlq_u32(v408.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v415 = lda_u64(add64(a0, cat_w(v412, R([vdupq_n_u32(0); 2]))), v350);
												v419 = lda_u64(add64(a0, cat_w(add_r(v412, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v422 = shrv64(v415, and_r(lo::<2, 4>(cat_w(and_r(v410, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v423 = shl64(v419, (1u64 as u32) % 64);
												v431 = bsl_w(v350, add64(v51, and_r(orr_r(v422, shlv64(v423, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v410), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61)), splat64(0u64 as u64));
												v434 = v431;
												break 'b38;
											} else {
												v434 = splat64(0u64 as u64);
												break 'b38;
											}
										}
										'b43: {
											v435 = any(&v351);
											if v435 {
												v440 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v441 = cat_w(v440, R([vdupq_n_u32(0); 2]));
												v445 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v440, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v449 = cne_r(and_r(ge64(v441, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v450 = bic_r(v351, v449);
												v451 = bsl_w(v450, v445, splat64(18446744073709551615u64 as u64));
												v455 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v456 = cat_w(v455, R([vdupq_n_u32(0); 2]));
												v457 = add_r(a1, splat(56u32 as u32));
												v460 = lda_u32(add64(a0, cat_w(v457, R([vdupq_n_u32(0); 2]))), v351);
												v462 = v460;
												v463 = and_r(v457, splat(v81 as u32));
												v465 = add_r(v463, mul_r(v462, splat(8u32 as u32)));
												v470 = shl64(add64(shr64(add64(mul64(v456, v47), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
												v471 = shr64(v39, (7u64 as u32) % 64);
												v472 = mul64(v471, v47);
												v474 = lo::<2, 4>(shr64(v472, (6u64 as u32) % 64));
												v476 = and_r((lo::<2, 4>(v472)), splat(63u32 as u32));
												v478 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v474.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v481 = lda_u64(add64(a0, cat_w(v478, R([vdupq_n_u32(0); 2]))), v351);
												v485 = lda_u64(add64(a0, cat_w(add_r(v478, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v488 = shrv64(v481, and_r(lo::<2, 4>(cat_w(and_r(v476, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v489 = shl64(v485, (1u64 as u32) % 64);
												v495 = and_r(orr_r(v488, shlv64(v489, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v476), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v61);
												v497 = add64(v470, mul64(v471, v441));
												v499 = lo::<2, 4>(shr64(v497, (6u64 as u32) % 64));
												v501 = and_r((lo::<2, 4>(v497)), splat(63u32 as u32));
												v503 = add_r(v465, R(core::array::from_fn(|r| vshlq_u32(v499.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v506 = lda_u64(add64(a0, cat_w(v503, R([vdupq_n_u32(0); 2]))), v351);
												v510 = lda_u64(add64(a0, cat_w(add_r(v503, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v513 = shrv64(v506, and_r(lo::<2, 4>(cat_w(and_r(v501, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v514 = shl64(v510, (1u64 as u32) % 64);
												v520 = and_r(orr_r(v513, shlv64(v514, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v501), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v451);
												v521 = and_r(v520, splat64(127u64 as u64));
												v522 = shr64(v520, (7u64 as u32) % 64);
												v525 = add64(v522, mul64(and_r(v39, splat64(127u64 as u64)), v521));
												v530 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v521)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v534 = cne_r(and_r(ge64(v521, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v535 = bic_r(v351, v534);
												v536 = bsl_w(v535, v530, splat64(18446744073709551615u64 as u64));
												v538 = lo::<2, 4>(shr64(v525, (6u64 as u32) % 64));
												v540 = and_r((lo::<2, 4>(v525)), splat(63u32 as u32));
												v542 = add_r(v85, R(core::array::from_fn(|r| vshlq_u32(v538.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v545 = lda_u64(add64(a0, cat_w(v542, R([vdupq_n_u32(0); 2]))), v351);
												v549 = lda_u64(add64(a0, cat_w(add_r(v542, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v351);
												v552 = shrv64(v545, and_r(lo::<2, 4>(cat_w(and_r(v540, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v553 = shl64(v549, (1u64 as u32) % 64);
												v559 = and_r(orr_r(v552, shlv64(v553, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v540), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v536);
												v562 = bsl_w(v351, add64(add64(v51, v495), v559), v434);
												v565 = v562;
												break 'b43;
											} else {
												v565 = v434;
												break 'b43;
											}
										}
										v566 = bsl_w(v206, v565, v249);
										v355 = v566;
										break 'b36;
									} else {
										v355 = v249;
										break 'b36;
									}
								}
								v356 = bsl_w(v131, v355, v166);
								v210 = v356;
								break 'b22;
							} else {
								v210 = v166;
								break 'b22;
							}
						}
						v211 = bsl_w(v91, v210, v123);
						v135 = v211;
						break 'b13;
					} else {
						v135 = v123;
						break 'b13;
					}
				}
				v136 = bsl_w(v67, v135, v68);
				v73 = v136;
				break 'b5;
			} else {
				v73 = v68;
				break 'b5;
			}
		} else {
			v71 = iad459fdf1b96b1f2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v33, a1, a2);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `perm_span`, called.
pub(super) unsafe fn i9068ca621a4b61de(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i282f60a35053db8f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `bloom_x`, called.
pub(super) unsafe fn i909392f6eb458546(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v21: R<2>;
	let mut v53: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	(v12, v13, v14, v15, v16) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v12);
			if v17 {
				v25 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v27 = clt_r(v13, splat(v25 as u32));
				v28 = and_r(v12, v27);
				v29 = any(&v28);
				if v29 {
					v33 = add_r(splat(64u32 as u32), mul_r(v13, splat(16u32 as u32)));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v28, v33), 1);
					v37 = ceq_r(v36, splat(16u32 as u32));
					v38 = v37;
					v39 = and_r(v28, v38);
					v41 = bsl_r(v39, sub_r(v14, splat(1u32 as u32)), v14);
					v44 = bsl_r(v39, ceq_r(v14, splat(0u32 as u32)), v37);
					v45 = and_r(v28, v44);
					v46 = bsl_r(v45, v13, v15);
					v47 = orr_r(v16, v45);
					v48 = bic_r(v28, v47);
					v49 = any(&v48);
					if v49 {
						v53 = bsl_r(v48, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16) = (v48, v53, v41, v46, v47);
						continue 'l1;
					} else {
						(v19, v20) = (v47, v46);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v1, v19);
		return bsl_r(v21, splat(4294967295u32 as u32), v20);
	}
}

/// `runs_claim`, called.
pub(super) unsafe fn i909a05587015e102(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v9 = (l64(a0)[first(&v3) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v16 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
				v18 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words2(splat(a1 as u32)); let ys = [0; 8]; let b = bits(&v3); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v19 = add_r(v18, splat(a1 as u32));
				v21 = cgt_r(v19, v16);
				v22 = and_r(v3, v21);
				v23 = any(&v22);
				if v23 {
					v29 = add64(a0, splat64(340u64 as u64));
					v31 = cgt_r(v18, v16);
					v32 = bic_r(v22, v31);
					{ let a = l64(v29); let xs = words2(sub_r(v19, bsl_r(v32, v16, v18))); let ys = [0; 8]; let b = bits(&v22); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					(v38, v39) = (v22, 4294967295u32);
					break 'b6;
				} else {
					(v38, v39) = (v6, v7);
					break 'b6;
				}
			}
			v40 = bic_r(v3, v38);
			v41 = bsl_r(v40, v18, splat(v39 as u32));
			v27 = v41;
			break 'b5;
		} else {
			v25 = i792c6eec1cd60777(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

