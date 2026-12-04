//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_encsum_items_inner`, called.
pub(super) unsafe fn ia7b23a1103d0b216(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
									v167 = i759f7dd5b1040b8c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i6cbc27979bbe2e1b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `sort_items`, called.
pub(super) unsafe fn ia7cab78970294f36(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = i348dd44e89e8ae42(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `wv_rfits`, called.
pub(super) unsafe fn ia7cfd994b51e9fc6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u32;
	let mut v9: R<2>;
	let mut v19: bool;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v34: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	v2 = k;
	v8 = 0u32;
	v9 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	(v23, v24, v25, v26, v27, v28, v29) = (v2, splat(0u32 as u32), splat(v8 as u32), splat(v8 as u32), splat(if v19 { u32::MAX } else { 0 }), v9, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v30 = any(&v23);
			if v30 {
				v37 = add_r(a1, splat(8u32 as u32));
				v40 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v23, v37), 1);
				v41 = bsl_r(v23, v40, v25);
				v43 = clt_r(v24, v41);
				v44 = and_r(v23, v43);
				v45 = any(&v44);
				if v45 {
					'b9: {
						v52 = bsl_r(v44, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v24)))), v26);
						v54 = add64(splat64(v21 as u64), cat_w(v52, R([vdupq_n_u32(0); 2])));
						v55 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v44, v52), 1);
						v57 = ceq_r(v55, splat(3u32 as u32));
						v58 = and_r(v44, v57);
						v59 = bic_r(v44, v57);
						v60 = any(&v58);
						if v60 {
							v63 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v58, splat64(a2 as u64), a3, v24);
							v64 = add_r(v52, splat(4u32 as u32));
							v67 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v58, v64), 1);
							v70 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v58, splat64(a2 as u64), a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v67.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v72 = ne64(v63, v70);
							v73 = and_r(v58, v72);
							v74 = bsl_r(v73, splat(if false { u32::MAX } else { 0 }), v27);
							v75 = orr_r(v28, v73);
							(v78, v79) = (v74, v75);
							break 'b9;
						} else {
							(v78, v79) = (v27, v28);
							break 'b9;
						}
					}
					'b14: {
						v80 = any(&v59);
						if v80 {
							'b15: {
								v82 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v59, v52), 1);
								v83 = ceq_r(v82, splat(2u32 as u32));
								v85 = orr_r(v83, ceq_r(v82, splat(4u32 as u32)));
								v88 = bsl_r(v59, orr_r(v85, ceq_r(v82, splat(5u32 as u32))), v29);
								v89 = v88;
								v90 = and_r(v59, v89);
								v91 = any(&v90);
								if v91 {
									v100 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v90, splat64(a2 as u64), a3, v24);
									v101 = if13a4137733075d7(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v90, a0, v52);
									v103 = bsl_r(v90, ne64(v100, v101), v88);
									v106 = v103;
									break 'b15;
								} else {
									v106 = v88;
									break 'b15;
								}
							}
							v107 = v106;
							v108 = and_r(v59, v107);
							v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v78);
							v110 = orr_r(v79, v108);
							(v94, v95, v96) = (v110, v109, v88);
							break 'b14;
						} else {
							(v94, v95, v96) = (v79, v78, v29);
							break 'b14;
						}
					}
					v97 = bic_r(v44, v94);
					v98 = any(&v97);
					if v98 {
						v113 = bsl_r(v97, add_r(v24, splat(1u32 as u32)), v24);
						(v23, v24, v25, v26, v27, v28, v29) = (v97, v113, v41, v52, v95, v94, v96);
						continue 'l1;
					} else {
						(v32, v33) = (v94, v95);
						break 'b6;
					}
				} else {
					(v32, v33) = (v28, v27);
					break 'b6;
				}
			} else {
				(v32, v33) = (v28, v27);
				break 'b6;
			}
		}
		v34 = bic_r(v2, v32);
		return bsl_r(v34, splat(if true { u32::MAX } else { 0 }), v33);
	}
}

/// `consolidate_seal`'s chunk of every lane.
pub(super) unsafe fn ia84ee6f37358249a(cx: Cx) {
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
	i24c9777cef9bd2da(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_gate_gate_inner`, called.
pub(super) unsafe fn ia8801f8831584576(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v19: R<2>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v63: bool;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v107: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v459: R<2>;
	let mut v460: R<4>;
	let mut v462: R<4>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v315: u32;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v339: u32;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v391: R<4>;
	let mut v389: bool;
	let mut v396: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v414: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v425: R<2>;
	let mut v426: R<4>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v437: R<2>;
	v19 = k;
	v49 = R([vdupq_n_u32(0); 2]);
	v50 = 0u32;
	v63 = false;
	v72 = (l64(a3)[first(&v19)] as u64);
	v74 = eq64(a3, splat64(v72 as u64));
	v75 = bic_r(v19, v74);
	v76 = any(&v75);
	if v76 {
		v78 = (cx.fp as u64 + 7936);
		v79 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v81 = (cx.fp as u64 + 40960);
		{ let f = [(v81 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v79 as u64) as *mut u8, 176); }
		{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v78 as u64) as *mut u8, 176); }
		v84 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
		v86 = ceq_r(v84, splat(4294967295u32 as u32));
		v87 = and_r(v19, v86);
		v88 = bic_r(v19, v87);
		v89 = any(&v88);
		if v89 {
			'b7: {
				v93 = (words2(v84)[first(&v88)] as u32);
				v94 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v88, a5, a3, v93);
				v96 = lda_u32(add64(a3, splat64(12u64 as u64)), v88);
				v101 = bsl_w(v88, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v84, v96), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = lda_u32(add64(a3, splat64(16u64 as u64)), v88);
				v107 = bsl_w(v88, add64(splat64(a2 as u64), cat_w(mul_r(v84, v103), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v113 = mul64(cat_w(mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v115 = bsl_w(v88, add64(splat64(a4 as u64), v113), splat64(a4 as u64));
				v117 = bsl_w(v88, add64(splat64(a5 as u64), v113), splat64(a5 as u64));
				v120 = add_r(mul_r(sub_r(splat(a27 as u32), v94), splat(8u32 as u32)), a28);
				v121 = lda_u32(a3, v88);
				v126 = lda_u32(add64(v115, mul64(cat_w(add_r(splat(0u32 as u32), v121), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v88);
				v127 = cge_r(v120, v126);
				v128 = v127;
				v129 = bic_r(v88, v128);
				v130 = any(&v129);
				if v130 {
					v134 = lda_u32(add64(v117, splat64(360u64 as u64)), v129);
					v135 = cne_r(v134, splat(0u32 as u32));
					v136 = v135;
					v137 = bic_r(v129, v136);
					v139 = lda_u32(add64(v117, splat64(364u64 as u64)), v137);
					v142 = bsl_r(v129, orr_r(v135, cne_r(v139, splat(0u32 as u32))), v127);
					v145 = v142;
					break 'b7;
				} else {
					v145 = v127;
					break 'b7;
				}
			}
			v146 = v145;
			v147 = and_r(v88, v146);
			v148 = orr_r(v87, v147);
			v149 = bic_r(v88, v148);
			v150 = any(&v149);
			if v150 {
				'b14: {
					v153 = lda_u32(add64(v107, splat64(4u64 as u64)), v149);
					v154 = lda_u32(v107, v149);
					v155 = ceq_r(v154, splat(4u32 as u32));
					v156 = ceq_r(v154, splat(3u32 as u32));
					v158 = orr_r(v155, v156);
					v159 = and_r(v149, v158);
					v160 = any(&v159);
					if v160 {
						v164 = lda_u32(add64(v101, splat64(4u64 as u64)), v159);
						v165 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v159, v78, v164);
						v167 = lda_u32(add64(v165, splat64(320u64 as u64)), v159);
						v170 = cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v167)), R([vdupq_n_u32(0); 2]));
						v171 = (l64(v117)[first(&v159)] as u64);
						v172 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v159, v171, 10u32, v170);
						v174 = ceq_r(v172, R([vdupq_n_u32(0); 2]));
						v175 = and_r(v159, v174);
						v176 = bic_r(v159, v175);
						v177 = bic_r(v176, v148);
						v178 = any(&v177);
						if v178 {
							v187 = lda_u32(add64(v101, splat64(40u64 as u64)), v177);
							v188 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v177, v78, v187);
							sta_u32(add64(v188, splat64(320u64 as u64)), v177, splat(0u32 as u32));
							v191 = v156;
							v192 = and_r(v177, v191);
							v193 = orr_r(v175, v192);
							v181 = v193;
							break 'b14;
						} else {
							v181 = v175;
							break 'b14;
						}
					} else {
						v181 = v49;
						break 'b14;
					}
				}
				'b19: {
					v182 = bic_r(v149, v181);
					v183 = bic_r(v182, v148);
					v184 = any(&v183);
					if v184 {
						v197 = lda_u32(add64(v101, splat64(0u64 as u64)), v183);
						v198 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v183, v78, v197);
						v200 = lda_u32(add64(v101, splat64(4u64 as u64)), v183);
						v201 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v183, v78, v200);
						v202 = add64(v201, splat64(352u64 as u64));
						v203 = lda_u32(v202, v183);
						v204 = ceq_r(v203, splat(0u32 as u32));
						v205 = v204;
						v206 = bic_r(v183, v205);
						v207 = add64(v201, splat64(356u64 as u64));
						v208 = lda_u32(v207, v206);
						v211 = orr_r(v204, cne_r(v208, splat(0u32 as u32)));
						v212 = and_r(v183, v211);
						v213 = orr_r(v181, v212);
						v214 = bic_r(v183, v213);
						v215 = bic_r(v214, v148);
						v216 = any(&v215);
						if v216 {
							'b24: {
								v220 = add64(v201, splat64(324u64 as u64));
								v221 = lda_u32(v220, v215);
								v223 = cne_r(v221, splat(0u32 as u32));
								v224 = and_r(v215, v223);
								v225 = any(&v224);
								if v225 {
									sta_u32(v207, v224, splat(1u32 as u32));
									v229 = orr_r(v213, v224);
									v232 = v229;
									break 'b24;
								} else {
									v232 = v213;
									break 'b24;
								}
							}
							v233 = bic_r(v215, v232);
							v234 = bic_r(v233, v148);
							v235 = any(&v234);
							if v235 {
								'b32: {
									if v235 {
										(v239, v240, v241, v242, v243, v244, v245, v246) = (0u32, splat(if v63 { u32::MAX } else { 0 }), splat(if v63 { u32::MAX } else { 0 }), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l31: loop {
											'b39: {
												v248 = add_r(mul_r(v153, splat(8u32 as u32)), splat(v239 as u32));
												v250 = lda_u32(add64(v198, splat64(324u64 as u64)), v234);
												v256 = lda_u32(add64(v198, cat_w(add_r(add_r(v250, mul_r(splat(128u32 as u32), v248)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v234);
												v258 = bsl_r(v234, cne_r(v256, splat(0u32 as u32)), v240);
												v260 = ceq_r(v258, R([vdupq_n_u32(0); 2]));
												v261 = and_r(v234, v260);
												v262 = bic_r(v234, v261);
												v263 = bic_r(v262, v148);
												v264 = any(&v263);
												if v264 {
													'b42: {
														v275 = lda_u32(add64(v101, splat64((((2u32.wrapping_add(v239) as u64)).wrapping_mul(4u64)) as u64)), v263);
														v276 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v263, v78, v275);
														v278 = lda_u32(add64(v276, splat64(328u64 as u64)), v263);
														v280 = bsl_r(v263, ceq_r(v278, splat(810440018u32 as u32)), v241);
														v281 = v280;
														v282 = and_r(v263, v281);
														v283 = bic_r(v263, v281);
														v284 = any(&v282);
														if v284 {
															v295 = lda_u32(add64(v276, splat64(336u64 as u64)), v282);
															v297 = lda_u32(add64(v276, splat64(332u64 as u64)), v282);
															v299 = clt_r(v295, v297);
															v300 = and_r(v282, v299);
															v301 = bic_r(v282, v299);
															v303 = bsl_r(v301, v297, bsl_r(v300, v295, v242));
															v304 = bsl_r(v282, v303, v243);
															(v307, v308) = (v304, v303);
															break 'b42;
														} else {
															(v307, v308) = (v243, v242);
															break 'b42;
														}
													}
													v309 = bsl_r(v283, splat(0u32 as u32), v307);
													v311 = lda_u32(add64(v276, splat64(340u64 as u64)), v282);
													v313 = bsl_r(v283, splat(0u32 as u32), bsl_r(v282, v311, v244));
													v315 = 384u32.wrapping_add(8u32.wrapping_mul(v239));
													v318 = add64(v201, splat64(((v315.wrapping_add(4u32) as u64)) as u64));
													v319 = lda_u32(v318, v263);
													v321 = cgt_r(v313, splat(0u32 as u32));
													v322 = and_r(v263, v321);
													v323 = bsl_r(v322, splat(if true { u32::MAX } else { 0 }), v245);
													v325 = cgt_r(v309, v319);
													v326 = and_r(v263, v325);
													v327 = bsl_r(v326, splat(if true { u32::MAX } else { 0 }), v246);
													v329 = ceq_r(v154, splat(2u32 as u32));
													v330 = and_r(v263, v329);
													v331 = any(&v330);
													if v331 {
														sta_u32(add64(v201, splat64(((v315 as u64)) as u64)), v330, v319);
														sta_u32(v318, v330, v309);
														(v287, v288, v289, v290, v291, v292) = (v280, v308, v309, v313, v323, v327);
														break 'b39;
													} else {
														(v287, v288, v289, v290, v291, v292) = (v280, v308, v309, v313, v323, v327);
														break 'b39;
													}
												} else {
													(v287, v288, v289, v290, v291, v292) = (v241, v242, v243, v244, v245, v246);
													break 'b39;
												}
											}
											if v235 {
												v339 = v239.wrapping_add(1u32);
												if v235 {
													if ((v339 < 8u32)) {
														(v239, v240, v241, v242, v243, v244, v245, v246) = (v339, v258, v287, v288, v289, v290, v291, v292);
														continue 'l31;
													} else {
														(v266, v267) = (v291, v292);
														break 'b32;
													}
												} else {
													(v266, v267) = (v291, v292);
													break 'b32;
												}
											} else {
												(v266, v267) = (v291, v292);
												break 'b32;
											}
										}
									} else {
										(v266, v267) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										break 'b32;
									}
								}
								if v235 {
									v348 = ceq_r(v154, splat(2u32 as u32));
									v349 = and_r(v234, v348);
									v350 = orr_r(v232, v349);
									v351 = bic_r(v234, v350);
									v352 = bic_r(v351, v148);
									v353 = any(&v352);
									if v353 {
										'b51: {
											v356 = v266;
											v357 = and_r(v352, v356);
											v358 = any(&v357);
											if v358 {
												sta_u32(v207, v357, splat(2u32 as u32));
												v362 = orr_r(v350, v357);
												v365 = v362;
												break 'b51;
											} else {
												v365 = v350;
												break 'b51;
											}
										}
										v366 = bic_r(v352, v365);
										v367 = bic_r(v366, v148);
										v368 = any(&v367);
										if v368 {
											'b60: {
												v370 = add64(v201, splat64(364u64 as u64));
												v371 = lda_u32(v370, v367);
												v373 = ceq_r(v371, splat(1u32 as u32));
												v374 = and_r(v367, v373);
												v375 = bic_r(v367, v373);
												v376 = any(&v374);
												if v376 {
													'b61: {
														v379 = add64(v201, splat64(372u64 as u64));
														v380 = lda_u32(v379, v374);
														sta_u32(v379, v374, splat(0u32 as u32));
														v383 = cne_r(v380, splat(0u32 as u32));
														v384 = and_r(v374, v383);
														v385 = bic_r(v374, v383);
														v386 = any(&v384);
														if v386 {
															v391 = add64(v201, splat64(368u64 as u64));
															sta_u32(v391, v384, sub_r(splat(4294967295u32 as u32), v380));
															break 'b61;
														} else {
															break 'b61;
														}
													}
													v396 = any(&v385);
													if v396 {
														sta_u32(v370, v385, splat(2u32 as u32));
														break 'b60;
													} else {
														break 'b60;
													}
												} else {
													break 'b60;
												}
											}
											'b68: {
												v389 = any(&v375);
												if v389 {
													sta_u32(v370, v375, splat(0u32 as u32));
													v403 = ceq_r(v267, R([vdupq_n_u32(0); 2]));
													v404 = and_r(v375, v403);
													v405 = any(&v404);
													if v405 {
														sta_u32(v207, v404, splat(1u32 as u32));
														v414 = orr_r(v365, v404);
														v408 = v414;
														break 'b68;
													} else {
														v408 = v365;
														break 'b68;
													}
												} else {
													v408 = v365;
													break 'b68;
												}
											}
											v409 = bic_r(v367, v408);
											v410 = bic_r(v409, v148);
											v411 = any(&v410);
											if v411 {
												'b73: {
													v417 = lda_u32(v202, v410);
													v419 = cge_r(v417, splat(1024u32 as u32));
													v420 = and_r(v410, v419);
													v421 = any(&v420);
													if v421 {
														sta_u32(v207, v420, splat(1u32 as u32));
														{ let a = l64(v220); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); let b = bits(&v420); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
														v426 = add64(v117, splat64(360u64 as u64));
														sta_u32(v426, v420, splat(((2147483648u32 | 6u32)) as u32));
														v429 = orr_r(v408, v420);
														v432 = v429;
														break 'b73;
													} else {
														v432 = v408;
														break 'b73;
													}
												}
												v433 = bic_r(v410, v432);
												v434 = bic_r(v433, v148);
												v435 = any(&v434);
												if v435 {
													v437 = lda_u32(v202, v434);
													sta_u32(v202, v434, add_r(v437, splat(1u32 as u32)));
													break 'b19;
												} else {
													break 'b19;
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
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
				if v150 {
					v443 = lda_u32(add64(v101, splat64(4u64 as u64)), v149);
					v444 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v149, v78, v443);
					v446 = lda_u32(add64(v107, splat64(8u64 as u64)), v149);
					v448 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v446));
					v449 = add_r(v448, splat(4u32 as u32));
					v451 = lda_u32(add64(v117, splat64(44u64 as u64)), v149);
					v453 = cle_r(v449, v451);
					v454 = and_r(v149, v453);
					v455 = any(&v454);
					if v455 {
						v459 = lda_u32(add64(v101, splat64(44u64 as u64)), v454);
						v460 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v454, v78, v459);
						v462 = add64(v460, cat_w(v448, R([vdupq_n_u32(0); 2])));
						v464 = lda_u32(add64(v444, splat64(352u64 as u64)), v454);
						v465 = cne_r(v464, splat(0u32 as u32));
						v466 = v465;
						v467 = and_r(v454, v466);
						v469 = lda_u32(add64(v444, splat64(356u64 as u64)), v467);
						v472 = and_r(v465, ceq_r(v469, splat(0u32 as u32)));
						v473 = bic_r(v454, v472);
						sta_u32(v462, v454, bsl_r(v473, splat(0u32 as u32), splat(1u32 as u32)));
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
		ia73fc3f8f0552b51(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v19, a0, a1, a2, v72, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_segments_items_n`, called.
pub(super) unsafe fn ia88a288e4e4efd63(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v6 = fla(cx.fp as u64 + 7424, 208);
		v7 = fla(cx.fp as u64 + 14080, 208);
		ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
		v9 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
		v12 = fla(cx.fp as u64 + 20736, 64);
		v13 = a1.wrapping_add(4u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
		v16 = fla(cx.fp as u64 + 7628, 208);
		v17 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v18 = fla(cx.fp as u64 + 22784, 64);
		v20 = splat(if ((v15 == v15)) { u32::MAX } else { 0 });
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, splat64(v15 as u64), v17);
			v25 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
	v33 = (((v13 as u64)) as *const u32).read_unaligned();
	v34 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v33);
	v35 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
	return v35;
}

/// `merge_enckeys_items_n`, called.
pub(super) unsafe fn ia89def87478bf0f2(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v90: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25164, 104);
			v102 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
			v103 = mul_r(splat(2u32 as u32), v102);
			v104 = fla(cx.fp as u64 + 25180, 104);
			v105 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
			v107 = bsl_r(v100, mul_r(v103, v105), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = i5ddcef996603c971(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `enc_word`, called.
pub(super) unsafe fn ia8b556dfbf1ab610(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v123: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v125: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v222: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v243: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v154: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v245: R<4>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v187: R<4>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v200: R<2>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v266: R<4>;
	let mut v269: R<4>;
	let mut v326: R<4>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v329: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v291: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v299: R<4>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v338: bool;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v304: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v752: u64;
	let mut v756: R<4>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v763: R<2>;
	let mut v764: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v356: R<4>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v340: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v549: R<4>;
	let mut v550: R<4>;
	let mut v552: R<2>;
	let mut v553: R<4>;
	let mut v555: R<4>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v564: R<4>;
	let mut v769: R<4>;
	let mut v770: R<4>;
	let mut v772: R<2>;
	let mut v773: R<4>;
	let mut v775: R<4>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<4>;
	let mut v793: R<4>;
	let mut v794: R<4>;
	let mut v784: R<2>;
	let mut v785: R<4>;
	let mut v786: R<4>;
	let mut v765: R<2>;
	let mut v766: R<4>;
	let mut v379: bool;
	let mut v588: bool;
	let mut v565: R<4>;
	let mut v571: R<4>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v795: bool;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v381: R<4>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v797: R<4>;
	let mut v852: R<4>;
	let mut v853: R<4>;
	let mut v855: R<2>;
	let mut v856: R<4>;
	let mut v858: R<4>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<4>;
	let mut v870: R<4>;
	let mut v871: R<4>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v597: R<4>;
	let mut v599: R<2>;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v605: R<4>;
	let mut v607: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v623: R<4>;
	let mut v628: R<4>;
	let mut v629: R<4>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: bool;
	let mut v647: R<4>;
	let mut v648: R<4>;
	let mut v650: R<2>;
	let mut v653: R<2>;
	let mut v809: R<4>;
	let mut v813: R<4>;
	let mut v814: R<4>;
	let mut v816: R<4>;
	let mut v818: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<4>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v834: R<4>;
	let mut v839: R<4>;
	let mut v840: R<4>;
	let mut v842: R<4>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v798: R<2>;
	let mut v799: R<4>;
	let mut v800: R<2>;
	let mut v872: bool;
	let mut v409: R<4>;
	let mut v410: R<2>;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v449: R<4>;
	let mut v637: R<2>;
	let mut v654: R<2>;
	let mut v656: R<4>;
	let mut v657: R<4>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v672: R<4>;
	let mut v848: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: bool;
	let mut v874: R<4>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v673: bool;
	let mut v884: R<4>;
	let mut v885: R<4>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v875: R<4>;
	let mut v876: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v539: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: bool;
	let mut v675: R<4>;
	let mut v891: bool;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v469: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v690: R<4>;
	let mut v691: R<4>;
	let mut v694: R<4>;
	let mut v696: R<4>;
	let mut v697: R<4>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v705: R<4>;
	let mut v706: R<4>;
	let mut v708: R<4>;
	let mut v711: R<4>;
	let mut v712: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<4>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v728: R<4>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v676: R<4>;
	let mut v677: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v490: bool;
	let mut v742: R<2>;
	let mut v932: R<2>;
	let mut v936: R<4>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v893: R<2>;
	let mut v895: R<4>;
	let mut v896: R<4>;
	let mut v898: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<4>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v914: R<4>;
	let mut v919: R<4>;
	let mut v920: R<4>;
	let mut v922: R<4>;
	let mut v923: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v949: R<2>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v504: R<4>;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<4>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v521: R<4>;
	let mut v526: R<4>;
	let mut v527: R<4>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v535: R<2>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 2]);
		v40 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v48 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v49 = add_r(a2, splat(0u32 as u32));
		v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(4u32 as u32));
		v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(8u32 as u32));
		v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(12u32 as u32));
		v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(16u32 as u32));
		v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(24u32 as u32));
		v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(32u32 as u32));
		v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = add_r(a2, splat(40u32 as u32));
		v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v77), 1);
		v81 = ceq_r(v52, splat(1u32 as u32));
		v82 = ceq_r(v52, splat(3u32 as u32));
		v84 = orr_r(v81, v82);
		v85 = and_r(v7, v84);
		v86 = any(&v85);
		if v86 {
			v89 = ceq_r(v56, splat(0u32 as u32));
			v90 = and_r(v85, v89);
			v91 = bic_r(v85, v90);
			v92 = any(&v91);
			if v92 {
				v102 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v103 = cat_w(v56, R([vdupq_n_u32(0); 2]));
				v105 = lo::<2, 4>(bsl_w(v91, { let w0 = l64(v102); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v106 = add64(v102, splat64(63u64 as u64));
				v108 = add64(bsl_w(v91, { let w0 = l64(v106); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v111 = lt64(v108, cat_w(v60, R([vdupq_n_u32(0); 2])));
				v112 = bic_r(v91, v111);
				v114 = bsl_r(v112, v60, (lo::<2, 4>(v108)));
				(v117, v118, v119, v120, v121, v122) = (v91, v105, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v123 = any(&v117);
						if v123 {
							v130 = clt_r(v118, v114);
							v131 = and_r(v117, v130);
							v132 = any(&v131);
							if v132 {
								'b25: {
									v135 = if94d5d99187b332c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, a0, a3, v118);
									v136 = v135;
									v138 = sub64(v136, v72);
									v139 = v82;
									v140 = and_r(v131, v139);
									v141 = any(&v140);
									if v141 {
										v144 = cat_w(v118, R([vdupq_n_u32(0); 2]));
										v147 = mul64(v144, cat_w((lo::<2, 4>(v76)), R([vdupq_n_u32(0); 2])));
										v148 = cat_w(v118, R([vdupq_n_u32(0); 2]));
										v154 = shl64(mul64(v148, sar64(v76, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v158 = bsl_w(v140, add64(v154, shr64(v147, (16u64 as u32) % 64)), v119);
										v160 = sub64(v138, v158);
										v163 = bsl_w(v140, sub64(v160, v80), v138);
										(v166, v167) = (v163, v158);
										break 'b25;
									} else {
										(v166, v167) = (v138, v119);
										break 'b25;
									}
								}
								v169 = mul64(cat_w(v118, R([vdupq_n_u32(0); 2])), v103);
								v171 = ge64(v169, add64(v102, splat64(64u64 as u64)));
								v175 = orr_r(v171, ge64(v102, add64(v169, v103)));
								v176 = and_r(v131, v175);
								v177 = bsl_w(v176, splat64(0u64 as u64), v120);
								v178 = bic_r(v131, v176);
								v180 = ge64(v169, v102);
								v181 = and_r(v178, v180);
								v182 = bic_r(v178, v180);
								v187 = bsl_w(v181, shlv64(v166, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v169, v102))), R([vdupq_n_u32(0); 2]))), splat(63))), v121);
								v192 = bsl_w(v182, shrv64(v166, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v102, v169))), R([vdupq_n_u32(0); 2]))), splat(63))), v187);
								v193 = bsl_w(v178, v192, v177);
								v195 = bsl_w(v131, orr_r(v122, v193), v122);
								v196 = bic_r(v131, v90);
								v197 = any(&v196);
								if v197 {
									v200 = bsl_r(v196, add_r(v118, splat(1u32 as u32)), v118);
									(v117, v118, v119, v120, v121, v122) = (v196, v200, v167, v193, v192, v195);
									continue 'l6;
								} else {
									v125 = v195;
									break 'b16;
								}
							} else {
								v125 = v122;
								break 'b16;
							}
						} else {
							v125 = v122;
							break 'b16;
						}
					}
					v126 = bsl_w(v91, v125, splat64(0u64 as u64));
					v127 = orr_r(v90, v91);
					(v95, v96, v97) = (v127, v125, v126);
					break 'b5;
				}
			} else {
				(v95, v96, v97) = (v90, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v95, v96, v97) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v98 = bic_r(v7, v95);
		v99 = any(&v98);
		if v99 {
			'b18: {
				v204 = ceq_r(v52, splat(2u32 as u32));
				v205 = and_r(v98, v204);
				v206 = any(&v205);
				if v206 {
					v212 = ceq_r(a4, splat(0u32 as u32));
					v213 = bic_r(v205, v212);
					v214 = bsl_r(v213, v64, v56);
					v216 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v217 = cat_w(v214, R([vdupq_n_u32(0); 2]));
					v219 = lo::<2, 4>(bsl_w(v205, { let w0 = l64(v216); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v220 = add64(v216, splat64(63u64 as u64));
					v222 = add64(bsl_w(v205, { let w0 = l64(v220); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v225 = lt64(v222, cat_w(v68, R([vdupq_n_u32(0); 2])));
					v226 = bic_r(v205, v225);
					v228 = bsl_r(v226, v68, (lo::<2, 4>(v222)));
					(v237, v238, v239, v240, v241, v242) = (v205, v219, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v96);
					'l17: loop {
						'b28: {
							v243 = any(&v237);
							if v243 {
								v251 = clt_r(v238, v228);
								v252 = and_r(v237, v251);
								v253 = any(&v252);
								if v253 {
									'b38: {
										v256 = idc66760e54c755c5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v252, a0, a3, v238);
										v257 = and_r(v252, v212);
										v258 = bic_r(v252, v212);
										v259 = any(&v257);
										if v259 {
											v262 = if94d5d99187b332c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v257, a0, a3, v256);
											v263 = v262;
											v266 = bsl_w(v257, sub64(v263, v72), v239);
											v269 = v266;
											break 'b38;
										} else {
											v269 = v239;
											break 'b38;
										}
									}
									v271 = bsl_w(v258, cat_w(v256, R([vdupq_n_u32(0); 2])), v269);
									v273 = mul64(cat_w(v238, R([vdupq_n_u32(0); 2])), v217);
									v275 = ge64(v273, add64(v216, splat64(64u64 as u64)));
									v279 = orr_r(v275, ge64(v216, add64(v273, v217)));
									v280 = and_r(v252, v279);
									v281 = bsl_w(v280, splat64(0u64 as u64), v240);
									v282 = bic_r(v252, v280);
									v284 = ge64(v273, v216);
									v285 = and_r(v282, v284);
									v286 = bic_r(v282, v284);
									v291 = bsl_w(v285, shlv64(v271, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v273, v216))), R([vdupq_n_u32(0); 2]))), splat(63))), v241);
									v296 = bsl_w(v286, shrv64(v271, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v216, v273))), R([vdupq_n_u32(0); 2]))), splat(63))), v291);
									v297 = bsl_w(v282, v296, v281);
									v299 = bsl_w(v252, orr_r(v242, v297), v242);
									v300 = bic_r(v252, v95);
									v301 = any(&v300);
									if v301 {
										v304 = bsl_r(v300, add_r(v238, splat(1u32 as u32)), v238);
										(v237, v238, v239, v240, v241, v242) = (v300, v304, v271, v297, v296, v299);
										continue 'l17;
									} else {
										v245 = v299;
										break 'b28;
									}
								} else {
									v245 = v242;
									break 'b28;
								}
							} else {
								v245 = v242;
								break 'b28;
							}
						}
						v246 = bic_r(v205, v95);
						v247 = bsl_w(v246, v245, v97);
						v248 = orr_r(v95, v246);
						(v231, v232, v233) = (v248, v245, v247);
						break 'b18;
					}
				} else {
					(v231, v232, v233) = (v95, v96, v97);
					break 'b18;
				}
			}
			v234 = bic_r(v98, v231);
			v235 = any(&v234);
			if v235 {
				'b37: {
					v308 = ceq_r(v52, splat(4u32 as u32));
					v309 = and_r(v234, v308);
					v310 = any(&v309);
					if v310 {
						'b40: {
							v314 = ceq_r(a4, splat(0u32 as u32));
							v315 = and_r(v309, v314);
							v316 = any(&v315);
							if v316 {
								v326 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v335, v336, v337) = (v315, v68, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v338 = any(&v335);
										if v338 {
											v344 = cgt_r(sub_r(v336, v337), splat(1u32 as u32));
											v345 = and_r(v335, v344);
											v346 = any(&v345);
											if v346 {
												v350 = R(core::array::from_fn(|r| vshlq_u32(add_r(v337, v336).0[r], vdupq_n_s32(-1))));
												v353 = add_r(add_r(splat(v42 as u32), mul_r(v350, splat(v44 as u32))), splat(48u32 as u32));
												v356 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v345, v353), 1);
												v358 = ge64(v326, v356);
												v359 = and_r(v345, v358);
												v360 = bic_r(v345, v358);
												v361 = bsl_r(v359, v350, v337);
												v362 = bsl_r(v360, v350, v336);
												v363 = bic_r(v345, v231);
												(v335, v336, v337) = (v363, v362, v361);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v340 = bic_r(v315, v231);
									(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v340, v337, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v232);
									'l59: loop {
										'b76: {
											v379 = any(&v366);
											if v379 {
												v386 = clt_r(v367, v68);
												v387 = and_r(v366, v386);
												v388 = any(&v387);
												if v388 {
													'b96: {
														v392 = add_r(splat(v42 as u32), mul_r(v367, splat(v44 as u32)));
														v393 = add_r(v392, splat(48u32 as u32));
														v396 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v387, v393), 1);
														v397 = add64(v326, splat64(64u64 as u64));
														v399 = ge64(v396, v397);
														v400 = and_r(v387, v399);
														v401 = orr_r(v368, v400);
														v402 = bic_r(v387, v401);
														v403 = bic_r(v402, v231);
														v404 = any(&v403);
														if v404 {
															v409 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v392), 1);
															v410 = add_r(v392, splat(8u32 as u32));
															v413 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v410), 1);
															v414 = v413;
															v415 = v409;
															v416 = sub64(v414, v415);
															v417 = { let w0 = l64(v416); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v419 = bsl_r(v403, (lo::<2, 4>(v417)), v369);
															v421 = bsl_r(v403, sub_r(splat(64u32 as u32), v419), v370);
															v422 = mul_r(v367, splat(128u32 as u32));
															v423 = sub_r(v60, v422);
															v425 = clt_r(splat(128u32 as u32), v423);
															v426 = and_r(v403, v425);
															v427 = bic_r(v403, v425);
															v429 = bsl_r(v427, v423, bsl_r(v426, splat(128u32 as u32), v371));
															v430 = bsl_r(v403, v429, v372);
															v432 = ceq_r(v421, splat(0u32 as u32));
															v433 = and_r(v403, v432);
															v434 = bic_r(v403, v401);
															v435 = bic_r(v434, v433);
															v436 = bic_r(v435, v231);
															v437 = any(&v436);
															if v437 {
																'b108: {
																	v452 = ge64(v396, v326);
																	v453 = and_r(v436, v452);
																	v454 = bic_r(v436, v452);
																	v455 = bsl_r(v453, splat(0u32 as u32), v373);
																	v456 = any(&v454);
																	if v456 {
																		v459 = sub64(v326, v396);
																		v460 = cat_w(v421, R([vdupq_n_u32(0); 2]));
																		v463 = bsl_r(v454, (lo::<2, 4>(bsl_w(v454, { let w0 = l64(v459); let w1 = l64(v460); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), v455);
																		v466 = v463;
																		break 'b108;
																	} else {
																		v466 = v455;
																		break 'b108;
																	}
																}
																v467 = add64(v326, splat64(63u64 as u64));
																v468 = sub64(v467, v396);
																v469 = cat_w(v421, R([vdupq_n_u32(0); 2]));
																v472 = add_r((lo::<2, 4>(bsl_w(v436, { let w0 = l64(v468); let w1 = l64(v469); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v474 = clt_r(v430, v472);
																v475 = and_r(v436, v474);
																v476 = bic_r(v436, v474);
																v478 = bsl_r(v476, v472, bsl_r(v475, v430, v374));
																v479 = bsl_r(v436, v478, v375);
																v481 = lt64(v467, v396);
																v482 = and_r(v436, v481);
																v483 = bsl_r(v482, splat(0u32 as u32), v479);
																(v485, v486, v487, v488, v489) = (v436, v466, v376, v377, v378);
																'l114: loop {
																	v490 = any(&v485);
																	if v490 {
																		v493 = clt_r(v486, v483);
																		v494 = and_r(v485, v493);
																		v495 = any(&v494);
																		if v495 {
																			v499 = if94d5d99187b332c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a3, add_r(v422, v486));
																			v501 = sub64(v499, v415);
																			v504 = add64(v396, mul64(cat_w(v486, R([vdupq_n_u32(0); 2])), v469));
																			v505 = ge64(v504, v397);
																			v509 = orr_r(v505, ge64(v326, add64(v504, v469)));
																			v510 = and_r(v494, v509);
																			v511 = bsl_w(v510, splat64(0u64 as u64), v487);
																			v512 = bic_r(v494, v510);
																			v514 = ge64(v504, v326);
																			v515 = and_r(v512, v514);
																			v516 = bic_r(v512, v514);
																			v521 = bsl_w(v515, shlv64(v501, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v504, v326))), R([vdupq_n_u32(0); 2]))), splat(63))), v488);
																			v526 = bsl_w(v516, shrv64(v501, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v326, v504))), R([vdupq_n_u32(0); 2]))), splat(63))), v521);
																			v527 = bsl_w(v512, v526, v511);
																			v529 = bsl_w(v494, orr_r(v489, v527), v489);
																			v530 = bic_r(v494, v231);
																			v531 = any(&v530);
																			if v531 {
																				v535 = bsl_r(v530, add_r(v486, splat(1u32 as u32)), v486);
																				(v485, v486, v487, v488, v489) = (v530, v535, v527, v526, v529);
																				continue 'l114;
																			} else {
																				(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v527, v526, v529);
																				break 'b96;
																			}
																		} else {
																			(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																			break 'b96;
																		}
																	} else {
																		(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																		break 'b96;
																	}
																}
															} else {
																(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v373, v374, v375, v376, v377, v378);
																break 'b96;
															}
														} else {
															(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v369, v370, v371, v372, v373, v374, v375, v376, v377, v378);
															break 'b96;
														}
													}
													if v404 {
														v539 = bsl_r(v403, add_r(v367, splat(1u32 as u32)), v367);
														(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v403, v539, v401, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449);
														continue 'l59;
													} else {
														v381 = v449;
														break 'b76;
													}
												} else {
													v381 = v378;
													break 'b76;
												}
											} else {
												v381 = v378;
												break 'b76;
											}
										}
										v382 = bsl_w(v340, v381, v233);
										v383 = orr_r(v231, v340);
										(v329, v330, v331) = (v383, v381, v382);
										break 'b40;
									}
								}
							} else {
								(v329, v330, v331) = (v231, v232, v233);
								break 'b40;
							}
						}
						v332 = bic_r(v309, v329);
						v333 = any(&v332);
						if v333 {
							'b61: {
								v543 = cgt_r(v56, splat(0u32 as u32));
								v544 = and_r(v332, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v550 = cat_w(v56, R([vdupq_n_u32(0); 2]));
									v552 = lo::<2, 4>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v68, R([vdupq_n_u32(0); 2])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v68, (lo::<2, 4>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v330);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 2])), v550);
												v599 = add_r(splat(v42 as u32), mul_r(v584, splat(v44 as u32)));
												v602 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v599), 1);
												v603 = v602;
												v605 = sub64(v603, v72);
												v607 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v611 = orr_r(v607, ge64(v549, add64(v597, v550)));
												v612 = and_r(v592, v611);
												v613 = bsl_w(v612, splat64(0u64 as u64), v585);
												v614 = bic_r(v592, v612);
												v616 = ge64(v597, v549);
												v617 = and_r(v614, v616);
												v618 = bic_r(v614, v616);
												v623 = bsl_w(v617, shlv64(v605, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v597, v549))), R([vdupq_n_u32(0); 2]))), splat(63))), v586);
												v628 = bsl_w(v618, shrv64(v605, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v549, v597))), R([vdupq_n_u32(0); 2]))), splat(63))), v623);
												v629 = bsl_w(v614, v628, v613);
												v631 = bsl_w(v592, orr_r(v587, v629), v587);
												v632 = bic_r(v592, v329);
												v633 = any(&v632);
												if v633 {
													v637 = bsl_r(v632, add_r(v584, splat(1u32 as u32)), v584);
													(v583, v584, v585, v586, v587) = (v632, v637, v629, v628, v631);
													continue 'l60;
												} else {
													v564 = v631;
													break 'b61;
												}
											} else {
												v564 = v587;
												break 'b61;
											}
										} else {
											v564 = v587;
											break 'b61;
										}
									}
								} else {
									v564 = v330;
									break 'b61;
								}
							}
							v565 = cat_w(v68, R([vdupq_n_u32(0); 2]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v56, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v332, v576);
							v578 = bsl_w(v577, v564, v331);
							v579 = orr_r(v329, v577);
							v580 = bic_r(v332, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v641 = lt64(v571, v573);
									v642 = and_r(v580, v641);
									v643 = bic_r(v580, v641);
									v644 = any(&v642);
									if v644 {
										v647 = sub64(v573, v571);
										v648 = cat_w(v64, R([vdupq_n_u32(0); 2]));
										v650 = lo::<2, 4>(bsl_w(v642, { let w0 = l64(v647); let w1 = l64(v648); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v653 = v650;
										break 'b89;
									} else {
										v653 = splat(v16 as u32);
										break 'b89;
									}
								}
								v654 = bsl_r(v643, splat(0u32 as u32), v653);
								v656 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v657 = cat_w(v64, R([vdupq_n_u32(0); 2]));
								v660 = add_r((lo::<2, 4>(bsl_w(v580, { let w0 = l64(v656); let w1 = l64(v657); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v662 = clt_r(v68, v660);
								v663 = bic_r(v580, v662);
								v664 = bsl_r(v663, v660, v68);
								(v666, v667, v668, v669, v670, v671, v672) = (v580, v654, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v673 = any(&v666);
										if v673 {
											v680 = clt_r(v667, v664);
											v681 = and_r(v666, v680);
											v682 = any(&v681);
											if v682 {
												v686 = add_r(splat(v42 as u32), mul_r(v667, splat(v44 as u32)));
												v687 = add_r(v686, splat(8u32 as u32));
												v690 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v687), 1);
												v691 = v690;
												v694 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v686), 1);
												v696 = sub64(v691, v694);
												v697 = { let w0 = l64(v696); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v699 = bsl_r(v681, (lo::<2, 4>(v697)), v668);
												v701 = bsl_r(v681, sub_r(splat(64u32 as u32), v699), v669);
												v702 = add_r(v686, splat(48u32 as u32));
												v705 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v702), 1);
												v706 = shl64(v705, (7u64 as u32) % 64);
												v708 = orr_r(v706, cat_w(v701, R([vdupq_n_u32(0); 2])));
												v711 = add64(v571, mul64(cat_w(v667, R([vdupq_n_u32(0); 2])), v657));
												v712 = ge64(v711, v574);
												v716 = orr_r(v712, ge64(v573, add64(v711, v657)));
												v717 = and_r(v681, v716);
												v718 = bsl_w(v717, splat64(0u64 as u64), v670);
												v719 = bic_r(v681, v717);
												v721 = ge64(v711, v573);
												v722 = and_r(v719, v721);
												v723 = bic_r(v719, v721);
												v728 = bsl_w(v722, shlv64(v708, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v711, v573))), R([vdupq_n_u32(0); 2]))), splat(63))), v671);
												v733 = bsl_w(v723, shrv64(v708, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v573, v711))), R([vdupq_n_u32(0); 2]))), splat(63))), v728);
												v734 = bsl_w(v719, v733, v718);
												v736 = bsl_w(v681, orr_r(v672, v734), v672);
												v737 = bic_r(v681, v579);
												v738 = any(&v737);
												if v738 {
													v742 = bsl_r(v737, add_r(v667, splat(1u32 as u32)), v667);
													(v666, v667, v668, v669, v670, v671, v672) = (v737, v742, v699, v701, v734, v733, v736);
													continue 'l97;
												} else {
													v675 = v736;
													break 'b111;
												}
											} else {
												v675 = v672;
												break 'b111;
											}
										} else {
											v675 = v672;
											break 'b111;
										}
									}
									v676 = bsl_w(v580, v675, v578);
									v677 = orr_r(v579, v580);
									(v319, v320, v321) = (v677, v675, v676);
									break 'b37;
								}
							} else {
								(v319, v320, v321) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v319, v320, v321) = (v329, v330, v331);
							break 'b37;
						}
					} else {
						(v319, v320, v321) = (v231, v232, v233);
						break 'b37;
					}
				}
				v322 = bic_r(v234, v319);
				v323 = any(&v322);
				if v323 {
					'b58: {
						v746 = ceq_r(v52, splat(5u32 as u32));
						v747 = and_r(v322, v746);
						v748 = any(&v747);
						if v748 {
							'b63: {
								v752 = v40.wrapping_add(((v46 as u64)));
								v756 = add64(splat64(v752 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v48 as u32)), R([vdupq_n_u32(0); 2])));
								v758 = ceq_r(a4, splat(1u32 as u32));
								v759 = and_r(v747, v758);
								v760 = any(&v759);
								if v760 {
									v769 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v770 = cat_w(v56, R([vdupq_n_u32(0); 2]));
									v772 = lo::<2, 4>(bsl_w(v759, { let w0 = l64(v769); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v773 = add64(v769, splat64(63u64 as u64));
									v775 = add64(bsl_w(v759, { let w0 = l64(v773); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v778 = lt64(v775, cat_w(v68, R([vdupq_n_u32(0); 2])));
									v779 = bic_r(v759, v778);
									v781 = bsl_r(v779, v68, (lo::<2, 4>(v775)));
									(v790, v791, v792, v793, v794) = (v759, v772, splat64(v25 as u64), splat64(v25 as u64), v320);
									'l62: loop {
										'b83: {
											v795 = any(&v790);
											if v795 {
												v803 = clt_r(v791, v781);
												v804 = and_r(v790, v803);
												v805 = any(&v804);
												if v805 {
													v809 = mul64(cat_w(v791, R([vdupq_n_u32(0); 2])), v770);
													v813 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v791), R([vdupq_n_u32(0); 2]))), v804);
													v814 = v813;
													v816 = sub64(v814, v72);
													v818 = ge64(v809, add64(v769, splat64(64u64 as u64)));
													v822 = orr_r(v818, ge64(v769, add64(v809, v770)));
													v823 = and_r(v804, v822);
													v824 = bsl_w(v823, splat64(0u64 as u64), v792);
													v825 = bic_r(v804, v823);
													v827 = ge64(v809, v769);
													v828 = and_r(v825, v827);
													v829 = bic_r(v825, v827);
													v834 = bsl_w(v828, shlv64(v816, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v809, v769))), R([vdupq_n_u32(0); 2]))), splat(63))), v793);
													v839 = bsl_w(v829, shrv64(v816, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v769, v809))), R([vdupq_n_u32(0); 2]))), splat(63))), v834);
													v840 = bsl_w(v825, v839, v824);
													v842 = bsl_w(v804, orr_r(v794, v840), v794);
													v843 = bic_r(v804, v319);
													v844 = any(&v843);
													if v844 {
														v848 = bsl_r(v843, add_r(v791, splat(1u32 as u32)), v791);
														(v790, v791, v792, v793, v794) = (v843, v848, v840, v839, v842);
														continue 'l62;
													} else {
														v797 = v842;
														break 'b83;
													}
												} else {
													v797 = v794;
													break 'b83;
												}
											} else {
												v797 = v794;
												break 'b83;
											}
										}
										v798 = bic_r(v759, v319);
										v799 = bsl_w(v798, v797, v321);
										v800 = orr_r(v319, v798);
										(v784, v785, v786) = (v800, v797, v799);
										break 'b63;
									}
								} else {
									(v784, v785, v786) = (v319, v320, v321);
									break 'b63;
								}
							}
							v787 = bic_r(v747, v784);
							v788 = any(&v787);
							if v788 {
								v852 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v853 = cat_w(v64, R([vdupq_n_u32(0); 2]));
								v855 = lo::<2, 4>(bsl_w(v787, { let w0 = l64(v852); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v856 = add64(v852, splat64(63u64 as u64));
								v858 = add64(bsl_w(v787, { let w0 = l64(v856); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v861 = lt64(v858, cat_w(v60, R([vdupq_n_u32(0); 2])));
								v862 = bic_r(v787, v861);
								v864 = bsl_r(v862, v60, (lo::<2, 4>(v858)));
								(v867, v868, v869, v870, v871) = (v787, v855, splat64(v25 as u64), splat64(v25 as u64), v785);
								'l84: loop {
									'b100: {
										v872 = any(&v867);
										if v872 {
											v879 = clt_r(v868, v864);
											v880 = and_r(v867, v879);
											v881 = any(&v880);
											if v881 {
												v884 = if94d5d99187b332c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v880, a0, a3, v868);
												v885 = v884;
												(v888, v889, v890) = (v880, splat(0u32 as u32), v68);
												'l107: loop {
													'b119: {
														v891 = any(&v888);
														if v891 {
															v926 = clt_r(v889, v890);
															v927 = and_r(v888, v926);
															v928 = any(&v927);
															if v928 {
																v932 = R(core::array::from_fn(|r| vshlq_u32(add_r(v889, v890).0[r], vdupq_n_s32(-1))));
																v936 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v932), R([vdupq_n_u32(0); 2]))), v927);
																v939 = lt64s(v936, v885);
																v940 = and_r(v927, v939);
																v941 = bic_r(v927, v939);
																v943 = bsl_r(v940, add_r(v932, splat(1u32 as u32)), v889);
																v944 = bsl_r(v941, v932, v890);
																v945 = bic_r(v927, v784);
																(v888, v889, v890) = (v945, v943, v944);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v893 = bic_r(v880, v784);
													v895 = mul64(cat_w(v868, R([vdupq_n_u32(0); 2])), v853);
													v896 = cat_w(v889, R([vdupq_n_u32(0); 2]));
													v898 = ge64(v895, add64(v852, splat64(64u64 as u64)));
													v902 = orr_r(v898, ge64(v852, add64(v895, v853)));
													v903 = and_r(v893, v902);
													v904 = bsl_w(v903, splat64(0u64 as u64), v869);
													v905 = bic_r(v893, v903);
													v907 = ge64(v895, v852);
													v908 = and_r(v905, v907);
													v909 = bic_r(v905, v907);
													v914 = bsl_w(v908, shlv64(v896, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v895, v852))), R([vdupq_n_u32(0); 2]))), splat(63))), v870);
													v919 = bsl_w(v909, shrv64(v896, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v852, v895))), R([vdupq_n_u32(0); 2]))), splat(63))), v914);
													v920 = bsl_w(v905, v919, v904);
													v922 = bsl_w(v893, orr_r(v871, v920), v871);
													v923 = any(&v893);
													if v923 {
														v949 = bsl_r(v893, add_r(v868, splat(1u32 as u32)), v868);
														(v867, v868, v869, v870, v871) = (v893, v949, v920, v919, v922);
														continue 'l84;
													} else {
														v874 = v922;
														break 'b100;
													}
												}
											} else {
												v874 = v871;
												break 'b100;
											}
										} else {
											v874 = v871;
											break 'b100;
										}
									}
									v875 = bsl_w(v787, v874, v786);
									v876 = orr_r(v784, v787);
									(v763, v764) = (v876, v875);
									break 'b58;
								}
							} else {
								(v763, v764) = (v784, v786);
								break 'b58;
							}
						} else {
							(v763, v764) = (v319, v321);
							break 'b58;
						}
					}
					v765 = bic_r(v322, v763);
					v766 = bsl_w(v765, splat64(0u64 as u64), v764);
					v209 = v766;
					break 'b13;
				} else {
					v209 = v321;
					break 'b13;
				}
			} else {
				v209 = v233;
				break 'b13;
			}
		} else {
			v209 = v97;
			break 'b13;
		}
	}
	return v209;
}

/// `merge_xpasses`'s chunk of every lane.
pub(super) unsafe fn ia8bd93ea7a4fc1b5(cx: Cx) {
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
	ie9f25f3841930f33(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_wave`, called.
#[inline]
pub(super) unsafe fn ia8d5a36cddb32a8e(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v12: u32;
	let mut v16: u32;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v12 = (((a0.wrapping_add(((v7.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(((v12.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	return v16;
}

/// `consolidate_count_items_n`, called.
pub(super) unsafe fn ia8f362fea1aad9f3(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v59: u32;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, true);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = fla(cx.fp as u64 + 20748, 64);
			v62 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
			v26 = v62;
			break 'b5;
		} else {
			v24 = i181cb21cc5920f59(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `k0_pass_count_items_n`, called.
pub(super) unsafe fn ia92ff3d22bed9edc(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: u64;
	let mut v28: R<4>;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v41: u32;
	'b3: {
		v4 = k;
		v12 = (l64(a0)[first(&v4)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = (l64(a3)[first(&v4)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v24 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v25 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(v24 as u32));
			v26 = (((a2 as u64)) as *const u64).read_unaligned();
			v28 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, splat(((v26 as u32)) as u32));
			v30 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v31 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(v30 as u32));
			v33 = lda_u64(add64(v28, splat64(328u64 as u64)), v4);
			v39 = lda_u32(add64(v25, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), (lo::<2, 4>(v33)))), R([vdupq_n_u32(0); 2]))), v4);
			v43 = v39;
			break 'b3;
		} else {
			v41 = i1f45d03f4a007f21(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12, a1, a2, v16, a4, a5);
			v43 = splat(v41 as u32);
			break 'b3;
		}
	}
	return v43;
}

/// `layer_of`, called.
pub(super) unsafe fn ia986bba64b979f88(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v30 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla(cx.fp as u64 + 6216, 80);
		v32 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words2(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 6196, 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words2(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla(cx.fp as u64 + 6188, 80);
			v67 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v68 = i5c89057480834200(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words2(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla(cx.fp as u64 + 6192, 80);
			v71 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words2(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla(cx.fp as u64 + 6200, 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words2(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla(cx.fp as u64 + 6204, 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words2(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla(cx.fp as u64 + 6168, 80);
			{ let i = words2(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla(cx.fp as u64 + 6176, 80);
			{ let i = words2(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 6184, 80);
			{ let i = words2(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla(cx.fp as u64 + 8704, 80);
			cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words2(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla(cx.fp as u64 + 6144, 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6152, 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla(cx.fp as u64 + 6160, 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla(cx.fp as u64 + 6188, 80);
		v126 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla(cx.fp as u64 + 6184, 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla(cx.fp as u64 + 6176, 80);
		v135 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words2(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla(cx.fp as u64 + 6192, 80);
		v152 = i6336cf74805ee103(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words2(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla(cx.fp as u64 + 6196, 80);
		v155 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words2(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6200, 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words2(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 6204, 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_pick_items_n`, called.
pub(super) unsafe fn ia9917a057190341f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

