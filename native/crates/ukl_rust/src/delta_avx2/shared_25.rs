//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i378fe84fd3401b48(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a3)[first(&v2)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 7424, 208);
				v23 = fla(cx.fp as u64 + 14080, 208);
				v24 = any(&v14);
				if v24 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
					v31 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v11, a1, a2, true);
					v35 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v39 = fla(cx.fp as u64 + 20736, 64);
				v40 = a1.wrapping_add(4u64);
				v41 = (((v40 as u64)) as *const u32).read_unaligned();
				v42 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v41 as u32));
				v43 = fla(cx.fp as u64 + 7628, 208);
				v44 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v45 = fla(cx.fp as u64 + 22784, 64);
				v46 = (l64(v42)[first(&v2)] as u64);
				v48 = eq64(v42, splat64(v46 as u64));
				v49 = bic_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v61 = (((v40 as u64)) as *const u32).read_unaligned();
			v62 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v61 as u32));
			v63 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v64 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v66 = lda_u32(add64(v63, splat64(12u64 as u64)), v2);
			v68 = clt_r(v66, v64);
			v69 = bic_r(v2, v68);
			v70 = bsl_r(v69, splat(0u32 as u32), v64);
			v28 = v70;
			break 'b5;
		} else {
			v26 = i4188875dc1b6a34e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37b5500975acdc90(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i701677cf6f4abda3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		ib3eae5e6867fac0b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3804ebe29818d823(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i63603a72d6505629(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i382011145fb59c51(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v145: u32;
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
								v145 = ib50105b7c0541076(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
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

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38524a9cbe30727b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v187: u64;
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
					i3f7d345ff4001c5b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i06886be96890ee2c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v139, v149, v144);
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
					if747fb64ab168494(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				} else {
					i199bf6cc4f5f1dfc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v149, v166, v135, v175);
					v187 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v187 as u64); 8], &v94, 352);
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

/// `atoms_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3854d65e70047397(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v63: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	v3 = k;
	v14 = (l64(a0)[first(&v3)] as u64);
	v16 = eq64(a0, splat64(v14 as u64));
	v17 = bic_r(v3, v16);
	v18 = any(&v17);
	if v18 {
		v20 = add64(a0, splat64(8u64 as u64));
		v21 = lda_u32(v20, v3);
		v22 = add_r(v21, splat(80u32 as u32));
		v25 = and_r(v22, splat(((!7u32)) as u32));
		v26 = lda_u64(a0, v3);
		v29 = lda_u32(add64(v26, cat_w(v22, R([vdupq_n_u32(0); 1]))), v3);
		v32 = add_r(v25, mul_r(v29, splat((8i64 as i32) as u32)));
		v33 = lda_u64(a0, v3);
		v34 = lda_u32(v20, v3);
		v38 = lda_u32(add64(v33, cat_w(add_r(v34, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v40 = and_r(splat(((a2 as u32)) as u32), v38);
		(v44, v45) = (v3, v40);
		'l3: loop {
			'b8: {
				v46 = any(&v44);
				if v46 {
					v63 = lda_u64(a0, v44);
					v68 = lda_u32(add64(v63, cat_w(add_r(v32, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 1]))), v44);
					v70 = cne_r(v68, splat(0u32 as u32));
					v71 = and_r(v44, v70);
					v72 = any(&v71);
					if v72 {
						v77 = bsl_r(v71, and_r(add_r(v45, splat(1u32 as u32)), v38), v45);
						(v44, v45) = (v71, v77);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v48 = lda_u64(a0, v3);
			v50 = add_r(v32, mul_r(splat(8u32 as u32), v45));
			v53 = add64(v48, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u32(v53, v3, splat(((a2.wrapping_shr(32u64 as u32) as u32)) as u32));
			v57 = lda_u64(a0, v3);
			v59 = add64(v57, cat_w(v50, R([vdupq_n_u32(0); 1])));
			sta_u32(v59, v3, splat(a1.wrapping_add(1u32) as u32));
			return ;
		}
	} else {
		i7e7b7de815b010fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2);
		return ;
	}
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i385786506e80a326(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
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
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38799e6de8c5698a(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i385786506e80a326(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i389815e3f4d054eb(cx: Cx) {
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
	i8e951e16c7d122bc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38b8a43c2a4b499b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v83: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	'b3: {
		v2 = k;
		v14 = fla(cx.fp as u64 + 7424, 208);
		v15 = fla(cx.fp as u64 + 14080, 208);
		i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v17 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v20 = fla(cx.fp as u64 + 20736, 64);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v22);
		v24 = fla(cx.fp as u64 + 7628, 208);
		v25 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v26 = fla(cx.fp as u64 + 22784, 64);
		v28 = splat(if ((v23 == v23)) { u32::MAX } else { 0 });
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, splat64(v23 as u64), v25);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23, v25);
			v37 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v41 = (((v21 as u64)) as *const u32).read_unaligned();
		v42 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v41);
		v43 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v45 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(8u64 as u64)), v2);
		v49 = cne_r(v47, splat(0u32 as u32));
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			'b9: {
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v50, 64);
				v54 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v56 = lda_u32(add64(v54, splat64(0u64 as u64)), v50);
				v57 = fla(cx.fp as u64 + 25088, 216);
				v58 = (l64(v14)[first(&v50)] as u64);
				v60 = eq64(v14, splat64(v58 as u64));
				v61 = bic_r(v50, v60);
				v62 = any(&v61);
				if v62 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v14);
					v68 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v50, 216);
					break 'b9;
				} else {
					i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v58);
					v72 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v72 as u64); 8], &v50, 216);
					break 'b9;
				}
			}
			'b12: {
				v75 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v76 = fla(cx.fp as u64 + 32000, 216);
				if v62 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v14);
					v79 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v50, 216);
					break 'b12;
				} else {
					i694b21298f970716(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v58);
					v83 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v83 as u64); 8], &v50, 216);
					break 'b12;
				}
			}
			v87 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v88 = add_r(v75, v87);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v50, 64);
			v90 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v92 = lda_u32(add64(v90, splat64(4u64 as u64)), v50);
			v93 = mul_r(v88, v92);
			v95 = cgt_r(v56, v93);
			v96 = bic_r(v50, v95);
			v97 = bsl_r(v96, v93, v56);
			v98 = fla(cx.fp as u64 + 7608, 208);
			v99 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
			v100 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v99);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v50, 64);
			v102 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v104 = lda_u32(add64(v102, splat64(4u64 as u64)), v50);
			v107 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v104, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v109, v110) = (v50, splat(1u32 as u32));
			'l13: loop {
				'b18: {
					v111 = any(&v109);
					if v111 {
						v121 = clt_r(v110, v107);
						v122 = and_r(v109, v121);
						v123 = any(&v122);
						if v123 {
							v127 = bsl_r(v122, mul_r(v110, splat(2u32 as u32)), v110);
							(v109, v110) = (v122, v127);
							continue 'l13;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v113 = mul_r(v100, v110);
				v115 = cgt_r(v97, v113);
				v116 = bic_r(v50, v115);
				v118 = bsl_r(v50, bsl_r(v116, v113, v97), splat(0u32 as u32));
				v65 = v118;
				break 'b8;
			}
		} else {
			v65 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v65;
}

/// `named_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i391761300b4533e3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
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
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	'b4: {
		v0 = k;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a3)[first(&v0)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = fla(cx.fp as u64 + 7424, 12);
			zro(at((cx.fp as u64 + 7424), iota(0), 12), &v0, 12);
			v33 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 7428, 12);
			v37 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v37, |j| (((cx.fp as u64 + 7428)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 7432, 12);
			v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			(v48, v49) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b8: {
					v50 = any(&v0);
					if v50 {
						v52 = 0u32;
						'l7: loop {
							v53 = fla(cx.fp as u64 + 8448, 32);
							v55 = ((v52 as u64)).wrapping_mul(8u64);
							v56 = add64(v53, splat64(v55 as u64));
							v57 = lda_u64(a1, v0);
							v58 = lo::<1, 2>(v57);
							v60 = ((v48 as u64)).wrapping_mul(4u64);
							v62 = ld_u32(((cx.fp as u64 + 7424).wrapping_add((v60 as u64))) as *const u8, iota(0), 12);
							v64 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v58, a2, add_r(v62, splat(v52 as u32)));
							{ let i = words1(iota(0)); stj_u64(v0, v64, |j| (((cx.fp as u64 + 8448).wrapping_add((v55 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v50 {
								v79 = v52.wrapping_add(1u32);
								if v50 {
									if ((v79 < 4u32)) {
										v52 = v79;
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
				'b15: {
					v68 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
					v69 = lo::<1, 2>(v68);
					v70 = fla(cx.fp as u64 + 8448, 32);
					v71 = fla(cx.fp as u64 + 9472, 12);
					v72 = ied28dc47791b0763(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v69, v70, v71);
					v73 = v72;
					v74 = and_r(v0, v73);
					v75 = any(&v74);
					if v75 {
						v89 = bsl_r(v74, orr_r(v49, splat(1u32.wrapping_shl(v48 as u32) as u32)), v49);
						v92 = add64(a3, splat64((((v48 as u64)).wrapping_mul(4u64)) as u64));
						v93 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 12);
						sta_u32(v92, v74, v93);
						v97 = v89;
						break 'b15;
					} else {
						v97 = v49;
						break 'b15;
					}
				}
				if v50 {
					v99 = v48.wrapping_add(1u32);
					if v50 {
						if ((v99 < 3u32)) {
							(v48, v49) = (v99, v97);
							continue 'l3;
						} else {
							v46 = v97;
							break 'b4;
						}
					} else {
						v46 = v97;
						break 'b4;
					}
				} else {
					v46 = v97;
					break 'b4;
				}
			}
		} else {
			v44 = ib0b64f0fa59ddc07(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2, v23);
			v46 = v44;
			break 'b4;
		}
	}
	return v46;
}

/// `part_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3919472f6c4a6f8b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = (l64(a1)[first(&v2)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v24 = lda_u32(add64(v22, splat64(4u64 as u64)), v2);
			v26 = ceq_r(v24, splat(4294967295u32 as u32));
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				v34 = lda_u64(a1, v27);
				v36 = lda_u32(add64(a1, splat64(36u64 as u64)), v27);
				v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v27);
				v42 = i3e5b683b2cd9423f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, v41, v24);
				v43 = bsl_w(v27, v42, splat64((0i64 as i64) as u64));
				v32 = v43;
				break 'b5;
			} else {
				v32 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v30 = i59547e2446cece3d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, v14, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `merge_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39265bb0fa845e4f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 55296);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v59, a5, a3, v64);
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
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 57856, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v120, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v120, 64);
				v154 = lda_u32(v132, v120);
				v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v49, v154);
				v156 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v157 = fla(cx.fp as u64 + 33296, 64);
				v158 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
				v159 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v160 = id39c7a60322f5eaa(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v120, v123, v159, v91);
				sta_u32(add64(v156, cat_w(add_r(v158, mul_r(splat(4u32 as u32), v160)), R([vdupq_n_u32(0); 1]))), v120, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9e99acebc36803e3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

