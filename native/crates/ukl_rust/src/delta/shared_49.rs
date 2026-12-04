//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `text_ok`, called.
pub(super) unsafe fn i77581eac13d55f52(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v9 = false;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v12 = fla(cx.fp as u64 + 768, 4);
	{ let i = words2(iota(0)); stj_u32(v2, splat(v11 as u32), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla(cx.fp as u64 + 1024, 4);
				v25 = ifdf8edc913ba02d7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, splat64(a0 as u64), v12, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `merge_ranks_items_n`, called.
pub(super) unsafe fn i7761d2057a1416ff(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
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
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v41 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v3);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
				v51 = lda_u32(add64(v49, splat64(20u64 as u64)), v46);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v46, 64);
				v53 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v46);
				v57 = cgt_r(v51, v55);
				v58 = bic_r(v46, v57);
				v59 = bsl_r(v58, v55, v51);
				v60 = fla(cx.fp as u64 + 25088, 216);
				v61 = (l64(v10)[first(&v46)] as u64);
				v63 = eq64(v10, splat64(v61 as u64));
				v64 = bic_r(v46, v63);
				v65 = any(&v64);
				if v65 {
					i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v71 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v61);
					v75 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v78 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v79 = fla(cx.fp as u64 + 32000, 216);
				if v65 {
					i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v82 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v61);
					v86 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b12;
				}
			}
			v90 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v91 = add_r(v78, v90);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v46, 64);
			v93 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v95 = lda_u32(add64(v93, splat64(4u64 as u64)), v46);
			v96 = mul_r(v91, v95);
			v98 = cgt_r(v59, v96);
			v99 = bic_r(v46, v98);
			v101 = bsl_r(v46, bsl_r(v99, v96, v59), splat(0u32 as u32));
			v68 = v101;
			break 'b8;
		} else {
			v68 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v68;
}

/// `consolidate_passes_items_inner`, called.
pub(super) unsafe fn i77d9e749f63ab453(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ie9231897ff83d605(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ie3272000d2cf0f07(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_xwalk`, called.
pub(super) unsafe fn i77fb9adc2079f888(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v330: R<4>;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v340: R<4>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v364: R<2>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v379: bool;
	let mut v431: R<4>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<4>;
	let mut v439: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v451: R<4>;
	let mut v452: R<2>;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v469: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v404: R<4>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v507: u64;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v204: R<4>;
	let mut v208: R<4>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v515: R<4>;
	let mut v519: R<4>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v428: R<2>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v219: bool;
	let mut v530: bool;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v599: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v243: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v620: R<2>;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v630: R<2>;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v675: bool;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v682: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v690: R<4>;
	let mut v691: u64;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: bool;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v649: R<2>;
	let mut v650: bool;
	let mut v699: R<4>;
	let mut v703: R<4>;
	let mut v711: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v657: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v725: bool;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v737: R<4>;
	let mut v738: R<4>;
	let mut v739: u64;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v846: bool;
	let mut v747: R<4>;
	let mut v751: R<4>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v755: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v762: bool;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v871: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: bool;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v767: R<2>;
	let mut v768: R<4>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v876: R<2>;
	let mut v878: R<2>;
	let mut v881: R<2>;
	let mut v787: R<4>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v794: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v886: R<2>;
	let mut v888: R<2>;
	let mut v891: R<2>;
	let mut v799: R<2>;
	let mut v801: R<2>;
	let mut v804: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v814: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v905: R<2>;
	let mut v906: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v913: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v836: R<2>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v31 = (l64(a0)[first(&v2)] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v2, v33);
		v35 = (l64(a3)[first(&v2)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v2, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(184u64 as u64));
			v43 = lda_u64(v42, v2);
			v44 = add64(a0, splat64(176u64 as u64));
			v45 = lda_u64(v44, v2);
			v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v50 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v43, v49);
			v52 = ceq_r(v50, splat(4294967295u32 as u32));
			v53 = and_r(v2, v52);
			v54 = bic_r(v2, v53);
			v55 = any(&v54);
			if v55 {
				'b10: {
					v61 = lda_u64(v44, v54);
					v63 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v65 = lda_u32(add64(v61, v63), v54);
					v69 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v70 = and_r(v54, v69);
					v71 = any(&v70);
					if v71 {
						'b13: {
							v74 = lda_u64(v44, v70);
							v76 = lda_u32(add64(v74, v63), v70);
							v78 = and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v79 = add64(a0, splat64(192u64 as u64));
							v80 = lda_u64(v79, v70);
							v81 = lda_u64(v79, v70);
							v82 = add64(a0, splat64(200u64 as u64));
							v83 = lda_u32(v82, v70);
							v85 = lda_u32(add64(v81, splat64(324u64 as u64)), v70);
							v92 = lda_u32(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v94 = id03f18c1142af2b3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, a0, v50, v78, v92);
							v95 = lda_u64(v42, v70);
							v96 = add64(a0, splat64(208u64 as u64));
							v97 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, v95, v96, v50);
							v99 = ceq_r(v94, splat(4294967295u32 as u32));
							v100 = and_r(v70, v99);
							v101 = any(&v100);
							if v101 {
								'b16: {
									v111 = cne_r(v97, splat(4294967295u32 as u32));
									v112 = and_r(v100, v111);
									v113 = bic_r(v100, v111);
									v114 = any(&v112);
									if v114 {
										v122 = iae5790ef94e6331a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
										v125 = v122;
										break 'b16;
									} else {
										v125 = splat(v11 as u32);
										break 'b16;
									}
								}
								v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
								v128 = orr_r(v53, v100);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v53, splat(0u32 as u32));
								break 'b13;
							}
						}
						v119 = bic_r(v70, v117);
						v120 = any(&v119);
						if v120 {
							v130 = lda_u64(v44, v119);
							v132 = lda_u32(add64(v130, v63), v119);
							v135 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v136 = lda_u64(v42, v119);
							v143 = lda_u32(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
							v146 = and_r(v135, ceq_r(v143, splat(4294967295u32 as u32)));
							v147 = and_r(v119, v146);
							v148 = bsl_r(v147, splat(0u32 as u32), v118);
							v149 = orr_r(v117, v147);
							v150 = bic_r(v119, v149);
							v151 = any(&v150);
							if v151 {
								'b31: {
									v154 = v135;
									v155 = and_r(v150, v154);
									v156 = bic_r(v150, v154);
									v157 = any(&v155);
									if v157 {
										v160 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v155, a0, v143);
										v163 = v160;
										break 'b31;
									} else {
										v163 = splat(v11 as u32);
										break 'b31;
									}
								}
								'b43: {
									v164 = bsl_r(v156, splat(0u32 as u32), v163);
									v165 = lda_u64(v42, v150);
									v166 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v165, v96, v50);
									v167 = lda_u64(v44, v150);
									v169 = lda_u32(add64(v167, v63), v150);
									v172 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v173 = v172;
									v174 = and_r(v150, v173);
									v175 = any(&v174);
									if v175 {
										v177 = lda_u64(v79, v174);
										v178 = lda_u64(v79, v174);
										v179 = lda_u32(v82, v174);
										v181 = lda_u32(add64(v178, splat64(324u64 as u64)), v174);
										v188 = lda_u32(add64(v177, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v174);
										v191 = bsl_r(v174, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v188.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v172);
										v194 = v191;
										break 'b43;
									} else {
										v194 = v172;
										break 'b43;
									}
								}
								'b58: {
									v195 = fla(cx.fp as u64 + 11520, 352);
									v196 = fla(cx.fp as u64 + 22784, 352);
									v197 = (l64(a0)[first(&v150)] as u64);
									v199 = eq64(a0, splat64(v197 as u64));
									v200 = bic_r(v150, v199);
									v201 = any(&v200);
									if v201 {
										ib463f685f9dc223e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, a0, a1, v50, v94);
										v204 = fla(cx.fp as u64 + 68096, 352);
										cpy(at((cx.fp as u64 + 22784), iota(0), 352), at((cx.fp as u64 + 68096), iota(0), 352), &v150, 352);
										break 'b58;
									} else {
										i5f1d1ed994181375(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v197, a1, v50, v94);
										v208 = fla(cx.fp as u64 + 68096, 352);
										cpy(at((cx.fp as u64 + 22784), iota(0), 352), at((cx.fp as u64 + 68096), iota(0), 352), &v150, 352);
										break 'b58;
									}
								}
								cpy(at((cx.fp as u64 + 11520), iota(0), 352), at((cx.fp as u64 + 22784), iota(0), 352), &v150, 352);
								v212 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v195);
								(v214, v215, v216, v217, v218) = (v150, v212, v149, splat(0u32 as u32), v148);
								'l64: loop {
									'b74: {
										v219 = any(&v214);
										if v219 {
											v228 = cne_r(v215, splat(4294967295u32 as u32));
											v229 = and_r(v214, v228);
											v230 = any(&v229);
											if v230 {
												'b91: {
													v233 = and_r(v229, v154);
													v234 = any(&v233);
													if v234 {
														'b99: {
															v237 = cge_r(v215, v164);
															v238 = v237;
															v239 = bic_r(v233, v238);
															v240 = any(&v239);
															if v240 {
																v250 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v239, a0, v143, v215);
																v252 = bsl_r(v239, ceq_r(v250, R([vdupq_n_u32(0); 2])), v237);
																v255 = v252;
																break 'b99;
															} else {
																v255 = v237;
																break 'b99;
															}
														}
														v256 = bsl_r(v233, v255, v135);
														v243 = v256;
														break 'b91;
													} else {
														v243 = v135;
														break 'b91;
													}
												}
												'b110: {
													v244 = v243;
													v245 = and_r(v229, v244);
													v246 = bic_r(v229, v245);
													v247 = bic_r(v246, v216);
													v248 = any(&v247);
													if v248 {
														v258 = if6941da5e8fe59c2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, a0, a1, v50, v94, v215);
														v260 = ceq_r(v258, R([vdupq_n_u32(0); 2]));
														v261 = and_r(v247, v260);
														v262 = orr_r(v245, v261);
														v263 = bic_r(v247, v262);
														v264 = bic_r(v263, v216);
														v265 = any(&v264);
														if v265 {
															'b126: {
																v274 = cne_r(v166, splat(4294967295u32 as u32));
																v275 = v274;
																v276 = and_r(v264, v275);
																v277 = any(&v276);
																if v277 {
																	v280 = lda_u64(v42, v276);
																	v281 = iafb758ef38bff3f5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v276, a0, v280, v96, v50, v166, v94, v215, v194);
																	v283 = bsl_r(v276, ceq_r(v281, R([vdupq_n_u32(0); 2])), v274);
																	v286 = v283;
																	break 'b126;
																} else {
																	v286 = v274;
																	break 'b126;
																}
															}
															v287 = v286;
															v288 = and_r(v264, v287);
															v289 = orr_r(v262, v288);
															v290 = bic_r(v264, v289);
															v291 = bic_r(v290, v216);
															v292 = any(&v291);
															if v292 {
																v294 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v291, a0, a1, v215, splat((1i64 as i32) as u32), a3, a4, v217);
																v295 = bsl_r(v291, v294, v217);
																if a2 {
																	v298 = bsl_r(v291, v294, v218);
																	v299 = orr_r(v216, v291);
																	(v268, v269, v270) = (v299, v295, v298);
																	break 'b110;
																} else {
																	(v268, v269, v270) = (v216, v295, v218);
																	break 'b110;
																}
															} else {
																(v268, v269, v270) = (v216, v217, v218);
																break 'b110;
															}
														} else {
															(v268, v269, v270) = (v216, v217, v218);
															break 'b110;
														}
													} else {
														(v268, v269, v270) = (v216, v217, v218);
														break 'b110;
													}
												}
												v271 = bic_r(v229, v268);
												v272 = any(&v271);
												if v272 {
													v302 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v271, v195);
													v303 = bsl_r(v271, v302, v215);
													(v214, v215, v216, v217, v218) = (v271, v303, v268, v269, v270);
													continue 'l64;
												} else {
													(v221, v222, v223) = (v268, v269, v270);
													break 'b74;
												}
											} else {
												(v221, v222, v223) = (v216, v217, v218);
												break 'b74;
											}
										} else {
											(v221, v222, v223) = (v216, v217, v218);
											break 'b74;
										}
									}
									v224 = bic_r(v150, v221);
									v225 = any(&v224);
									if v225 {
										'b102: {
											v307 = cne_r(v166, splat(4294967295u32 as u32));
											v308 = and_r(v224, v307);
											v309 = bic_r(v224, v307);
											v310 = any(&v308);
											if v310 {
												v313 = iae5790ef94e6331a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v308, a0, a1, v166, a2, a3, a4, v222);
												v316 = v313;
												break 'b102;
											} else {
												v316 = splat(v11 as u32);
												break 'b102;
											}
										}
										v318 = bsl_r(v224, bsl_r(v309, v222, v316), v223);
										v319 = orr_r(v221, v224);
										(v104, v105, v106) = (v319, v318, v222);
										break 'b10;
									} else {
										(v104, v105, v106) = (v221, v223, v222);
										break 'b10;
									}
								}
							} else {
								(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v104, v105, v106) = (v53, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v107 = bic_r(v54, v104);
				v108 = any(&v107);
				if v108 {
					'b25: {
						v321 = lda_u64(v42, v107);
						v322 = add64(a0, splat64(208u64 as u64));
						v323 = i0a3ab903eff28b43(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v107, v321, v322, v50);
						v325 = cne_r(v323, splat(4294967295u32 as u32));
						v326 = and_r(v107, v325);
						v327 = any(&v326);
						if v327 {
							v330 = fla(cx.fp as u64 + 35328, 48);
							cpy(at((cx.fp as u64 + 35328), iota(0), 48), l64(v322), &v326, 48);
							v332 = fla(cx.fp as u64 + 35336, 48);
							v333 = ld_u64(((cx.fp as u64 + 35336)) as *const u8, iota(0), 48);
							v335 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v323));
							v338 = lda_u32(add64(v333, cat_w(v335, R([vdupq_n_u32(0); 2]))), v326);
							cpy(at((cx.fp as u64 + 35328), iota(0), 48), l64(v322), &v326, 48);
							v340 = ld_u64(((cx.fp as u64 + 35336)) as *const u8, iota(0), 48);
							v344 = lda_u32(add64(v340, cat_w(add_r(v335, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v326);
							v346 = cge_r(v338, v344);
							v347 = and_r(v326, v346);
							v348 = bsl_r(v347, splat(0u32 as u32), v105);
							v349 = orr_r(v104, v347);
							v350 = bic_r(v326, v349);
							v351 = any(&v350);
							if v351 {
								v360 = fla(cx.fp as u64 + 40960, 48);
								cpy(at((cx.fp as u64 + 40960), iota(0), 48), l64(v322), &v350, 48);
								v362 = ld_u64(((cx.fp as u64 + 40960)) as *const u8, iota(0), 48);
								v363 = fla(cx.fp as u64 + 40984, 48);
								v364 = ld_u32(((cx.fp as u64 + 40984)) as *const u8, iota(0), 48);
								v369 = lda_u32(add64(v362, mul64(cat_w(add_r(v364, v323), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v350);
								v370 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v350, a0, v369);
								(v373, v374, v375, v376, v377, v378) = (v350, v338, v349, splat(v27 as u32), v106, v348);
								'l28: loop {
									'b40: {
										v379 = any(&v373);
										if v379 {
											v389 = clt_r(v374, v344);
											v390 = and_r(v373, v389);
											v391 = any(&v390);
											if v391 {
												'b53: {
													v394 = ifac6ac7863d895c3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v390, a0, a1, v370, v374);
													v396 = ceq_r(v394, R([vdupq_n_u32(0); 2]));
													v397 = and_r(v390, v396);
													v398 = bic_r(v390, v397);
													v399 = bic_r(v398, v375);
													v400 = any(&v399);
													if v400 {
														v404 = lda_u64(add64(v370, splat64(600u64 as u64)), v399);
														v410 = lda_u32(add64(v370, add64(v404, cat_w(mul_r(splat(4u32 as u32), v374), R([vdupq_n_u32(0); 2])))), v399);
														v411 = bsl_r(v399, v410, v376);
														v412 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v399, a0, a1, v374, v411, a3, a4, v377);
														v413 = bsl_r(v399, v412, v377);
														if a2 {
															v423 = bsl_r(v399, v412, v378);
															v424 = orr_r(v375, v399);
															(v416, v417, v418, v419) = (v424, v411, v413, v423);
															break 'b53;
														} else {
															(v416, v417, v418, v419) = (v375, v411, v413, v378);
															break 'b53;
														}
													} else {
														(v416, v417, v418, v419) = (v375, v376, v377, v378);
														break 'b53;
													}
												}
												v420 = bic_r(v390, v416);
												v421 = any(&v420);
												if v421 {
													v428 = bsl_r(v420, add_r(v374, splat(1u32 as u32)), v374);
													(v373, v374, v375, v376, v377, v378) = (v420, v428, v416, v417, v418, v419);
													continue 'l28;
												} else {
													(v381, v382, v383) = (v416, v418, v419);
													break 'b40;
												}
											} else {
												(v381, v382, v383) = (v375, v377, v378);
												break 'b40;
											}
										} else {
											(v381, v382, v383) = (v375, v377, v378);
											break 'b40;
										}
									}
									v384 = bic_r(v350, v381);
									v385 = bsl_r(v384, v382, v383);
									v386 = orr_r(v381, v384);
									(v354, v355, v356) = (v386, v385, v382);
									break 'b25;
								}
							} else {
								(v354, v355, v356) = (v349, v348, v106);
								break 'b25;
							}
						} else {
							(v354, v355, v356) = (v104, v105, v106);
							break 'b25;
						}
					}
					v357 = bic_r(v107, v354);
					v358 = any(&v357);
					if v358 {
						v431 = fla(cx.fp as u64 + 35328, 48);
						cpy(at((cx.fp as u64 + 35328), iota(0), 48), l64(v322), &v357, 48);
						v433 = fla(cx.fp as u64 + 35360, 48);
						v434 = ld_u32(((cx.fp as u64 + 35360)) as *const u8, iota(0), 48);
						v435 = cle_r(v434, splat(1u32 as u32));
						v436 = v435;
						v437 = bic_r(v357, v436);
						v438 = fla(cx.fp as u64 + 35364, 48);
						v439 = ld_u32(((cx.fp as u64 + 35364)) as *const u8, iota(0), 48);
						v443 = ceq_r(orr_r(v435, ceq_r(v439, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v444 = and_r(v357, v443);
						v445 = bsl_r(v444, splat(0u32 as u32), v355);
						v446 = orr_r(v354, v444);
						v447 = bic_r(v357, v446);
						v448 = any(&v447);
						if v448 {
							'b48: {
								v451 = lda_u64(v42, v447);
								v452 = mul_r(splat(8u32 as u32), v50);
								v458 = lda_u32(add64(v451, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v447);
								v459 = lda_u64(v42, v447);
								v465 = lda_u32(add64(v459, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v447);
								v466 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0, v458);
								v467 = lda_u64(v44, v447);
								v469 = lda_u32(add64(v467, v63), v447);
								v473 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v469.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v474 = bic_r(v447, v473);
								v476 = bsl_r(v474, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v477 = i583a4d408ae67429(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0);
								v478 = v476;
								v479 = i5967fccdd1435f2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v478, v477);
								v480 = sub_r(R([vdupq_n_u32(0); 2]), v478);
								v481 = i5967fccdd1435f2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v480, v477);
								v483 = ceq_r(v465, splat(4294967295u32 as u32));
								v484 = and_r(v447, v483);
								v485 = any(&v484);
								if v485 {
									v488 = ceq_r(v458, splat(4294967295u32 as u32));
									v491 = orr_r(v488, ceq_r(v481, R([vdupq_n_u32(0); 2])));
									v492 = and_r(v484, v491);
									v493 = bsl_r(v492, splat(0u32 as u32), v445);
									v494 = orr_r(v446, v492);
									v495 = bic_r(v484, v494);
									v496 = any(&v495);
									if v496 {
										'b61: {
											v505 = fla(cx.fp as u64 + 11776, 352);
											v506 = fla(cx.fp as u64 + 23040, 352);
											v507 = (l64(a0)[first(&v495)] as u64);
											v509 = eq64(a0, splat64(v507 as u64));
											v510 = bic_r(v495, v509);
											v511 = any(&v510);
											if v511 {
												i376f0db9a124ab23(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, a0, v458);
												v515 = fla(cx.fp as u64 + 52736, 352);
												cpy(at((cx.fp as u64 + 23040), iota(0), 352), at((cx.fp as u64 + 52736), iota(0), 352), &v495, 352);
												break 'b61;
											} else {
												i2b693e42d052462c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v507, v458);
												v519 = fla(cx.fp as u64 + 52736, 352);
												cpy(at((cx.fp as u64 + 23040), iota(0), 352), at((cx.fp as u64 + 52736), iota(0), 352), &v495, 352);
												break 'b61;
											}
										}
										cpy(at((cx.fp as u64 + 11776), iota(0), 352), at((cx.fp as u64 + 23040), iota(0), 352), &v495, 352);
										v523 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v505);
										(v525, v526, v527, v528, v529) = (v495, v523, v494, v356, v493);
										'l65: loop {
											'b77: {
												v530 = any(&v525);
												if v530 {
													v540 = cne_r(v526, splat(4294967295u32 as u32));
													v541 = and_r(v525, v540);
													v542 = any(&v541);
													if v542 {
														'b94: {
															v545 = if6941da5e8fe59c2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v541, a0, a1, v50, v458, v526);
															v546 = ceq_r(v545, R([vdupq_n_u32(0); 2]));
															v547 = v546;
															v548 = bic_r(v541, v547);
															v549 = any(&v548);
															if v549 {
																v552 = ib9a79d5d95e15787(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, a1, v50, v526, (-1i64 as i32));
																v554 = bsl_r(v548, ceq_r(v552, R([vdupq_n_u32(0); 2])), v546);
																v557 = v554;
																break 'b94;
															} else {
																v557 = v546;
																break 'b94;
															}
														}
														'b113: {
															v558 = v557;
															v559 = and_r(v541, v558);
															v560 = bic_r(v541, v559);
															v561 = bic_r(v560, v527);
															v562 = any(&v561);
															if v562 {
																v564 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v561, a0, a1, v526, v480, a3, a4, v528);
																v565 = bsl_r(v561, v564, v528);
																if a2 {
																	v574 = bsl_r(v561, v564, v529);
																	v575 = orr_r(v527, v561);
																	(v568, v569, v570) = (v575, v565, v574);
																	break 'b113;
																} else {
																	(v568, v569, v570) = (v527, v565, v529);
																	break 'b113;
																}
															} else {
																(v568, v569, v570) = (v527, v528, v529);
																break 'b113;
															}
														}
														v571 = bic_r(v541, v568);
														v572 = any(&v571);
														if v572 {
															v578 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, v505);
															v579 = bsl_r(v571, v578, v526);
															(v525, v526, v527, v528, v529) = (v571, v579, v568, v569, v570);
															continue 'l65;
														} else {
															(v532, v533, v534) = (v568, v569, v570);
															break 'b77;
														}
													} else {
														(v532, v533, v534) = (v527, v528, v529);
														break 'b77;
													}
												} else {
													(v532, v533, v534) = (v527, v528, v529);
													break 'b77;
												}
											}
											v535 = bic_r(v495, v532);
											v536 = bsl_r(v535, v533, v534);
											v537 = orr_r(v532, v535);
											(v499, v500, v501) = (v537, v533, v536);
											break 'b48;
										}
									} else {
										(v499, v500, v501) = (v494, v356, v493);
										break 'b48;
									}
								} else {
									(v499, v500, v501) = (v446, v356, v445);
									break 'b48;
								}
							}
							v502 = bic_r(v447, v499);
							v503 = any(&v502);
							if v503 {
								'b66: {
									v582 = v479;
									v583 = and_r(v502, v582);
									v584 = bic_r(v502, v582);
									v585 = any(&v583);
									if v585 {
										v588 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v583, a0, v465);
										v591 = v588;
										break 'b66;
									} else {
										v591 = splat(v11 as u32);
										break 'b66;
									}
								}
								v592 = bsl_r(v584, v466, v591);
								(v594, v595, v596, v597, v598) = (v502, v466, v499, v500, v501);
								'l71: loop {
									'b88: {
										v599 = any(&v594);
										if v599 {
											v608 = clt_r(v595, v592);
											v609 = and_r(v594, v608);
											v610 = any(&v609);
											if v610 {
												'b105: {
													v613 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v609, a0, v465, v595);
													v614 = ceq_r(v613, R([vdupq_n_u32(0); 2]));
													v615 = v614;
													v616 = bic_r(v609, v615);
													v617 = any(&v616);
													if v617 {
														v620 = if6941da5e8fe59c2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v616, a0, a1, v50, v465, v595);
														v622 = bsl_r(v616, ceq_r(v620, R([vdupq_n_u32(0); 2])), v614);
														v625 = v622;
														break 'b105;
													} else {
														v625 = v614;
														break 'b105;
													}
												}
												'b123: {
													v626 = v625;
													v627 = bic_r(v609, v626);
													v628 = any(&v627);
													if v628 {
														v630 = ib9a79d5d95e15787(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v627, a0, a1, v50, v595, (1i64 as i32));
														v632 = bsl_r(v627, ceq_r(v630, R([vdupq_n_u32(0); 2])), v625);
														v635 = v632;
														break 'b123;
													} else {
														v635 = v625;
														break 'b123;
													}
												}
												'b136: {
													v636 = v635;
													v637 = and_r(v609, v636);
													v638 = bic_r(v609, v637);
													v639 = bic_r(v638, v596);
													v640 = any(&v639);
													if v640 {
														v642 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v639, a0, a1, v595, v478, a3, a4, v597);
														v643 = bsl_r(v639, v642, v597);
														if a2 {
															v652 = bsl_r(v639, v642, v598);
															v653 = orr_r(v596, v639);
															(v646, v647, v648) = (v653, v643, v652);
															break 'b136;
														} else {
															(v646, v647, v648) = (v596, v643, v598);
															break 'b136;
														}
													} else {
														(v646, v647, v648) = (v596, v597, v598);
														break 'b136;
													}
												}
												v649 = bic_r(v609, v646);
												v650 = any(&v649);
												if v650 {
													v657 = bsl_r(v649, add_r(v595, splat(1u32 as u32)), v595);
													(v594, v595, v596, v597, v598) = (v649, v657, v646, v647, v648);
													continue 'l71;
												} else {
													(v601, v602, v603) = (v646, v647, v648);
													break 'b88;
												}
											} else {
												(v601, v602, v603) = (v596, v597, v598);
												break 'b88;
											}
										} else {
											(v601, v602, v603) = (v596, v597, v598);
											break 'b88;
										}
									}
									v604 = bic_r(v502, v601);
									v605 = any(&v604);
									if v605 {
										v660 = ceq_r(v458, splat(4294967295u32 as u32));
										v663 = orr_r(v660, ceq_r(v481, R([vdupq_n_u32(0); 2])));
										v664 = and_r(v604, v663);
										v665 = bsl_r(v664, v602, v603);
										v666 = orr_r(v601, v664);
										v667 = bic_r(v604, v666);
										v668 = any(&v667);
										if v668 {
											(v673, v674) = (v667, v465);
											'l116: loop {
												'b131: {
													v675 = any(&v673);
													if v675 {
														v682 = cne_r(v674, splat(4294967295u32 as u32));
														v685 = and_r(v682, cne_r(v674, v458));
														v686 = and_r(v673, v685);
														v687 = any(&v686);
														if v687 {
															'b145: {
																v690 = fla(cx.fp as u64 + 12032, 80);
																v691 = (l64(a0)[first(&v686)] as u64);
																v693 = eq64(a0, splat64(v691 as u64));
																v694 = bic_r(v686, v693);
																v695 = any(&v694);
																if v695 {
																	iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, a0, v674);
																	v699 = fla(cx.fp as u64 + 44032, 80);
																	cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 44032), iota(0), 80), &v686, 80);
																	break 'b145;
																} else {
																	ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, v691, v674);
																	v703 = fla(cx.fp as u64 + 44032, 80);
																	cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 44032), iota(0), 80), &v686, 80);
																	break 'b145;
																}
															}
															v707 = ld_u32(((cx.fp as u64 + 12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v708 = bsl_r(v686, v707, v674);
															v709 = bic_r(v686, v666);
															(v673, v674) = (v709, v708);
															continue 'l116;
														} else {
															break 'b131;
														}
													} else {
														break 'b131;
													}
												}
												'b147: {
													v678 = ceq_r(v674, v458);
													v679 = and_r(v667, v678);
													v680 = any(&v679);
													if v680 {
														v711 = bsl_r(v679, v465, v674);
														(v720, v721, v722, v723, v724) = (v679, v711, v666, v602, v665);
														'l146: loop {
															'b154: {
																v725 = any(&v720);
																if v725 {
																	v732 = cne_r(v721, v458);
																	v733 = and_r(v720, v732);
																	v734 = any(&v733);
																	if v734 {
																		'b160: {
																			v737 = fla(cx.fp as u64 + 12032, 80);
																			v738 = fla(cx.fp as u64 + 14592, 80);
																			v739 = (l64(a0)[first(&v733)] as u64);
																			v741 = eq64(a0, splat64(v739 as u64));
																			v742 = bic_r(v733, v741);
																			v743 = any(&v742);
																			if v743 {
																				iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, a0, v721);
																				v747 = fla(cx.fp as u64 + 44032, 80);
																				cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 44032), iota(0), 80), &v733, 80);
																				break 'b160;
																			} else {
																				ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v739, v721);
																				v751 = fla(cx.fp as u64 + 44032, 80);
																				cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 44032), iota(0), 80), &v733, 80);
																				break 'b160;
																			}
																		}
																		cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 14592), iota(0), 80), &v733, 80);
																		v755 = ie9cddeb60a0e0146(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v737);
																		(v757, v758, v759, v760, v761) = (v733, splat(0u32 as u32), v722, v723, v724);
																		'l164: loop {
																			'b172: {
																				v762 = any(&v757);
																				if v762 {
																					v773 = clt_r(v758, v755);
																					v774 = and_r(v757, v773);
																					v775 = any(&v774);
																					if v775 {
																						'b178: {
																							v778 = ica48ab173b25b18d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v774, a0, v737, v758);
																							v779 = ceq_r(v778, splat(4294967295u32 as u32));
																							v781 = orr_r(v779, cge_r(v778, v466));
																							v782 = v781;
																							v783 = bic_r(v774, v782);
																							v784 = any(&v783);
																							if v784 {
																								v787 = fla(cx.fp as u64 + 12084, 80);
																								v788 = ld_u32(((cx.fp as u64 + 12084)) as *const u8, iota(0), 80);
																								v789 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v783, a0, v788, v778);
																								v791 = bsl_r(v783, ceq_r(v789, R([vdupq_n_u32(0); 2])), v781);
																								v794 = v791;
																								break 'b178;
																							} else {
																								v794 = v781;
																								break 'b178;
																							}
																						}
																						'b184: {
																							v795 = v794;
																							v796 = bic_r(v774, v795);
																							v797 = any(&v796);
																							if v797 {
																								v799 = if6941da5e8fe59c2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v796, a0, a1, v50, v458, v778);
																								v801 = bsl_r(v796, ceq_r(v799, R([vdupq_n_u32(0); 2])), v794);
																								v804 = v801;
																								break 'b184;
																							} else {
																								v804 = v794;
																								break 'b184;
																							}
																						}
																						'b192: {
																							v805 = v804;
																							v806 = bic_r(v774, v805);
																							v807 = any(&v806);
																							if v807 {
																								v809 = ib9a79d5d95e15787(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v806, a0, a1, v50, v778, (-1i64 as i32));
																								v811 = bsl_r(v806, ceq_r(v809, R([vdupq_n_u32(0); 2])), v804);
																								v814 = v811;
																								break 'b192;
																							} else {
																								v814 = v804;
																								break 'b192;
																							}
																						}
																						'b199: {
																							v815 = v814;
																							v816 = and_r(v774, v815);
																							v817 = bic_r(v774, v816);
																							v818 = bic_r(v817, v759);
																							v819 = any(&v818);
																							if v819 {
																								v821 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v818, a0, a1, v778, v480, a3, a4, v760);
																								v822 = bsl_r(v818, v821, v760);
																								if a2 {
																									v831 = bsl_r(v818, v821, v761);
																									v832 = orr_r(v759, v818);
																									(v825, v826, v827) = (v832, v822, v831);
																									break 'b199;
																								} else {
																									(v825, v826, v827) = (v759, v822, v761);
																									break 'b199;
																								}
																							} else {
																								(v825, v826, v827) = (v759, v760, v761);
																								break 'b199;
																							}
																						}
																						v828 = bic_r(v774, v825);
																						v829 = any(&v828);
																						if v829 {
																							v836 = bsl_r(v828, add_r(v758, splat(1u32 as u32)), v758);
																							(v757, v758, v759, v760, v761) = (v828, v836, v825, v826, v827);
																							continue 'l164;
																						} else {
																							(v764, v765, v766) = (v825, v826, v827);
																							break 'b172;
																						}
																					} else {
																						(v764, v765, v766) = (v759, v760, v761);
																						break 'b172;
																					}
																				} else {
																					(v764, v765, v766) = (v759, v760, v761);
																					break 'b172;
																				}
																			}
																			v767 = bic_r(v733, v764);
																			v768 = fla(cx.fp as u64 + 12084, 80);
																			v769 = ld_u32(((cx.fp as u64 + 12084)) as *const u8, iota(0), 80);
																			v770 = bsl_r(v767, v769, v721);
																			(v720, v721, v722, v723, v724) = (v767, v770, v764, v765, v766);
																			continue 'l146;
																		}
																	} else {
																		break 'b154;
																	}
																} else {
																	break 'b154;
																}
															}
															v727 = bic_r(v679, v722);
															v728 = bsl_r(v727, v723, v724);
															v729 = orr_r(v722, v727);
															(v714, v715, v716) = (v729, v723, v728);
															break 'b147;
														}
													} else {
														(v714, v715, v716) = (v666, v602, v665);
														break 'b147;
													}
												}
												v717 = bic_r(v667, v714);
												v718 = any(&v717);
												if v718 {
													(v841, v842, v843, v844, v845) = (v717, splat(0u32 as u32), v714, v715, v716);
													'l155: loop {
														'b163: {
															v846 = any(&v841);
															if v846 {
																v855 = clt_r(v842, v466);
																v856 = and_r(v841, v855);
																v857 = any(&v856);
																if v857 {
																	'b169: {
																		v860 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v856, a0, v458, v842);
																		v861 = ceq_r(v860, R([vdupq_n_u32(0); 2]));
																		v862 = v861;
																		v863 = bic_r(v856, v862);
																		v864 = any(&v863);
																		if v864 {
																			v867 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v863, a0, v465, v842);
																			v868 = bsl_r(v863, v867, v861);
																			v871 = v868;
																			break 'b169;
																		} else {
																			v871 = v861;
																			break 'b169;
																		}
																	}
																	'b177: {
																		v872 = v871;
																		v873 = bic_r(v856, v872);
																		v874 = any(&v873);
																		if v874 {
																			v876 = if6941da5e8fe59c2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v873, a0, a1, v50, v458, v842);
																			v878 = bsl_r(v873, ceq_r(v876, R([vdupq_n_u32(0); 2])), v871);
																			v881 = v878;
																			break 'b177;
																		} else {
																			v881 = v871;
																			break 'b177;
																		}
																	}
																	'b183: {
																		v882 = v881;
																		v883 = bic_r(v856, v882);
																		v884 = any(&v883);
																		if v884 {
																			v886 = ib9a79d5d95e15787(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v883, a0, a1, v50, v842, (-1i64 as i32));
																			v888 = bsl_r(v883, ceq_r(v886, R([vdupq_n_u32(0); 2])), v881);
																			v891 = v888;
																			break 'b183;
																		} else {
																			v891 = v881;
																			break 'b183;
																		}
																	}
																	'b191: {
																		v892 = v891;
																		v893 = and_r(v856, v892);
																		v894 = bic_r(v856, v893);
																		v895 = bic_r(v894, v843);
																		v896 = any(&v895);
																		if v896 {
																			v898 = i5236c93099492617(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v895, a0, a1, v842, v480, a3, a4, v844);
																			v899 = bsl_r(v895, v898, v844);
																			if a2 {
																				v908 = bsl_r(v895, v898, v845);
																				v909 = orr_r(v843, v895);
																				(v902, v903, v904) = (v909, v899, v908);
																				break 'b191;
																			} else {
																				(v902, v903, v904) = (v843, v899, v845);
																				break 'b191;
																			}
																		} else {
																			(v902, v903, v904) = (v843, v844, v845);
																			break 'b191;
																		}
																	}
																	v905 = bic_r(v856, v902);
																	v906 = any(&v905);
																	if v906 {
																		v913 = bsl_r(v905, add_r(v842, splat(1u32 as u32)), v842);
																		(v841, v842, v843, v844, v845) = (v905, v913, v902, v903, v904);
																		continue 'l155;
																	} else {
																		(v848, v849, v850) = (v902, v903, v904);
																		break 'b163;
																	}
																} else {
																	(v848, v849, v850) = (v843, v844, v845);
																	break 'b163;
																}
															} else {
																(v848, v849, v850) = (v843, v844, v845);
																break 'b163;
															}
														}
														v851 = bic_r(v717, v848);
														v852 = bsl_r(v851, v849, v850);
														v59 = v852;
														break 'b5;
													}
												} else {
													v59 = v716;
													break 'b5;
												}
											}
										} else {
											v59 = v665;
											break 'b5;
										}
									} else {
										v59 = v603;
										break 'b5;
									}
								}
							} else {
								v59 = v501;
								break 'b5;
							}
						} else {
							v59 = v445;
							break 'b5;
						}
					} else {
						v59 = v355;
						break 'b5;
					}
				} else {
					v59 = v105;
					break 'b5;
				}
			} else {
				v59 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v57 = i5e070643b18c3ecc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v31, a1, a2, v35, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `rr_entry`, called.
pub(super) unsafe fn i780b44dd83e59cea(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = idb156b0e1a278a0e(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `packed_get`, called.
pub(super) unsafe fn i784b07b646b44ff6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v25: R<4>;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: i64;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v43: R<4>;
	'b3: {
		v5 = k;
		v10 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i23ac479e82e7f279(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10 as u64), a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i23ac479e82e7f279(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v17 as u64), a1);
			v20 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(8u64) as u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(72u64) as u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `delta_batch_out_inner`, called.
pub(super) unsafe fn i7854909dac0ca576(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>) {
	let mut v7: R<2>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v55: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v72: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v146: R<2>;
	let mut v158: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: R<2>;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (l64(a0)[first(&v7)] as u64);
	v24 = eq64(a0, splat64(v22 as u64));
	v25 = bic_r(v7, v24);
	v26 = any(&v25);
	if v26 {
		v29 = cne_r(a3, splat(0u32 as u32));
		v30 = and_r(v7, v29);
		v31 = bic_r(v7, v30);
		v32 = any(&v31);
		if v32 {
			(v38, v39, v40, v41, v42) = (v31, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
			'l5: loop {
				v43 = any(&v38);
				if v43 {
					v45 = lda_u32(a0, v38);
					v47 = clt_r(v39, v45);
					v48 = and_r(v38, v47);
					v49 = any(&v48);
					if v49 {
						'b12: {
							v55 = mul_r(v39, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v58 = add64(splat64(a1 as u64), mul64(cat_w(v55, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v59 = add64(v58, splat64(360u64 as u64));
							v60 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v48, v55), 4);
							v61 = cne_r(v60, splat(0u32 as u32));
							v62 = v61;
							v63 = bic_r(v48, v62);
							v64 = add64(v58, splat64(364u64 as u64));
							v65 = ld_u32(base_on(&v63, 0u64.wrapping_add((a1 as u64)).wrapping_add(364u64)), ix_on(v63, v55), 4);
							v68 = bsl_r(v48, orr_r(v61, cne_r(v65, splat(0u32 as u32))), v40);
							v69 = v68;
							v70 = and_r(v48, v69);
							v71 = a2.wrapping_add(0u64);
							v72 = (((base_on(&v70, (v71 as u64)) as u64)) as *const u32).read_unaligned();
							v75 = and_r(v68, splat(if ((v72 == 0u32)) { u32::MAX } else { 0 }));
							v76 = and_r(v48, v75);
							v77 = any(&v76);
							if v77 {
								v80 = a2.wrapping_add(4u64);
								v82 = lda_u32(add64(a0, splat64(8u64 as u64)), v76);
								v83 = R(core::array::from_fn(|r| vshlq_u32(v82.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32)))));
								v84 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v76, v55), 4);
								v86 = cne_r(v84, splat(0u32 as u32));
								v87 = and_r(v76, v86);
								v88 = bic_r(v76, v86);
								v90 = bsl_r(v88, splat(0u32 as u32), bsl_r(v87, splat(1u32 as u32), v41));
								v91 = orr_r(v83, v90);
								v92 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(364u64)) as *const u8, ix_on(v76, v55), 4);
								v94 = cne_r(v92, splat(0u32 as u32));
								v95 = and_r(v76, v94);
								v96 = bic_r(v76, v94);
								v98 = bsl_r(v96, splat(0u32 as u32), bsl_r(v95, splat(2u32 as u32), v42));
								(((v80 as u64)) as *mut u32).write_unaligned((words2(orr_r(v91, v98))[last(&v76)] as u32));
								(((v71 as u64)) as *mut u32).write_unaligned(1u32);
								(v104, v105) = (v90, v98);
								break 'b12;
							} else {
								(v104, v105) = (v41, v42);
								break 'b12;
							}
						}
						(v107, v108) = (v48, splat(0u32 as u32));
						'l13: loop {
							'b18: {
								v109 = any(&v107);
								if v109 {
									v114 = add64(a0, splat64(4u64 as u64));
									v115 = lda_u32(v114, v107);
									v117 = clt_r(v108, v115);
									v118 = and_r(v107, v117);
									v119 = any(&v118);
									if v119 {
										'b23: {
											v123 = lda_u32(add64(a0, splat64(12u64 as u64)), v118);
											v124 = lda_u32(v114, v118);
											v127 = add_r(add_r(v123, mul_r(v39, v124)), v108);
											v131 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v118, v127), 4);
											v133 = cne_r(v131, splat(4294967295u32 as u32));
											v134 = and_r(v118, v133);
											v135 = any(&v134);
											if v135 {
												v138 = add_r(splat(72u32 as u32), v131);
												v141 = add64(splat64(a2 as u64), mul64(cat_w(v138, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v146 = lda_u32(add64(v58, mul64(cat_w(add_r(splat(60u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v134);
												{ let i = words2(v138); stj_u32(v134, v146, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b23;
											} else {
												break 'b23;
											}
										}
										v150 = bic_r(v118, v30);
										v151 = any(&v150);
										if v151 {
											v154 = bsl_r(v150, add_r(v108, splat(1u32 as u32)), v108);
											(v107, v108) = (v150, v154);
											continue 'l13;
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
							v111 = bic_r(v48, v30);
							v112 = any(&v111);
							if v112 {
								v158 = bsl_r(v111, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41, v42) = (v111, v158, v68, v104, v105);
								continue 'l5;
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
		} else {
			return ;
		}
	} else {
		i18cfe2cc05c6c700(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v22, a1, a2, a3);
		return ;
	}
}

/// `consolidate_encruns_items`'s chunk of every lane.
pub(super) unsafe fn i788ed6b13c581d91(cx: Cx) {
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
	i175cf1e0737826e2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xany`, called.
pub(super) unsafe fn i78ad62b7951430a9(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v24 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
			v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v29 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v22, v28);
			v31 = ceq_r(v29, splat(4294967295u32 as u32));
			v32 = and_r(v3, v31);
			v33 = bic_r(v3, v32);
			v34 = any(&v33);
			if v34 {
				v40 = add64(a0, splat64(192u64 as u64));
				v41 = lda_u64(v40, v33);
				v42 = lda_u64(v40, v33);
				v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
				v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v33);
				v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v33);
				v55 = id03f18c1142af2b3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v33, a0, v29, splat(a2 as u32), v53);
				v57 = ceq_r(v55, splat(4294967295u32 as u32));
				v58 = and_r(v33, v57);
				v59 = orr_r(v32, v58);
				v60 = bic_r(v33, v59);
				v61 = any(&v60);
				if v61 {
					'b10: {
						v64 = fla(cx.fp as u64 + 9216, 352);
						v65 = fla(cx.fp as u64 + 20480, 352);
						v66 = (l64(a0)[first(&v60)] as u64);
						v68 = eq64(a0, splat64(v66 as u64));
						v69 = bic_r(v60, v68);
						v70 = any(&v69);
						if v70 {
							ib463f685f9dc223e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, a0, a1, v29, v55);
							v74 = fla(cx.fp as u64 + 65536, 352);
							cpy(at((cx.fp as u64 + 20480), iota(0), 352), at((cx.fp as u64 + 65536), iota(0), 352), &v60, 352);
							break 'b10;
						} else {
							i5f1d1ed994181375(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, v66, a1, v29, v55);
							v78 = fla(cx.fp as u64 + 65536, 352);
							cpy(at((cx.fp as u64 + 20480), iota(0), 352), at((cx.fp as u64 + 65536), iota(0), 352), &v60, 352);
							break 'b10;
						}
					}
					cpy(at((cx.fp as u64 + 9216), iota(0), 352), at((cx.fp as u64 + 20480), iota(0), 352), &v60, 352);
					v82 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, v64);
					(v84, v85, v86, v87) = (v60, v82, splat(if false { u32::MAX } else { 0 }), v59);
					'l11: loop {
						'b16: {
							v88 = any(&v84);
							if v88 {
								v96 = cne_r(v85, splat(4294967295u32 as u32));
								v97 = and_r(v84, v96);
								v98 = any(&v97);
								if v98 {
									v101 = if6941da5e8fe59c2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v97, a0, a1, v29, v55, v85);
									v102 = v101;
									v103 = and_r(v97, v102);
									v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v86);
									v105 = orr_r(v87, v103);
									v106 = bic_r(v97, v105);
									v107 = any(&v106);
									if v107 {
										v110 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v106, v64);
										v111 = bsl_r(v106, v110, v85);
										(v84, v85, v86, v87) = (v106, v111, v104, v105);
										continue 'l11;
									} else {
										(v90, v91) = (v105, v104);
										break 'b16;
									}
								} else {
									(v90, v91) = (v87, v86);
									break 'b16;
								}
							} else {
								(v90, v91) = (v87, v86);
								break 'b16;
							}
						}
						v92 = bic_r(v60, v90);
						v93 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v91);
						v38 = v93;
						break 'b5;
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = i091034377b3e2ad1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `consolidate_enc_items`'s chunk of every lane.
pub(super) unsafe fn i78cad9c7dd47a323(cx: Cx) {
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
	i7669e2d27591482a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `atoms_end`, called.
pub(super) unsafe fn i78cffbd15f5a8ecb(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v19: i32;
	let mut v20: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v19 = v14.wrapping_add(v17.wrapping_mul((8i64 as i32)));
	v20 = (v19 as u32);
	v22 = add_r(splat(v20 as u32), mul_r(splat(8u32 as u32), a1));
	v25 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v22), 1);
	return v25;
}

/// `rl_find`, called.
pub(super) unsafe fn i78fd414b0a711999(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v19: R<2>;
	let mut v27: bool;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v61: R<2>;
	'b4: {
		v1 = k;
		v6 = 0u32;
		v12 = ceq_r(a1, splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23, v24, v25, v26) = (v14, splat(0u32 as u32), splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v13);
			'l3: loop {
				'b9: {
					v27 = any(&v21);
					if v27 {
						v35 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v36 = bsl_r(v21, splat(v35 as u32), v23);
						v38 = clt_r(v22, v36);
						v39 = and_r(v21, v38);
						v40 = any(&v39);
						if v40 {
							v46 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v22), splat(0u32 as u32))));
							v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v39, v46), 1);
							v50 = bsl_r(v39, v49, v24);
							v52 = ceq_r(v50, a1);
							v53 = and_r(v39, v52);
							v54 = bsl_r(v53, v22, v25);
							v55 = orr_r(v26, v53);
							v56 = bic_r(v39, v55);
							v57 = any(&v56);
							if v57 {
								v61 = bsl_r(v56, add_r(v22, splat(1u32 as u32)), v22);
								(v21, v22, v23, v24, v25, v26) = (v56, v61, v36, v50, v54, v55);
								continue 'l3;
							} else {
								(v29, v30) = (v55, v54);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v14, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v19 = v32;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `probe_of`, called.
pub(super) unsafe fn i79df2ee2fef65575(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i64) {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u64;
	let mut v19: u64;
	v0 = k;
	v6 = (cx.fp as u64 + 6400);
	v7 = (cx.fp as u64 + 17664);
	i80c3f1e936a85965(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = (cx.fp as u64 + 57856);
	{ let f = [(v9 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v7 as u64) as *mut u8, 352); }
	{ let f = [(v7 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v6 as u64) as *mut u8, 352); }
	v12 = (cx.fp as u64 + 6700);
	(((v12 as u64)) as *mut u32).write_unaligned(1u32);
	v14 = (cx.fp as u64 + 6680);
	(((v14 as u64)) as *mut u64).write_unaligned(((a2 as u64)));
	v17 = (cx.fp as u64 + 6664);
	(((v17 as u64)) as *mut i64).write_unaligned(a3);
	v19 = (cx.fp as u64 + 29184);
	{ let f = [(v6 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v19 as u64) as *mut u8, 352); }
	return ;
}

/// `k0_pass_stmts`'s chunk of every lane.
pub(super) unsafe fn i7a6ca1f771724776(cx: Cx) {
	let mut v11: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<2>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<2>;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v176: u64;
	let mut v177: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v185: u32;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<2>;
	let mut v190: u32;
	let mut v194: bool;
	let mut v200: u32;
	let mut v201: u32;
	let mut v211: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v208: u32;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v218: u32;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v258: R<4>;
	let mut v263: R<2>;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v261: R<4>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v305: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: u32;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: u32;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v288: u32;
	let mut v290: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v301: bool;
	let mut v328: R<4>;
	let mut v329: R<2>;
	let mut v430: R<2>;
	let mut v431: u32;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v440: R<2>;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v454: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v466: u32;
	let mut v467: u32;
	let mut v468: u32;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v354: R<2>;
	let mut v355: u32;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: u32;
	let mut v371: R<4>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v411: u32;
	let mut v386: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v395: R<4>;
	let mut v399: u32;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v402: u32;
	let mut v403: u32;
	let mut v406: u64;
	let mut v407: u32;
	let mut v409: u32;
	let mut v422: u32;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 2]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v44 = (cx.tg as u64 + 0);
		v45 = 0u32;
		v55 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v95 = (cx.fp as u64 + 60416);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v17, v15, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v17, v15, v98);
			v106 = v13.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v14.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v16.wrapping_add(v115);
			v117 = v17.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v44.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words2(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words2(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v165 = (((v106.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v165);
				v167 = (cx.fp as u64 + 43520);
				{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v167 as u64) as *mut u8, 176); }
				v169 = (((v109 as u64)) as *const u64).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v11, v167, ((v169 as u32)));
				v173 = (((v106.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v174 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v173);
				v176 = (((v171.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v177 = (v176 as u32);
				v181 = v166.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v177)) as u64)));
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v185 = 400u32.wrapping_add(4u32.wrapping_mul(v177.wrapping_add(1u32)));
				if ((v182 > 0u32)) {
					v190 = v182;
					break 'b28;
				} else {
					v190 = 1u32;
					break 'b28;
				}
			}
			v194 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v117, 2u32, ((v185.wrapping_add(40u32.wrapping_mul(v190)) as u64)));
			if ((!v194)) {
				return;
			} else {
				'b34: {
					if ((0u32 < v118)) {
						(v200, v201) = (0u32, 0u32);
						'l33: loop {
							v206 = (((v166.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v200)) as u64))) as u64)) as *const u32).read_unaligned();
							v207 = v201.wrapping_add(v206);
							v208 = v200.wrapping_add(1u32);
							if ((v208 < v118)) {
								(v200, v201) = (v208, v207);
								continue 'l33;
							} else {
								v211 = v207;
								break 'b34;
							}
						}
					} else {
						v211 = 0u32;
						break 'b34;
					}
				}
				v212 = fla(cx.fp as u64 + 30720, 168);
				v213 = fla(cx.fp as u64 + 36096, 168);
				i66f303ba4375c33f(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v171, v174, v118);
				v215 = fla(cx.fp as u64 + 55296, 168);
				cpy(at((cx.fp as u64 + 36096), iota(0), 168), at((cx.fp as u64 + 55296), iota(0), 168), &v11, 168);
				cpy(at((cx.fp as u64 + 30720), iota(0), 168), at((cx.fp as u64 + 36096), iota(0), 168), &v11, 168);
				v218 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v171, v118);
				if ((0u32 < v218)) {
					(v225, v226, v227, v228, v229, v230, v231, v232, v233, v234, v235) = (0u32, splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), v211, splat(v45 as u32), splat(v45 as u32));
					'l39: loop {
						'b42: {
							v236 = add_r(splat(v225 as u32), v90);
							v237 = clt_r(v236, splat(v218 as u32));
							v238 = v237;
							v239 = any(&v238);
							if v239 {
								v243 = if5138b3532a3aadd(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v238, v212, v236);
								v244 = bsl_r(v238, v243, v237);
								v247 = v244;
								break 'b42;
							} else {
								v247 = v237;
								break 'b42;
							}
						}
						'b51: {
							v248 = fla(cx.fp as u64 + 42496, 8);
							v249 = v247;
							v250 = bic_r(v11, v249);
							v252 = bsl_r(v250, splat(0u32 as u32), bsl_r(v249, splat(1u32 as u32), v226));
							v253 = and_r(v90, splat(7));
							v254 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
							v255 = v91.checked_div(8u32).unwrap_or(0);
							if ((v255 <= 1u32)) {
								v258 = fla(cx.fp as u64 + 45568, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(4 * r), v.0[r]); } }
								(v263, v264, v265) = (v252, 1u32, v227);
								'l45: loop {
									v266 = { let v = words2(v263); let l = words2(splat(v264 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v267 = iota(cx.lid0 % 32);
									v269 = cge_r(v267, splat(v264 as u32));
									v270 = bic_r(v11, v269);
									v272 = bsl_r(v270, v263, bsl_r(v269, v266, v265));
									v274 = cge_r(v253, splat(v264 as u32));
									v276 = bsl_r(v274, add_r(v263, v272), v263);
									v277 = v264.wrapping_shl(1u32 as u32);
									if ((v277 < 8u32)) {
										(v263, v264, v265) = (v276, v277, v272);
										continue 'l45;
									} else {
										v281 = { let v = words2(v276); let l = words2(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v281; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(4 * r), v.0[r]); } }
										v283 = fla(cx.fp as u64 + 45312, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v276, v252), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v286 = fla(cx.fp as u64 + 45316, 8);
										v287 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
										v288 = (((cx.fp as u64 + 45568).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v288 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v290 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v11, 8);
										(v293, v294, v295, v296) = (v272, v228, v229, v230);
										break 'b51;
									}
								}
							} else {
								v261 = fla(cx.fp as u64 + 45568, 4);
								(v303, v304, v305) = (v252, 1u32, v228);
								'l46: loop {
									v306 = { let v = words2(v303); let l = words2(splat(v304 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v307 = iota(cx.lid0 % 32);
									v309 = cge_r(v307, splat(v304 as u32));
									v310 = bic_r(v11, v309);
									v312 = bsl_r(v310, v303, bsl_r(v309, v306, v305));
									v314 = cge_r(v253, splat(v304 as u32));
									v316 = bsl_r(v314, add_r(v303, v312), v303);
									v317 = v304.wrapping_shl(1u32 as u32);
									if ((v317 < 8u32)) {
										(v303, v304, v305) = (v316, v317, v312);
										continue 'l46;
									} else {
										'b56: {
											{ let v: R<2> = v316; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(4 * r), v.0[r]); } }
											v323 = ceq_r(v253, splat(7u32 as u32));
											v324 = any(&v323);
											if v324 {
												v328 = add64(splat64(v44 as u64), mul64(cat_w(v254, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v329 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
												{ let i = words2(v254); stj_u32(v323, v329, |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b70: {
											if ((v255 <= 8u32)) {
												v337 = clt_r(v253, splat(v255 as u32));
												v338 = bic_r(v11, v337);
												v342 = ld_u32(base_on(&v337, 0u64.wrapping_add((v44 as u64))), ix_on(v337, v253), 4);
												v344 = bsl_r(v338, splat(0u32 as u32), bsl_r(v337, v342, v229));
												(v354, v355, v356) = (v344, 1u32, v230);
												'l62: loop {
													v357 = { let v = words2(v354); let l = words2(splat(v355 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v359 = cge_r(v307, splat(v355 as u32));
													v360 = bic_r(v11, v359);
													v362 = bsl_r(v360, v354, bsl_r(v359, v357, v356));
													v364 = cge_r(v253, splat(v355 as u32));
													v366 = bsl_r(v364, add_r(v354, v362), v354);
													v367 = v355.wrapping_shl(1u32 as u32);
													if ((v367 < 8u32)) {
														(v354, v355, v356) = (v366, v367, v362);
														continue 'l62;
													} else {
														v371 = fla(cx.fp as u64 + 45312, 8);
														v372 = sub_r(v366, v344);
														v374 = { let v = words2(v372); let l = words2(and_r(v254, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v375 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v374, v375), v252), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v379 = fla(cx.fp as u64 + 45316, 8);
														v380 = { let v = words2(v366); let l = words2(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v380, |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v347, v348) = (v344, v362);
														break 'b70;
													}
												}
											} else {
												'b69: {
													if v121 {
														'b73: {
															if v121 {
																if ((0u32 < v255)) {
																	(v402, v403) = (0u32, 0u32);
																	'l74: loop {
																		v406 = v44.wrapping_add((((v402 as u64)).wrapping_mul(4u64)));
																		v407 = (((v406 as u64)) as *const u32).read_unaligned();
																		(((v406 as u64)) as *mut u32).write_unaligned(v403);
																		v409 = v403.wrapping_add(v407);
																		if v121 {
																			v422 = v402.wrapping_add(1u32);
																			if v121 {
																				if ((v422 < v255)) {
																					(v402, v403) = (v422, v409);
																					continue 'l74;
																				} else {
																					v411 = v409;
																					break 'b73;
																				}
																			} else {
																				v411 = v409;
																				break 'b73;
																			}
																		} else {
																			v411 = v409;
																			break 'b73;
																		}
																	}
																} else {
																	v411 = 0u32;
																	break 'b73;
																}
															} else {
																v411 = 0u32;
																break 'b73;
															}
														}
														(((v44.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v411);
														break 'b69;
													} else {
														break 'b69;
													}
												}
												v386 = fla(cx.fp as u64 + 45312, 8);
												v390 = ld_u32((0u64.wrapping_add((v44 as u64))) as *const u8, v254, 4);
												v391 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v390, v391), v252), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v395 = fla(cx.fp as u64 + 45316, 8);
												v399 = (((v44.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v399 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v347, v348) = (v229, v230);
												break 'b70;
											}
										}
										v350 = fla(cx.fp as u64 + 45312, 8);
										v351 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v11, 8);
										(v293, v294, v295, v296) = (v227, v312, v347, v348);
										break 'b51;
									}
								}
							}
						}
						'b57: {
							v297 = fla(cx.fp as u64 + 46592, 8);
							v298 = fla(cx.fp as u64 + 42752, 8);
							cpy(at((cx.fp as u64 + 42752), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
							cpy(at((cx.fp as u64 + 42496), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v11, 8);
							v301 = any(&v249);
							if v301 {
								v430 = bsl_r(v249, splat(v185 as u32), v231);
								v431 = (((v181 as u64)) as *const u32).read_unaligned();
								v432 = bsl_r(v249, splat(v431 as u32), v232);
								v434 = add_r(v430, mul_r(splat(32u32 as u32), v432));
								v435 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v440 = add_r(v434, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v233 as u32), v435)), splat(0u32 as u32))));
								{ let i = words2(v440); stj_u32(v249, splat(v118 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v444 = bsl_r(v249, splat(v185 as u32), v234);
								v445 = (((v181 as u64)) as *const u32).read_unaligned();
								v446 = bsl_r(v249, splat(v445 as u32), v235);
								v448 = add_r(v444, mul_r(splat(32u32 as u32), v446));
								v449 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v454 = add_r(v448, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v233 as u32), v449)), splat(1u32 as u32))));
								{ let i = words2(v454); stj_u32(v249, v236, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v460, v461, v462, v463) = (v430, v432, v444, v446);
								break 'b57;
							} else {
								(v460, v461, v462, v463) = (v231, v232, v234, v235);
								break 'b57;
							}
						}
						v464 = fla(cx.fp as u64 + 42500, 8);
						v465 = ld_u32(((cx.fp as u64 + 42500)) as *const u8, iota(0), 8);
						v466 = (((cx.fp as u64 + 42500).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
						v467 = v233.wrapping_add(v466);
						v468 = v225.wrapping_add(v91);
						if ((v468 < v218)) {
							(v225, v226, v227, v228, v229, v230, v231, v232, v233, v234, v235) = (v468, v252, v293, v294, v295, v296, v460, v461, v467, v462, v463);
							continue 'l39;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `ukl_stc_u32`, called.
pub(super) unsafe fn i7ac77141bffd6e73(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<4>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32(v20, v15, (lo::<2, 4>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		ic3092915afdacaf5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

