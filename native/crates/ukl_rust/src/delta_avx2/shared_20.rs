//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32f9811387b111d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i19b36036e57a9cb2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i332d1549513d7ade(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i4b1b1c786961aea3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i269768d27e6c6f49(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `order_fences_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3336370690e6a480(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	v4 = k;
	v43 = (l64(a3)[first(&v4)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v4, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 47104);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v4, v57);
		v59 = bic_r(v4, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				v123 = fla(cx.fp as u64 + 19968, 144);
				v124 = fla(cx.fp as u64 + 24576, 144);
				v125 = (l64(v72)[first(&v120)] as u64);
				v126 = (l64(v78)[first(&v120)] as u64);
				i775841d21b379631(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v120, v49, v125, v126);
				v128 = fla(cx.fp as u64 + 44544, 144);
				cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v120, 144);
				cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v120, 144);
				v132 = lda_u32(add64(v72, splat64(4u64 as u64)), v120);
				v133 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v120, v49, v132);
				v134 = fla(cx.fp as u64 + 20092, 144);
				v135 = ld_u32(((cx.fp as u64 + 20092)) as *const u8, iota(0), 144);
				v139 = add64(v133, cat_w(add_r(v135, mul_r(splat(8u32 as u32), v91)), R([vdupq_n_u32(0); 1])));
				v140 = fla(cx.fp as u64 + 20088, 144);
				v141 = ld_u32(((cx.fp as u64 + 20088)) as *const u8, iota(0), 144);
				v147 = lda_u32(add64(v133, cat_w(add_r(v141, mul_r(mul_r(splat(4u32 as u32), v91), splat(64u32 as u32))), R([vdupq_n_u32(0); 1]))), v120);
				v148 = fla(cx.fp as u64 + 20048, 144);
				v149 = ld_u32(((cx.fp as u64 + 20048)) as *const u8, iota(0), 144);
				v150 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v120, v123, v147, v149);
				sta_u64(v139, v120, v150);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9dc8ba57c333b3da(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i335f96b4f883e02e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v212: u64;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73216);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v124 = fla(cx.fp as u64 + 26624, 208);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 75776, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v120, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 37632, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56320, 64);
					cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 40960, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v120, 104);
						break 'b15;
					} else {
						i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v120, 104);
					v186 = fla(cx.fp as u64 + 44288, 352);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						i88c2df2feaa3fb9f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v120, 352);
						break 'b18;
					} else {
						ie334b6bd98c02555(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v170, v187, v192, v197);
						v209 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v120, 352);
						break 'b18;
					}
				}
				v212 = (l64(v88)[first(&v120)] as u64);
				iabf3711d0bc05137(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v186, v192, v212);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ieccf56d0110b0dc1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i337fb511ff2e2427(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	'b5: {
		v2 = k;
		v17 = (l64(a0)[first(&v2)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a3)[first(&v2)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 7424, 208);
				v29 = fla(cx.fp as u64 + 14080, 208);
				v30 = any(&v20);
				if v30 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v17, a1, a2, false);
					v41 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v45 = fla(cx.fp as u64 + 20736, 64);
				v46 = a1.wrapping_add(4u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v47 as u32));
				v49 = fla(cx.fp as u64 + 7628, 208);
				v50 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v51 = fla(cx.fp as u64 + 22784, 64);
				v52 = (l64(v48)[first(&v2)] as u64);
				v54 = eq64(v48, splat64(v52 as u64));
				v55 = bic_r(v2, v54);
				v56 = any(&v55);
				if v56 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v50);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v52, v50);
					v63 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v67 = (((v46 as u64)) as *const u32).read_unaligned();
			v68 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v67 as u32));
			v69 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v71 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v2);
			v75 = cne_r(v73, splat(0u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = any(&v76);
			if v77 {
				'b14: {
					cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
					v80 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v82 = lda_u32(add64(v80, splat64(0u64 as u64)), v76);
					v83 = fla(cx.fp as u64 + 25088, 216);
					v84 = (l64(v28)[first(&v76)] as u64);
					v86 = eq64(v28, splat64(v84 as u64));
					v87 = bic_r(v76, v86);
					v88 = any(&v87);
					if v88 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v92 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b14;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v96 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b14;
					}
				}
				'b17: {
					v99 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v100 = fla(cx.fp as u64 + 32000, 216);
					if v88 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v28);
						v103 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b17;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v84);
						v107 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v76, 216);
						break 'b17;
					}
				}
				v111 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
				v114 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v76);
				v117 = mul_r(v112, v116);
				v119 = cgt_r(v82, v117);
				v120 = bic_r(v76, v119);
				v121 = bsl_r(v120, v117, v82);
				v122 = fla(cx.fp as u64 + 7608, 208);
				v123 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
				v124 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v76, v123);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v76, 64);
				v126 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v128 = lda_u32(add64(v126, splat64(4u64 as u64)), v76);
				v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v128, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v133, v134) = (v76, splat(1u32 as u32));
				'l18: loop {
					'b23: {
						v135 = any(&v133);
						if v135 {
							v145 = clt_r(v134, v131);
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								v151 = bsl_r(v146, mul_r(v134, splat(2u32 as u32)), v134);
								(v133, v134) = (v146, v151);
								continue 'l18;
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					v137 = mul_r(v124, v134);
					v139 = cgt_r(v121, v137);
					v140 = bic_r(v76, v139);
					v142 = bsl_r(v76, bsl_r(v140, v137, v121), splat(0u32 as u32));
					v34 = v142;
					break 'b5;
				}
			} else {
				v34 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v32 = ie863e6e21a87a079(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, a1, a2, v21, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `state_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i338ee605338ffd3d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v11: R<1>;
	v0 = k;
	v5 = fla(cx.fp as u64 + 6400, 352);
	v6 = (cx.fp as u64 + 17664);
	i0ad4f7e76ac904cd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1, a2, a3);
	v8 = (cx.fp as u64 + 58880);
	{ let f = [(v8 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v6 as u64) as *mut u8, 352); }
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), [(v6 as u64); 8], &v0, 352);
	v11 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v5);
	return v11;
}

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33915cf7f64f9d03(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v143: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v183: R<2>;
	let mut v186: R<1>;
	let mut v191: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v201: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v202: R<1>;
	let mut v205: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v23 = (l64(a0)[first(&v3)] as u64);
	v25 = eq64(a0, splat64(v23 as u64));
	v26 = bic_r(v3, v25);
	v27 = (l64(a1)[first(&v3)] as u64);
	v29 = eq64(a1, splat64(v27 as u64));
	v30 = bic_r(v3, v29);
	v31 = orr_r(v26, v30);
	v32 = (l64(a2)[first(&v3)] as u64);
	v34 = eq64(a2, splat64(v32 as u64));
	v35 = bic_r(v3, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		v39 = fla(cx.fp as u64 + 3584, 472);
		cpy(at((cx.fp as u64 + 3584), iota(0), 472), l64(a2), &v3, 472);
		v41 = fla(cx.fp as u64 + 3804, 472);
		v42 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v43 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v42); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v44 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v45 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v44); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v46 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 472);
		v48 = cge_r(v43, v46);
		v49 = and_r(v3, v48);
		v50 = bic_r(v3, v49);
		v51 = any(&v50);
		if v51 {
			v55 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v50, a0, v39, v43);
			v56 = fla(cx.fp as u64 + 22272, 472);
			cpy(at((cx.fp as u64 + 22272), iota(0), 472), at((cx.fp as u64 + 3584), iota(0), 472), &v50, 472);
			v58 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v50, a0, v56, v43);
			v62 = lda_u32(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v50);
			v64 = cne_r(v62, splat(0u32 as u32));
			v65 = and_r(v50, v64);
			v66 = orr_r(v49, v65);
			v67 = bic_r(v50, v66);
			v68 = any(&v67);
			if v68 {
				v71 = lda_u64(a1, v67);
				v76 = lda_u32(add64(v71, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v67);
				v77 = lda_u64(a1, v67);
				v78 = add64(a1, splat64(20u64 as u64));
				v79 = lda_u32(v78, v67);
				v84 = lda_u64(add64(v77, cat_w(add_r(v79, mul_r(splat(8u32 as u32), v76)), R([vdupq_n_u32(0); 1]))), v67);
				v85 = add_r(v55, splat(32u32 as u32));
				v86 = (!3u32);
				v88 = cat_w(and_r(v85, splat(v86 as u32)), R([vdupq_n_u32(0); 1]));
				v91 = lda_u32(add64(a0, cat_w(v85, R([vdupq_n_u32(0); 1]))), v67);
				v95 = lo::<1, 2>(add64(v88, mul64(sx64(v91), splat64((4i64 as i64) as u64))));
				v96 = lo::<1, 2>(v84);
				v97 = fla(cx.fp as u64 + 3812, 472);
				v98 = ld_u32(((cx.fp as u64 + 3812)) as *const u8, iota(0), 472);
				v105 = lda_u32(add64(a0, cat_w(add_r(v95, mul_r(splat(4u32 as u32), and_r(v96, sub_r(v98, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v67);
				v107 = lo::<1, 2>(shr64(v84, (32u64 as u32) % 64));
				v108 = (!1u32);
				v109 = and_r(v107, splat(v108 as u32));
				(v112, v113, v114, v115) = (v67, v45, v9, splat(v10 as u32));
				'l7: loop {
					v116 = any(&v112);
					if v116 {
						v118 = cgt_r(v113, v105);
						v122 = and_r(v118, cgt_r(add_r(v113, splat(8u32 as u32)), v45));
						v123 = and_r(v112, v122);
						v124 = any(&v123);
						if v124 {
							'b16: {
								v127 = lda_u64(a1, v123);
								v128 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
								v136 = lda_u32(add64(v127, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v43, v128), v113), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v123);
								v137 = lda_u64(a1, v123);
								v138 = lda_u32(v78, v123);
								v143 = lda_u64(add64(v137, cat_w(add_r(v138, mul_r(splat(8u32 as u32), v136)), R([vdupq_n_u32(0); 1]))), v123);
								v148 = cne_r(and_r((lo::<1, 2>(shr64(v143, (32u64 as u32) % 64))), splat(v108 as u32)), v109);
								v149 = and_r(v123, v148);
								v150 = bic_r(v123, v114);
								v151 = bic_r(v150, v149);
								v152 = bic_r(v151, v66);
								v153 = any(&v152);
								if v153 {
									'b17: {
										v156 = add64(v39, splat64(232u64 as u64));
										v157 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
										v158 = bsl_r(v152, { let w0 = words1(v136); let w1 = words1(v157); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v159 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
										v160 = bsl_r(v152, { let w0 = words1(v76); let w1 = words1(v159); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v161 = add64(v39, splat64(56u64 as u64));
										v162 = cat_w(v43, R([vdupq_n_u32(0); 1]));
										v164 = add64(v161, mul64(v162, splat64(32u64 as u64)));
										v165 = add64(v39, splat64(16u64 as u64));
										v168 = lda_u32(add64(v165, mul64(v162, splat64(4u64 as u64))), v152);
										v169 = i5dcb79e02c8445e8(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v152, v156, v158, v160, v164, v168);
										v170 = v169;
										v171 = and_r(v152, v170);
										v172 = any(&v171);
										if v172 {
											v181 = add_r(v55, splat(48u32 as u32));
											v183 = cat_w(and_r(v181, splat(v86 as u32)), R([vdupq_n_u32(0); 1]));
											v186 = lda_u32(add64(a0, cat_w(v181, R([vdupq_n_u32(0); 1]))), v171);
											v191 = bsl_r(v171, (lo::<1, 2>(add64(v183, mul64(sx64(v186), splat64((4i64 as i64) as u64))))), v115);
											v195 = add64(a0, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v45)), R([vdupq_n_u32(0); 1])));
											v196 = lda_u32(v195, v171);
											sta_u32(v195, v171, orr_r(v196, splat(1u32 as u32)));
											v201 = v191;
											break 'b17;
										} else {
											v201 = v115;
											break 'b17;
										}
									}
									v202 = orr_r(v114, v152);
									(v175, v176) = (v202, v201);
									break 'b16;
								} else {
									(v175, v176) = (v114, v115);
									break 'b16;
								}
							}
							v177 = bic_r(v123, v175);
							v178 = bic_r(v177, v66);
							v179 = any(&v178);
							if v179 {
								v205 = bsl_r(v178, sub_r(v113, splat(1u32 as u32)), v113);
								(v112, v113, v114, v115) = (v178, v205, v175, v176);
								continue 'l7;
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
		i5b8255357aa88547(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, v27, v32, a3, a4);
		return ;
	}
}

/// `semi_change_semi_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3395adc5d725fb2f(cx: Cx) {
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
	i1e605d3302d42234(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i339e00960738bb6e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v3 = k;
	v8 = i813bca1324481052(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = i55675f0495dd1530(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), (lo::<1, 2>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<1, 2>(v11));
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33b0f374eca0e536(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v14, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = ib1894d16cb252144(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33e0adb74d5d3cec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v187: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73216);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 208);
				v107 = fla(cx.fp as u64 + 26624, 208);
				i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v94, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 37632, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 40960, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v94, 104);
				v165 = fla(cx.fp as u64 + 44288, 352);
				v166 = (l64(v112)[first(&v94)] as u64);
				v168 = eq64(v112, splat64(v166 as u64));
				v169 = bic_r(v94, v168);
				v170 = orr_r(v152, v169);
				v172 = splat(if ((v135 == v135)) { u32::MAX } else { 0 });
				v173 = bic_r(v94, v172);
				v174 = orr_r(v170, v173);
				v175 = (l64(v136)[first(&v94)] as u64);
				v177 = eq64(v136, splat64(v175 as u64));
				v178 = bic_r(v94, v177);
				v179 = orr_r(v174, v178);
				v180 = any(&v179);
				if v180 {
					i88c2df2feaa3fb9f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				} else {
					ie334b6bd98c02555(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v149, v166, v135, v175);
					v187 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				}
			}
			i5f51cbe6d09ebd79(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v165, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `text_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34182ff7ad3e1988(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v28: R<1>;
	v0 = k;
	v4 = 0u32;
	v7 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v8 = fla(cx.fp as u64 + 768, 4);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v11, v12, v13) = (v0, splat(v4 as u32), splat(0u32 as u32));
	'l1: loop {
		v14 = any(&v11);
		if v14 {
			v16 = fla(cx.fp as u64 + 1024, 4);
			v17 = i3acbde4079f80eac(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v11, splat64(a0 as u64), v8, v16);
			v18 = bsl_r(v11, v17, v12);
			v19 = cne_r(v17, splat(0u32 as u32));
			v22 = and_r(v19, cne_r(v18, splat(4294967295u32 as u32)));
			v23 = and_r(v11, v22);
			v24 = any(&v23);
			if v24 {
				v28 = bsl_r(v23, add_r(v13, v18), v13);
				(v11, v12, v13) = (v23, v18, v28);
				continue 'l1;
			} else {
				return v13;
			}
		} else {
			return v13;
		}
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i341adae05c0af1bf(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v27: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v43: R<1>;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(v23, v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, a0, a1, v23);
							v38 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v43 = bsl_r(v32, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24) = (v32, v43, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = id56fd7e828030437(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `drop_parts_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i344be4513f40b9df(cx: Cx) {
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
	ia2bf5139e878a81e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i349185b7f9611b7e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v301: R<1>;
	let mut v309: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v385: R<1>;
	let mut v393: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v403: R<1>;
	let mut v404: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v425: R<2>;
	let mut v427: R<1>;
	let mut v435: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v469: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (l64(a3)[first(&v13)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v13, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 37376);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v13, v73);
		v75 = bic_r(v13, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				'b12: {
					v139 = add64(v94, splat64(20u64 as u64));
					v140 = lda_u32(v139, v136);
					v144 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v145 = and_r(v136, v144);
					v146 = bic_r(v136, v144);
					v147 = any(&v145);
					if v147 {
						v151 = lda_u32(add64(v88, splat64(16u64 as u64)), v145);
						v152 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v65, v151);
						v154 = lda_u32(add64(v152, splat64(320u64 as u64)), v145);
						v155 = add_r(splat(320u32 as u32), v154);
						v157 = lda_u32(add64(v152, splat64(616u64 as u64)), v145);
						v159 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v155, v157).0[r], vdupq_n_s32(-2))));
						v162 = v159;
						break 'b12;
					} else {
						v162 = splat(v43 as u32);
						break 'b12;
					}
				}
				'b15: {
					v165 = clt_r(v107, bsl_r(v146, splat(0u32 as u32), v162));
					v166 = and_r(v136, v165);
					v167 = any(&v166);
					if v167 {
						v169 = add64(v88, splat64(16u64 as u64));
						v170 = lda_u32(v169, v166);
						v171 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v166, v65, v170);
						v172 = lda_u32(v169, v166);
						v173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v166, v65, v172);
						v175 = lda_u32(add64(v173, splat64(616u64 as u64)), v166);
						sta_u32(add64(v171, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v166, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v183 = lda_u32(v139, v136);
					v187 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v183.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v188 = and_r(v136, v187);
					v189 = bic_r(v136, v187);
					v190 = any(&v188);
					if v190 {
						v193 = lda_u32(add64(v88, splat64(20u64 as u64)), v188);
						v194 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v188, v65, v193);
						v196 = lda_u32(add64(v194, splat64(320u64 as u64)), v188);
						v197 = add_r(splat(320u32 as u32), v196);
						v199 = lda_u32(add64(v194, splat64(616u64 as u64)), v188);
						v201 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v197, v199).0[r], vdupq_n_s32(-2))));
						v204 = v201;
						break 'b18;
					} else {
						v204 = splat(v43 as u32);
						break 'b18;
					}
				}
				'b21: {
					v207 = clt_r(v107, bsl_r(v189, splat(0u32 as u32), v204));
					v208 = and_r(v136, v207);
					v209 = any(&v208);
					if v209 {
						v211 = add64(v88, splat64(20u64 as u64));
						v212 = lda_u32(v211, v208);
						v213 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v208, v65, v212);
						v214 = lda_u32(v211, v208);
						v215 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v208, v65, v214);
						v217 = lda_u32(add64(v215, splat64(616u64 as u64)), v208);
						sta_u32(add64(v213, cat_w(add_r(v217, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v208, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v225 = lda_u32(v139, v136);
					v229 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v225.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v230 = and_r(v136, v229);
					v231 = bic_r(v136, v229);
					v232 = any(&v230);
					if v232 {
						v235 = lda_u32(add64(v88, splat64(24u64 as u64)), v230);
						v236 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v230, v65, v235);
						v238 = lda_u32(add64(v236, splat64(320u64 as u64)), v230);
						v239 = add_r(splat(320u32 as u32), v238);
						v241 = lda_u32(add64(v236, splat64(616u64 as u64)), v230);
						v243 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v239, v241).0[r], vdupq_n_s32(-2))));
						v246 = v243;
						break 'b24;
					} else {
						v246 = splat(v43 as u32);
						break 'b24;
					}
				}
				'b27: {
					v249 = clt_r(v107, bsl_r(v231, splat(0u32 as u32), v246));
					v250 = and_r(v136, v249);
					v251 = any(&v250);
					if v251 {
						v253 = add64(v88, splat64(24u64 as u64));
						v254 = lda_u32(v253, v250);
						v255 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v250, v65, v254);
						v256 = lda_u32(v253, v250);
						v257 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v250, v65, v256);
						v259 = lda_u32(add64(v257, splat64(616u64 as u64)), v250);
						sta_u32(add64(v255, cat_w(add_r(v259, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v250, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v267 = lda_u32(v139, v136);
					v271 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v267.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v272 = and_r(v136, v271);
					v273 = bic_r(v136, v271);
					v274 = any(&v272);
					if v274 {
						v277 = lda_u32(add64(v88, splat64(28u64 as u64)), v272);
						v278 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v272, v65, v277);
						v280 = lda_u32(add64(v278, splat64(320u64 as u64)), v272);
						v281 = add_r(splat(320u32 as u32), v280);
						v283 = lda_u32(add64(v278, splat64(616u64 as u64)), v272);
						v285 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v281, v283).0[r], vdupq_n_s32(-2))));
						v288 = v285;
						break 'b30;
					} else {
						v288 = splat(v43 as u32);
						break 'b30;
					}
				}
				'b33: {
					v291 = clt_r(v107, bsl_r(v273, splat(0u32 as u32), v288));
					v292 = and_r(v136, v291);
					v293 = any(&v292);
					if v293 {
						v295 = add64(v88, splat64(28u64 as u64));
						v296 = lda_u32(v295, v292);
						v297 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v292, v65, v296);
						v298 = lda_u32(v295, v292);
						v299 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v292, v65, v298);
						v301 = lda_u32(add64(v299, splat64(616u64 as u64)), v292);
						sta_u32(add64(v297, cat_w(add_r(v301, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v292, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v309 = lda_u32(v139, v136);
					v313 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v309.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v314 = and_r(v136, v313);
					v315 = bic_r(v136, v313);
					v316 = any(&v314);
					if v316 {
						v319 = lda_u32(add64(v88, splat64(32u64 as u64)), v314);
						v320 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v314, v65, v319);
						v322 = lda_u32(add64(v320, splat64(320u64 as u64)), v314);
						v323 = add_r(splat(320u32 as u32), v322);
						v325 = lda_u32(add64(v320, splat64(616u64 as u64)), v314);
						v327 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v323, v325).0[r], vdupq_n_s32(-2))));
						v330 = v327;
						break 'b36;
					} else {
						v330 = splat(v43 as u32);
						break 'b36;
					}
				}
				'b39: {
					v333 = clt_r(v107, bsl_r(v315, splat(0u32 as u32), v330));
					v334 = and_r(v136, v333);
					v335 = any(&v334);
					if v335 {
						v337 = add64(v88, splat64(32u64 as u64));
						v338 = lda_u32(v337, v334);
						v339 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v334, v65, v338);
						v340 = lda_u32(v337, v334);
						v341 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v334, v65, v340);
						v343 = lda_u32(add64(v341, splat64(616u64 as u64)), v334);
						sta_u32(add64(v339, cat_w(add_r(v343, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v334, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v351 = lda_u32(v139, v136);
					v355 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v351.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v356 = and_r(v136, v355);
					v357 = bic_r(v136, v355);
					v358 = any(&v356);
					if v358 {
						v361 = lda_u32(add64(v88, splat64(36u64 as u64)), v356);
						v362 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v356, v65, v361);
						v364 = lda_u32(add64(v362, splat64(320u64 as u64)), v356);
						v365 = add_r(splat(320u32 as u32), v364);
						v367 = lda_u32(add64(v362, splat64(616u64 as u64)), v356);
						v369 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v365, v367).0[r], vdupq_n_s32(-2))));
						v372 = v369;
						break 'b42;
					} else {
						v372 = splat(v43 as u32);
						break 'b42;
					}
				}
				'b45: {
					v375 = clt_r(v107, bsl_r(v357, splat(0u32 as u32), v372));
					v376 = and_r(v136, v375);
					v377 = any(&v376);
					if v377 {
						v379 = add64(v88, splat64(36u64 as u64));
						v380 = lda_u32(v379, v376);
						v381 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v376, v65, v380);
						v382 = lda_u32(v379, v376);
						v383 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v376, v65, v382);
						v385 = lda_u32(add64(v383, splat64(616u64 as u64)), v376);
						sta_u32(add64(v381, cat_w(add_r(v385, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v376, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v393 = lda_u32(v139, v136);
					v397 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v393.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v398 = and_r(v136, v397);
					v399 = bic_r(v136, v397);
					v400 = any(&v398);
					if v400 {
						v403 = lda_u32(add64(v88, splat64(40u64 as u64)), v398);
						v404 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v398, v65, v403);
						v406 = lda_u32(add64(v404, splat64(320u64 as u64)), v398);
						v407 = add_r(splat(320u32 as u32), v406);
						v409 = lda_u32(add64(v404, splat64(616u64 as u64)), v398);
						v411 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v407, v409).0[r], vdupq_n_s32(-2))));
						v414 = v411;
						break 'b48;
					} else {
						v414 = splat(v43 as u32);
						break 'b48;
					}
				}
				'b51: {
					v417 = clt_r(v107, bsl_r(v399, splat(0u32 as u32), v414));
					v418 = and_r(v136, v417);
					v419 = any(&v418);
					if v419 {
						v421 = add64(v88, splat64(40u64 as u64));
						v422 = lda_u32(v421, v418);
						v423 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v418, v65, v422);
						v424 = lda_u32(v421, v418);
						v425 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v418, v65, v424);
						v427 = lda_u32(add64(v425, splat64(616u64 as u64)), v418);
						sta_u32(add64(v423, cat_w(add_r(v427, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v418, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v435 = lda_u32(v139, v136);
					v439 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v435.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v440 = and_r(v136, v439);
					v441 = bic_r(v136, v439);
					v442 = any(&v440);
					if v442 {
						v445 = lda_u32(add64(v88, splat64(44u64 as u64)), v440);
						v446 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v440, v65, v445);
						v448 = lda_u32(add64(v446, splat64(320u64 as u64)), v440);
						v449 = add_r(splat(320u32 as u32), v448);
						v451 = lda_u32(add64(v446, splat64(616u64 as u64)), v440);
						v453 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v449, v451).0[r], vdupq_n_s32(-2))));
						v456 = v453;
						break 'b54;
					} else {
						v456 = splat(v43 as u32);
						break 'b54;
					}
				}
				v459 = clt_r(v107, bsl_r(v441, splat(0u32 as u32), v456));
				v460 = and_r(v136, v459);
				v461 = any(&v460);
				if v461 {
					v463 = add64(v88, splat64(44u64 as u64));
					v464 = lda_u32(v463, v460);
					v465 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v460, v65, v464);
					v466 = lda_u32(v463, v460);
					v467 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v460, v65, v466);
					v469 = lda_u32(add64(v467, splat64(616u64 as u64)), v460);
					sta_u32(add64(v465, cat_w(add_r(v469, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v460, splat(0u32 as u32));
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
		ia75888c912861067(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3496d7854bd61157(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = ia22107bad17b6b28(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla(cx.fp as u64 + 1280, 8);
		zro(at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla(cx.fp as u64 + 1284, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = if9c259bd5c6dccb7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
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
			v32 = if9c259bd5c6dccb7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = if9c259bd5c6dccb7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla(cx.fp as u64 + 1536, 8);
	cpy(at((cx.fp as u64 + 1536), iota(0), 8), at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
	return ;
}

/// `k0_index_for`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34998fc7a8e75290(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `room_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34d19735d012765a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	v0 = k;
	v12 = (cx.fp as u64 + 2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (cx.fp as u64 + 2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (cx.fp as u64 + 2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (cx.fp as u64 + 2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = if3fbb86de4713342(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, splat(0u32 as u32));
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(v35, v31);
				v41 = and_r(v38, clt_r(v35, splat(8u32 as u32)));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(splat64(a2 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v49 = add_r(v21, splat(32u32 as u32));
					v51 = add_r(v49, mul_r(splat(4u32 as u32), v35));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v42, v35), 4);
					{ let i = words1(v35); stj_u32(v42, add_r(v55, v54), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v63 = bsl_r(v58, add_r(v35, splat(1u32 as u32)), v35);
						(v34, v35) = (v58, v63);
						continue 'l3;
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

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i350009a89bccb692(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i57d3b5f9af46a0a7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i9060d784b0a455c5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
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
			v45 = if53f0890ba5d748a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35241b0f16d84333(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v66: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: i64;
	let mut v100: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v91: R<1>;
	let mut v133: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v135: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v203: bool;
	let mut v160: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v205: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v221: R<1>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v232: R<1>;
	let mut v239: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v246: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v254: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v195: R<1>;
	let mut v269: R<1>;
	'b5: {
		v8 = k;
		v20 = (l64(a0)[first(&v8)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v8, v22);
		v24 = (l64(a1)[first(&v8)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a1, splat64(48u64 as u64));
			v32 = lda_u32(v31, v8);
			v33 = add64(a1, splat64(44u64 as u64));
			v34 = lda_u32(v33, v8);
			v36 = ceq_r(v32, v34);
			v37 = and_r(v8, v36);
			v38 = bic_r(v8, v37);
			v39 = any(&v38);
			if v39 {
				'b9: {
					v45 = lda_u64(a1, v38);
					v47 = lda_u32(add64(v45, splat64(36u64 as u64)), v38);
					v49 = ceq_r(v47, splat(0u32 as u32));
					v50 = and_r(v38, v49);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(v33, v50);
						(v62, v63, v64, v65) = (v50, v54, splat(4294967295u32 as u32), v37);
						'l8: loop {
							'b16: {
								v66 = any(&v62);
								if v66 {
									v74 = lda_u32(v31, v62);
									v76 = clt_r(v63, v74);
									v77 = and_r(v62, v76);
									v78 = any(&v77);
									if v78 {
										v81 = i03ce431c82ba9d24(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v77, a0, a1, v63, a2);
										v82 = v81;
										v83 = and_r(v77, v82);
										v84 = bsl_r(v83, v63, v64);
										v85 = orr_r(v65, v83);
										v86 = bic_r(v77, v85);
										v87 = any(&v86);
										if v87 {
											v91 = bsl_r(v86, add_r(v63, splat(1u32 as u32)), v63);
											(v62, v63, v64, v65) = (v86, v91, v84, v85);
											continue 'l8;
										} else {
											(v68, v69) = (v85, v84);
											break 'b16;
										}
									} else {
										(v68, v69) = (v65, v64);
										break 'b16;
									}
								} else {
									(v68, v69) = (v65, v64);
									break 'b16;
								}
							}
							v70 = bic_r(v50, v68);
							v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
							v72 = orr_r(v68, v70);
							(v57, v58) = (v72, v71);
							break 'b9;
						}
					} else {
						(v57, v58) = (v37, splat(4294967295u32 as u32));
						break 'b9;
					}
				}
				v59 = bic_r(v38, v57);
				v60 = any(&v59);
				if v60 {
					'b22: {
						v94 = lda_u64(a1, v59);
						v95 = lda_u64(a1, v59);
						v98 = (((112u32 & ((!7u32)))) as i64);
						v100 = lda_u32(add64(v95, splat64(112u64 as u64)), v59);
						v106 = add64(v94, cat_w((lo::<1, 2>(add64(splat64(v98 as u64), mul64(sx64(v100), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v108 = lda_u32(add64(v106, splat64(0u64 as u64)), v59);
						v110 = lda_u32(add64(v106, splat64(4u64 as u64)), v59);
						v112 = cne_r(v110, splat(0u32 as u32));
						v113 = and_r(v59, v112);
						v114 = any(&v113);
						if v114 {
							v118 = lda_u16(add64(v106, splat64(8u64 as u64)), v113);
							v119 = v118;
							v120 = i3e5b683b2cd9423f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v113, a0, a2, v119);
							v121 = lda_u32(v33, v113);
							v122 = lda_u32(v31, v113);
							(v130, v131, v132) = (v113, v121, v122);
							'l21: loop {
								'b29: {
									v133 = any(&v130);
									if v133 {
										v138 = clt_r(v131, v132);
										v139 = and_r(v130, v138);
										v140 = any(&v139);
										if v140 {
											v144 = R(core::array::from_fn(|r| vshlq_u32(add_r(v131, v132).0[r], vdupq_n_s32(-1))));
											v145 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v139, a1, v144, v119);
											v147 = lt64s(v145, v120);
											v148 = and_r(v139, v147);
											v149 = bic_r(v139, v147);
											v151 = bsl_r(v148, add_r(v144, splat(1u32 as u32)), v131);
											v152 = bsl_r(v149, v144, v132);
											v153 = bic_r(v139, v57);
											(v130, v131, v132) = (v153, v151, v152);
											continue 'l21;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v135 = bic_r(v113, v57);
								(v156, v157, v158, v159) = (v135, v131, v58, v57);
								'l31: loop {
									'b41: {
										v160 = any(&v156);
										if v160 {
											'b45: {
												v168 = lda_u32(v31, v156);
												v169 = clt_r(v157, v168);
												v170 = v169;
												v171 = and_r(v156, v170);
												v172 = any(&v171);
												if v172 {
													v175 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v171, a1, v157, v119);
													v177 = bsl_r(v171, eq64(v175, v120), v169);
													v180 = v177;
													break 'b45;
												} else {
													v180 = v169;
													break 'b45;
												}
											}
											v181 = v180;
											v182 = and_r(v156, v181);
											v183 = any(&v182);
											if v183 {
												v185 = i03ce431c82ba9d24(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v182, a0, a1, v157, a2);
												v186 = v185;
												v187 = and_r(v182, v186);
												v188 = bsl_r(v187, v157, v158);
												v189 = orr_r(v159, v187);
												v190 = bic_r(v182, v189);
												v191 = any(&v190);
												if v191 {
													v195 = bsl_r(v190, add_r(v157, splat(1u32 as u32)), v157);
													(v156, v157, v158, v159) = (v190, v195, v188, v189);
													continue 'l31;
												} else {
													(v162, v163) = (v189, v188);
													break 'b41;
												}
											} else {
												(v162, v163) = (v159, v158);
												break 'b41;
											}
										} else {
											(v162, v163) = (v159, v158);
											break 'b41;
										}
									}
									v164 = bic_r(v135, v162);
									v165 = bsl_r(v164, splat(4294967295u32 as u32), v163);
									v166 = orr_r(v162, v164);
									(v125, v126) = (v166, v165);
									break 'b22;
								}
							}
						} else {
							(v125, v126) = (v57, v58);
							break 'b22;
						}
					}
					v127 = bic_r(v59, v125);
					v128 = any(&v127);
					if v128 {
						(v200, v201, v202) = (v127, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
						'l30: loop {
							'b38: {
								v203 = any(&v200);
								if v203 {
									v211 = clt_r(v201, v108);
									v212 = and_r(v200, v211);
									v213 = any(&v212);
									if v213 {
										v216 = lda_u64(a1, v212);
										v217 = add64(v106, splat64(8u64 as u64));
										v221 = lda_u16(add64(v217, cat_w(mul_r(splat(2u32 as u32), v201), R([vdupq_n_u32(0); 1]))), v212);
										v223 = i3e5b683b2cd9423f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v212, a0, a2, v221);
										v225 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v212, v216, 0u32, v202, v223);
										v226 = bsl_w(v212, v225, v202);
										v227 = bic_r(v212, v125);
										v228 = any(&v227);
										if v228 {
											v232 = bsl_r(v227, add_r(v201, splat(1u32 as u32)), v201);
											(v200, v201, v202) = (v227, v232, v226);
											continue 'l30;
										} else {
											v205 = v226;
											break 'b38;
										}
									} else {
										v205 = v202;
										break 'b38;
									}
								} else {
									v205 = v202;
									break 'b38;
								}
							}
							v206 = lda_u64(a1, v127);
							v207 = i543f776e5a9c0bec(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, v206, 0u32, 0u32, v205);
							v208 = v207;
							(v235, v236, v237, v238) = (v127, splat(0u32 as u32), v126, v125);
							'l44: loop {
								'b52: {
									v239 = any(&v235);
									if v239 {
										v246 = v208;
										v249 = clt_r(v236, (lo::<1, 2>(v246)));
										v250 = and_r(v235, v249);
										v251 = any(&v250);
										if v251 {
											v254 = lda_u64(a1, v250);
											v258 = i131407c22659f3bd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v250, v254, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v246, (32u64 as u32) % 64))), v236));
											v259 = i03ce431c82ba9d24(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v250, a0, a1, v258, a2);
											v260 = v259;
											v261 = and_r(v250, v260);
											v262 = bsl_r(v261, v258, v237);
											v263 = orr_r(v238, v261);
											v264 = bic_r(v250, v263);
											v265 = any(&v264);
											if v265 {
												v269 = bsl_r(v264, add_r(v236, splat(1u32 as u32)), v236);
												(v235, v236, v237, v238) = (v264, v269, v262, v263);
												continue 'l44;
											} else {
												(v241, v242) = (v263, v262);
												break 'b52;
											}
										} else {
											(v241, v242) = (v238, v237);
											break 'b52;
										}
									} else {
										(v241, v242) = (v238, v237);
										break 'b52;
									}
								}
								v243 = bic_r(v127, v241);
								v244 = bsl_r(v243, splat(4294967295u32 as u32), v242);
								v43 = v244;
								break 'b5;
							}
						}
					} else {
						v43 = v126;
						break 'b5;
					}
				} else {
					v43 = v58;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = ia7b02607a62121a1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v20, v24, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `drop_parts_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i355ba0d1ce868365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = if0722583c234fe3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i54ef2a03c712933c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

