//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35012fde81601bfe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i349c7f34c37987b1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i4693bfbd8ec471e5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3501f1f282800da8(cx: Cx) {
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
	if51eea4515f76cf4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35540c6e7cbacaa2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 55296);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, true);
				v110 = fla(cx.fp as u64 + 57856, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v95, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, splat(v115 as u32));
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v120 = (l64(v116)[first(&v95)] as u64);
				v122 = eq64(v116, splat64(v120 as u64));
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v116, v118);
					v128 = fla(cx.fp as u64 + 41472, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v120, v118);
					v132 = fla(cx.fp as u64 + 41472, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v95, 64);
			v136 = (((v114 as u64)) as *const u32).read_unaligned();
			v137 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, splat(v136 as u32));
			v138 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
			v139 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
			v140 = fla(cx.fp as u64 + 33296, 64);
			v141 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
			v142 = fla(cx.fp as u64 + 33300, 64);
			v143 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
			v144 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
			v145 = (((cx.fp as u64 + 33296).wrapping_add(first(&v95) as u64 * 64)) as *const u32).read_unaligned();
			i7a08215377f4aaf5(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v138, 12u32, v139, v145, v143, v144, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3561d1841f19c551(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: R<2>;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: R<2>;
	let mut v336: u32;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v376: R<1>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: R<2>;
	let mut v410: u32;
	let mut v411: R<2>;
	let mut v413: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 37376);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v132 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v131 as u32));
					v134 = lda_u32(add64(v132, splat64(320u64 as u64)), v111);
					v135 = add_r(splat(320u32 as u32), v134);
					v137 = lda_u32(add64(v132, splat64(616u64 as u64)), v111);
					v139 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v135, v137).0[r], vdupq_n_s32(-2))));
					v142 = v139;
					break 'b13;
				} else {
					v142 = splat(0u32 as u32);
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, v142);
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, splat(v149 as u32));
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, splat(v151 as u32));
					v154 = lda_u32(add64(v152, splat64(616u64 as u64)), v145);
					sta_u32(add64(v150, cat_w(add_r(v154, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 1]))), v145, splat(0u32 as u32));
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v168 as u32));
					v171 = lda_u32(add64(v169, splat64(320u64 as u64)), v111);
					v172 = add_r(splat(320u32 as u32), v171);
					v174 = lda_u32(add64(v169, splat64(616u64 as u64)), v111);
					v176 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v172, v174).0[r], vdupq_n_s32(-2))));
					v179 = v176;
					break 'b19;
				} else {
					v179 = splat(0u32 as u32);
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, v179);
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, splat(v186 as u32));
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, splat(v188 as u32));
					v191 = lda_u32(add64(v189, splat64(616u64 as u64)), v182);
					sta_u32(add64(v187, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 1]))), v182, splat(0u32 as u32));
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v205 as u32));
					v208 = lda_u32(add64(v206, splat64(320u64 as u64)), v111);
					v209 = add_r(splat(320u32 as u32), v208);
					v211 = lda_u32(add64(v206, splat64(616u64 as u64)), v111);
					v213 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v209, v211).0[r], vdupq_n_s32(-2))));
					v216 = v213;
					break 'b25;
				} else {
					v216 = splat(0u32 as u32);
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, v216);
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, splat(v223 as u32));
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, splat(v225 as u32));
					v228 = lda_u32(add64(v226, splat64(616u64 as u64)), v219);
					sta_u32(add64(v224, cat_w(add_r(v228, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 1]))), v219, splat(0u32 as u32));
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v242 as u32));
					v245 = lda_u32(add64(v243, splat64(320u64 as u64)), v111);
					v246 = add_r(splat(320u32 as u32), v245);
					v248 = lda_u32(add64(v243, splat64(616u64 as u64)), v111);
					v250 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v246, v248).0[r], vdupq_n_s32(-2))));
					v253 = v250;
					break 'b31;
				} else {
					v253 = splat(0u32 as u32);
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, v253);
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, splat(v260 as u32));
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, splat(v262 as u32));
					v265 = lda_u32(add64(v263, splat64(616u64 as u64)), v256);
					sta_u32(add64(v261, cat_w(add_r(v265, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 1]))), v256, splat(0u32 as u32));
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v279 as u32));
					v282 = lda_u32(add64(v280, splat64(320u64 as u64)), v111);
					v283 = add_r(splat(320u32 as u32), v282);
					v285 = lda_u32(add64(v280, splat64(616u64 as u64)), v111);
					v287 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v283, v285).0[r], vdupq_n_s32(-2))));
					v290 = v287;
					break 'b37;
				} else {
					v290 = splat(0u32 as u32);
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, v290);
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, splat(v297 as u32));
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, splat(v299 as u32));
					v302 = lda_u32(add64(v300, splat64(616u64 as u64)), v293);
					sta_u32(add64(v298, cat_w(add_r(v302, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 1]))), v293, splat(0u32 as u32));
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v316 as u32));
					v319 = lda_u32(add64(v317, splat64(320u64 as u64)), v111);
					v320 = add_r(splat(320u32 as u32), v319);
					v322 = lda_u32(add64(v317, splat64(616u64 as u64)), v111);
					v324 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v320, v322).0[r], vdupq_n_s32(-2))));
					v327 = v324;
					break 'b43;
				} else {
					v327 = splat(0u32 as u32);
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, v327);
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, splat(v334 as u32));
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, splat(v336 as u32));
					v339 = lda_u32(add64(v337, splat64(616u64 as u64)), v330);
					sta_u32(add64(v335, cat_w(add_r(v339, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 1]))), v330, splat(0u32 as u32));
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v353 as u32));
					v356 = lda_u32(add64(v354, splat64(320u64 as u64)), v111);
					v357 = add_r(splat(320u32 as u32), v356);
					v359 = lda_u32(add64(v354, splat64(616u64 as u64)), v111);
					v361 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v357, v359).0[r], vdupq_n_s32(-2))));
					v364 = v361;
					break 'b49;
				} else {
					v364 = splat(0u32 as u32);
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, v364);
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, splat(v371 as u32));
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, splat(v373 as u32));
					v376 = lda_u32(add64(v374, splat64(616u64 as u64)), v367);
					sta_u32(add64(v372, cat_w(add_r(v376, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 1]))), v367, splat(0u32 as u32));
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, splat(v390 as u32));
					v393 = lda_u32(add64(v391, splat64(320u64 as u64)), v111);
					v394 = add_r(splat(320u32 as u32), v393);
					v396 = lda_u32(add64(v391, splat64(616u64 as u64)), v111);
					v398 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v394, v396).0[r], vdupq_n_s32(-2))));
					v401 = v398;
					break 'b55;
				} else {
					v401 = splat(0u32 as u32);
					break 'b55;
				}
			}
			v403 = clt_r(v92, v401);
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, splat(v408 as u32));
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, splat(v410 as u32));
				v413 = lda_u32(add64(v411, splat64(616u64 as u64)), v404);
				sta_u32(add64(v409, cat_w(add_r(v413, mul_r(splat(4u32 as u32), v92)), R([vdupq_n_u32(0); 1]))), v404, splat(0u32 as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35908e5fd9f15d67(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v1: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u32;
	v1 = k;
	v12 = fla(cx.fp as u64 + 12544, 24);
	v13 = fla(cx.fp as u64 + 13312, 24);
	ic98096a45308656e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
	v15 = fla(cx.fp as u64 + 19456, 24);
	cpy(at((cx.fp as u64 + 13312), iota(0), 24), at((cx.fp as u64 + 19456), iota(0), 24), &v1, 24);
	cpy(at((cx.fp as u64 + 12544), iota(0), 24), at((cx.fp as u64 + 13312), iota(0), 24), &v1, 24);
	v18 = fla(cx.fp as u64 + 14080, 48);
	zro(at((cx.fp as u64 + 14080), iota(0), 48), &v1, 48);
	v20 = ld_u32(((cx.fp as u64 + 12544)) as *const u8, iota(0), 24);
	v21 = i6d148941a3fec92c(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v20);
	{ let i = words1(iota(0)); stj_u64(v1, v21, |j| (((cx.fp as u64 + 14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 14088, 48);
	v24 = fla(cx.fp as u64 + 12548, 24);
	v25 = ld_u32(((cx.fp as u64 + 12548)) as *const u8, iota(0), 24);
	v26 = i1edfc97f64cb7746(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v25);
	v27 = ld_u32(((cx.fp as u64 + 12544)) as *const u8, iota(0), 24);
	v28 = i1edfc97f64cb7746(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v27);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v26, v28), |j| (((cx.fp as u64 + 14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 14096, 48);
	v33 = fla(cx.fp as u64 + 12556, 24);
	v34 = ld_u32(((cx.fp as u64 + 12556)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v34, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 14104, 48);
	v38 = fla(cx.fp as u64 + 12560, 24);
	v39 = ld_u32(((cx.fp as u64 + 12560)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v39, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v42 = fla(cx.fp as u64 + 14112, 48);
	v43 = fla(cx.fp as u64 + 12552, 24);
	v44 = ld_u32(((cx.fp as u64 + 12552)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v44, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 14120, 48);
	v48 = fla(cx.fp as u64 + 12564, 24);
	v49 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v49, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v53 = 0u32;
	'l1: loop {
		v55 = (((a3.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v56 = (v55 as u32);
		v58 = ((v53 as u64)).wrapping_mul(8u64);
		v60 = ld_u64(((cx.fp as u64 + 14080).wrapping_add((v58 as u64))) as *const u8, iota(0), 48);
		v61 = v56.wrapping_add(40u32);
		v63 = i0d8180343098f7c9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, splat64(a3 as u64), splat(v61 as u32), a4, v53, v60);
		v64 = any(&v1);
		if v64 {
			v66 = v53.wrapping_add(1u32);
			if v64 {
				if ((v66 < 6u32)) {
					v53 = v66;
					continue 'l1;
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

/// `k0_nodes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35a79b4a828a0cf7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v23: u64;
	let mut v27: R<1>;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, splat(((v15 as u32)) as u32));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = lda_u32(add64(add64(v17, splat64(((v23 as u64)) as u64)), splat64(24u64 as u64)), v1);
	return v27;
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35eabcd1d22924c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35fad5d4964fbac0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v12: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	v1 = k;
	v9 = 0u32;
	v12 = R([vdupq_n_u32(0); 1]);
	v18 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = v18.wrapping_add(8u32.wrapping_mul(a3));
	v21 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, splat(v20 as u32), splat(0u32 as u32), 4u32);
	v22 = lo::<1, 2>(v21);
	v23 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, splat(v20 as u32), splat(4u32 as u32), 4u32);
	v24 = lo::<1, 2>(v23);
	v26 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
	v27 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26, 4u32);
	v28 = lo::<1, 2>(v27);
	v30 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, add_r(v26, splat(4u32 as u32)), 4u32);
	v31 = lo::<1, 2>(v30);
	(v33, v34, v35) = (v1, v28, v31);
	'l1: loop {
		'b6: {
			v36 = any(&v33);
			if v36 {
				v44 = clt_r(v34, v35);
				v45 = and_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v50 = R(core::array::from_fn(|r| vshlq_u32(add_r(v34, v35).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
					v52 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v45, splat64(a0 as u64), v24, mul_r(splat(8u32 as u32), v50), 4u32);
					v55 = clt_r((lo::<1, 2>(v52)), a4);
					v56 = and_r(v45, v55);
					v57 = bic_r(v45, v55);
					v59 = bsl_r(v56, add_r(v50, splat(1u32 as u32)), v34);
					v60 = bsl_r(v57, v50, v35);
					(v33, v34, v35) = (v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v38 = clt_r(v34, v31);
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v64 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v40, a0, v24, mul_r(splat(8u32 as u32), v34), 4u32);
				v67 = bsl_r(v40, ceq_r((lo::<1, 2>(v64)), a4), v38);
				v70 = v67;
				break 'b9;
			} else {
				v70 = v38;
				break 'b9;
			}
		}
		'b12: {
			v71 = v70;
			v72 = and_r(v1, v71);
			v73 = any(&v72);
			if v73 {
				v77 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v72, a0, v24, add_r(mul_r(splat(8u32 as u32), v34), splat(4u32 as u32)), 4u32);
				v78 = lo::<1, 2>(v77);
				(v81, v82) = (v72, v78);
				break 'b12;
			} else {
				(v81, v82) = (v12, splat(v9 as u32));
				break 'b12;
			}
		}
		v83 = bic_r(v1, v81);
		return bsl_r(v83, splat(0u32 as u32), v82);
	}
}

/// `wv_mode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35ff41fe80819f8d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v164: u32;
	let mut v167: R<2>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = (((a1.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = if6a37cb3f02866cb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = if6a37cb3f02866cb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, splat64(((v33 as i64)) as u64)));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = if6a37cb3f02866cb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, splat64(((v33 as i64)) as u64)));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					'b22: {
						v159 = bic_r(v115, v157);
						if ((v33 == 0u32)) {
							v164 = 0u32;
							break 'b22;
						} else {
							v164 = 3u32;
							break 'b22;
						}
					}
					v167 = bsl_w(v159, splat64((((v164 as u64)).wrapping_shl(32u64 as u32)) as u64), v158);
					v69 = v167;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3609aa75583d7eaa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v71: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v106: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: u64;
	let mut v244: u32;
	let mut v246: R<2>;
	let mut v249: u64;
	let mut v250: u32;
	let mut v252: u64;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: u32;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v285: R<1>;
	let mut v289: R<1>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v302: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v339: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v487: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v383: u32;
	let mut v384: R<1>;
	let mut v389: R<1>;
	let mut v390: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v352: u32;
	let mut v353: R<2>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v399: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v360: R<1>;
	let mut v363: R<2>;
	let mut v407: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v518: R<1>;
	let mut v519: R<2>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v550: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v556: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v373: R<2>;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v560: R<1>;
	let mut v566: R<1>;
	let mut v572: R<1>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v578: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v431: u32;
	let mut v432: R<2>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v409: R<1>;
	let mut v411: u32;
	let mut v413: R<2>;
	let mut v418: R<2>;
	let mut v419: i32;
	let mut v423: R<1>;
	let mut v448: bool;
	let mut v444: R<1>;
	let mut v585: R<2>;
	let mut v617: R<1>;
	let mut v618: R<2>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v439: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v601: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<1>;
	let mut v623: bool;
	let mut v468: u32;
	let mut v469: R<2>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v450: R<1>;
	let mut v453: R<2>;
	let mut v611: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v476: R<1>;
	let mut v635: u32;
	let mut v636: R<2>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v643: R<1>;
	let mut v646: u32;
	let mut v647: u32;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v661: R<1>;
	let mut v667: R<1>;
	let mut v669: R<2>;
	let mut v674: R<2>;
	let mut v675: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v681: R<1>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v698: R<1>;
	let mut v699: R<2>;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v703: R<1>;
	v13 = k;
	v43 = 0u32;
	v71 = (l64(a3)[first(&v13)] as u64);
	v73 = eq64(a3, splat64(v71 as u64));
	v74 = bic_r(v13, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (cx.fp as u64 + 7936);
		v78 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v80 = (cx.fp as u64 + 49664);
		{ let f = [(v80 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v78 as u64) as *mut u8, 176); }
		{ let f = [(v78 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
		v83 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
		v85 = ceq_r(v83, splat(4294967295u32 as u32));
		v86 = and_r(v13, v85);
		v87 = bic_r(v13, v86);
		v88 = any(&v87);
		if v88 {
			'b7: {
				v92 = (words1(v83)[first(&v87)] as u32);
				v93 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v87, a5, a3, v92);
				v95 = lda_u32(add64(a3, splat64(12u64 as u64)), v87);
				v100 = bsl_w(v87, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v83, v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v102 = lda_u32(add64(a3, splat64(16u64 as u64)), v87);
				v106 = bsl_w(v87, add64(splat64(a2 as u64), cat_w(mul_r(v83, v102), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v112 = mul64(cat_w(mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v114 = bsl_w(v87, add64(splat64(a4 as u64), v112), splat64(a4 as u64));
				v116 = bsl_w(v87, add64(splat64(a5 as u64), v112), splat64(a5 as u64));
				v119 = add_r(mul_r(sub_r(splat(a27 as u32), v93), splat(8u32 as u32)), a28);
				v120 = lda_u32(a3, v87);
				v125 = lda_u32(add64(v114, mul64(cat_w(add_r(splat(0u32 as u32), v120), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v87);
				v126 = cge_r(v119, v125);
				v127 = v126;
				v128 = bic_r(v87, v127);
				v129 = any(&v128);
				if v129 {
					v133 = lda_u32(add64(v116, splat64(360u64 as u64)), v128);
					v134 = cne_r(v133, splat(0u32 as u32));
					v135 = v134;
					v136 = bic_r(v128, v135);
					v138 = lda_u32(add64(v116, splat64(364u64 as u64)), v136);
					v141 = bsl_r(v128, orr_r(v134, cne_r(v138, splat(0u32 as u32))), v126);
					v144 = v141;
					break 'b7;
				} else {
					v144 = v126;
					break 'b7;
				}
			}
			v145 = v144;
			v146 = and_r(v87, v145);
			v147 = orr_r(v86, v146);
			v148 = bic_r(v87, v147);
			v149 = any(&v148);
			if v149 {
				v152 = lda_u32(add64(v100, splat64(0u64 as u64)), v148);
				v153 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v152);
				v155 = lda_u32(add64(v100, splat64(8u64 as u64)), v148);
				v156 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v155);
				v158 = lda_u32(add64(v100, splat64(12u64 as u64)), v148);
				v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v158);
				v161 = lda_u32(add64(v100, splat64(52u64 as u64)), v148);
				v162 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v161);
				v164 = lda_u32(add64(v100, splat64(4u64 as u64)), v148);
				v165 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v164);
				v167 = lda_u32(add64(v100, splat64(16u64 as u64)), v148);
				v168 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v167);
				v169 = add64(v165, splat64(324u64 as u64));
				v170 = lda_u32(v169, v148);
				v177 = lda_u32(add64(v165, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v170, v119), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v148);
				v180 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v181 = and_r(v148, v180);
				v182 = orr_r(v147, v181);
				v183 = bic_r(v148, v182);
				v184 = any(&v183);
				if v184 {
					v187 = lda_u32(v106, v183);
					v189 = lda_u32(add64(v106, splat64(12u64 as u64)), v183);
					v190 = (words1(v187)[first(&v183)] as u32);
					v191 = i6a67fd23d2f14696(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v183, v153, v162, v165, v119, v190);
					v192 = (words1(v189)[first(&v183)] as u32);
					v193 = ib7a3dd19b60b1911(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v183, v153, v162, v165, v119, v190, v192);
					v194 = cne_r(v193, splat(4294967295u32 as u32));
					v196 = and_r(v194, cne_r(v193, splat(4294967294u32 as u32)));
					v198 = and_r(v196, cne_r(v193, splat(4294967293u32 as u32)));
					v202 = ceq_r(and_r(v198, cne_r(v193, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v203 = and_r(v183, v202);
					v204 = orr_r(v182, v203);
					v205 = bic_r(v183, v204);
					v206 = any(&v205);
					if v206 {
						'b16: {
							v209 = lda_u32(v169, v205);
							v216 = lda_u32(add64(v165, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v209, v119), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v205);
							v217 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v153, v216, v187);
							v218 = and_r(v177, splat(268435455u32 as u32));
							v222 = lda_u32(add64(v153, cat_w(add_r(v217, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v205);
							v223 = fla(cx.fp as u64 + 23552, 48);
							v224 = add64(v100, splat64(56u64 as u64));
							v225 = lda_u32(v224, v205);
							v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v77, v225);
							v227 = add64(v100, splat64(60u64 as u64));
							v228 = lda_u32(v227, v205);
							v229 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v77, v228);
							v230 = fla(cx.fp as u64 + 25088, 48);
							v231 = (l64(v226)[first(&v205)] as u64);
							v233 = eq64(v226, splat64(v231 as u64));
							v234 = bic_r(v205, v233);
							v235 = (l64(v229)[first(&v205)] as u64);
							v237 = eq64(v229, splat64(v235 as u64));
							v238 = bic_r(v205, v237);
							v239 = orr_r(v234, v238);
							v240 = any(&v239);
							if v240 {
								v243 = (l64(v100)[first(&v205)] as u64);
								v244 = (words1(v189)[first(&v205)] as u32);
								i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v243, v226, v229, 5u32, v244, 2u32);
								v246 = fla(cx.fp as u64 + 35840, 48);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v205, 48);
								break 'b16;
							} else {
								v249 = (l64(v100)[first(&v205)] as u64);
								v250 = (words1(v189)[first(&v205)] as u32);
								ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v249, v231, v235, 5u32, v250, 2u32);
								v252 = (cx.fp as u64 + 35840);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v252 as u64); 8], &v205, 48);
								break 'b16;
							}
						}
						'b21: {
							cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v205, 48);
							v257 = add_r(mul_r(v189, splat(8u32 as u32)), v193);
							v259 = lda_u32(add64(v162, splat64(324u64 as u64)), v205);
							v265 = lda_u32(add64(v162, cat_w(add_r(add_r(v259, mul_r(splat(128u32 as u32), v257)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v205);
							v266 = cne_r(v265, splat(0u32 as u32));
							v267 = (words1(v187)[first(&v205)] as u32);
							v268 = i0ba82dfc0a0b17f6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v153, v162, v165, v119, v267);
							v270 = cne_r(v268, splat(4294967295u32 as u32));
							v271 = and_r(v205, v270);
							v272 = any(&v271);
							if v272 {
								v274 = (words1(v187)[first(&v271)] as u32);
								v275 = (words1(v189)[first(&v271)] as u32);
								v276 = i70ba6948b68e3311(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v271, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v168, v119, v274, v275);
								v278 = ceq_r(v276, splat(4294967295u32 as u32));
								v279 = and_r(v271, v278);
								v280 = orr_r(v204, v279);
								v281 = bic_r(v271, v280);
								v282 = any(&v281);
								if v282 {
									'b27: {
										v289 = mul_r(splat(4u32 as u32), v276);
										v295 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v289, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v281);
										v296 = cat_w(v295, R([vdupq_n_u32(0); 1]));
										v302 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v289, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v281);
										v305 = add64(v296, sx64(v302));
										v306 = cne_r(v218, splat(268435455u32 as u32));
										v309 = and_r(v306, cne_r(v218, splat(268435454u32 as u32)));
										v310 = and_r(v281, v309);
										v311 = any(&v310);
										if v311 {
											v318 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(5u32 as u32), v193), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v310);
											v319 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v310, v77, v318);
											(v337, v338) = (v310, splat(0u32 as u32));
											'l26: loop {
												'b38: {
													v339 = any(&v337);
													if v339 {
														v347 = clt_r(v338, v222);
														v348 = and_r(v337, v347);
														v349 = any(&v348);
														if v349 {
															v352 = (words1(v338)[first(&v348)] as u32);
															v353 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v348, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v352);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v348, v319, v218, v338, v353);
															v355 = bic_r(v348, v280);
															v356 = any(&v355);
															if v356 {
																v360 = bsl_r(v355, add_r(v338, splat(1u32 as u32)), v338);
																(v337, v338) = (v355, v360);
																continue 'l26;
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
												'b50: {
													v341 = bic_r(v310, v280);
													v342 = v266;
													v343 = and_r(v341, v342);
													v344 = any(&v343);
													if v344 {
														v363 = ide3ff16867a8b432(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v343, splat64(v77 as u64), v153, v162, v223, v165, v119);
														ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v343, v319, v218, v222, v363);
														break 'b50;
													} else {
														break 'b50;
													}
												}
												v368 = eq64(v296, splat64((0i64 as i64) as u64));
												v369 = bic_r(v341, v368);
												v371 = bsl_r(v369, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v373 = lda_u64(add64(v319, splat64(600u64 as u64)), v341);
												v378 = add64(v319, add64(v373, cat_w(mul_r(splat(4u32 as u32), v218), R([vdupq_n_u32(0); 1]))));
												v379 = v371;
												sta_u32(v378, v341, v379);
												i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v341, v319, v218, v379);
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
									v327 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v289, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v281);
									v328 = eq64(v296, v305);
									v331 = orr_r(v328, ceq_r(v327, splat(268435455u32 as u32)));
									v332 = and_r(v281, v331);
									v333 = orr_r(v280, v332);
									v334 = bic_r(v281, v333);
									v335 = any(&v334);
									if v335 {
										'b47: {
											v383 = (words1(v187)[first(&v334)] as u32);
											v384 = ia5073beb1a9fa704(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v334, v153, v162, v165, v119, v383);
											v389 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(5u32 as u32), v384), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v334);
											v390 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v334, v77, v389);
											v392 = lt64s(splat64((0i64 as i64) as u64), v296);
											v393 = and_r(v334, v392);
											v394 = any(&v393);
											if v394 {
												(v405, v406) = (v393, splat(0u32 as u32));
												'l46: loop {
													'b60: {
														v407 = any(&v405);
														if v407 {
															v426 = clt_r(v406, v222);
															v427 = and_r(v405, v426);
															v428 = any(&v427);
															if v428 {
																v431 = (words1(v406)[first(&v427)] as u32);
																v432 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v427, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v431);
																ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v427, v390, v327, v406, v432);
																v434 = bic_r(v427, v333);
																v435 = any(&v434);
																if v435 {
																	v439 = bsl_r(v434, add_r(v406, splat(1u32 as u32)), v406);
																	(v405, v406) = (v434, v439);
																	continue 'l46;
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
													v409 = bic_r(v393, v333);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v409, v390, v327, v222, v296);
													v411 = ((-1i64 as i32) as u32);
													v413 = lda_u64(add64(v390, splat64(600u64 as u64)), v409);
													v418 = add64(v390, add64(v413, cat_w(mul_r(splat(4u32 as u32), v327), R([vdupq_n_u32(0); 1]))));
													v419 = (v411 as i32);
													sta_u32(v418, v409, splat(v419 as u32));
													i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v409, v390, v327, splat(v419 as u32));
													v423 = bsl_r(v409, add_r(v327, splat(1u32 as u32)), v327);
													v399 = v423;
													break 'b47;
												}
											} else {
												v399 = v327;
												break 'b47;
											}
										}
										'b62: {
											v401 = lt64s(splat64((0i64 as i64) as u64), v305);
											v402 = and_r(v334, v401);
											v403 = any(&v402);
											if v403 {
												(v446, v447) = (v402, splat(0u32 as u32));
												'l61: loop {
													'b75: {
														v448 = any(&v446);
														if v448 {
															v463 = clt_r(v447, v222);
															v464 = and_r(v446, v463);
															v465 = any(&v464);
															if v465 {
																v468 = (words1(v447)[first(&v464)] as u32);
																v469 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v464, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v468);
																ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v464, v390, v399, v447, v469);
																v471 = bic_r(v464, v333);
																v472 = any(&v471);
																if v472 {
																	v476 = bsl_r(v471, add_r(v447, splat(1u32 as u32)), v447);
																	(v446, v447) = (v471, v476);
																	continue 'l61;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v450 = bic_r(v402, v333);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v450, v390, v399, v222, v305);
													v453 = lda_u64(add64(v390, splat64(600u64 as u64)), v450);
													sta_u32(add64(v390, add64(v453, cat_w(mul_r(splat(4u32 as u32), v399), R([vdupq_n_u32(0); 1])))), v450, splat((1i64 as i32) as u32));
													i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v450, v390, v399, splat((1i64 as i32) as u32));
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v444 = orr_r(v333, v334);
										v285 = v444;
										break 'b21;
									} else {
										v285 = v333;
										break 'b21;
									}
								} else {
									v285 = v280;
									break 'b21;
								}
							} else {
								v285 = v204;
								break 'b21;
							}
						}
						v286 = bic_r(v205, v285);
						v287 = any(&v286);
						if v287 {
							v480 = ceq_r(v218, splat(268435455u32 as u32));
							v481 = and_r(v286, v480);
							v482 = orr_r(v285, v481);
							v483 = bic_r(v286, v482);
							v484 = any(&v483);
							if v484 {
								'b41: {
									v487 = lda_u32(v169, v483);
									v494 = lda_u32(add64(v165, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v487, v119), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v483);
									v496 = v494;
									v497 = v266;
									v498 = and_r(v483, v497);
									v499 = fla(cx.fp as u64 + 23584, 48);
									v500 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
									v502 = and_r(v266, cne_r(v500, splat(0u32 as u32)));
									v503 = v502;
									v504 = and_r(v483, v503);
									v505 = any(&v504);
									if v505 {
										v508 = fla(cx.fp as u64 + 27392, 128);
										v509 = ie0a33b57f772c29a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v504, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v508);
										break 'b41;
									} else {
										break 'b41;
									}
								}
								'b57: {
									v512 = v496;
									v514 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v512.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v515 = and_r(v483, v514);
									v516 = any(&v515);
									if v516 {
										'b63: {
											v518 = lda_u32(v224, v515);
											v519 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v515, v77, v518);
											v520 = ic8f60690081eb90e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v515, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v191);
											v521 = mul_r(splat(8u32 as u32), v218);
											sta_u32(add64(v519, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v521, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v515, v191);
											sta_u32(add64(v519, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v521, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v515, v520);
											sta_u32(add64(v519, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v521, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v515, splat(0u32 as u32));
											sta_u32(add64(v519, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v521, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v515, splat(268435455u32 as u32));
											v550 = add64(v519, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v521, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
											v551 = and_r(v515, v503);
											v552 = bic_r(v515, v503);
											v553 = any(&v551);
											if v553 {
												v560 = mul_r(splat(8u32 as u32), v191);
												v566 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v560, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v551);
												v572 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v560, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v551);
												v574 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v551, v77, v566, v520, sub_r(v572, splat(1u32 as u32)));
												v575 = lo::<1, 2>(v574);
												v578 = v575;
												break 'b63;
											} else {
												v578 = splat(v43 as u32);
												break 'b63;
											}
										}
										'b76: {
											sta_u32(v550, v515, bsl_r(v552, splat(0u32 as u32), v578));
											v585 = add64(v519, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v521, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
											sta_u32(v585, v515, bsl_r(v552, splat(0u32 as u32), splat(1u32 as u32)));
											sta_u32(add64(v519, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v521, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v515, splat(0u32 as u32));
											sta_u32(add64(v519, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v521, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v515, splat(0u32 as u32));
											if v553 {
												v601 = lda_u32(v227, v551);
												v602 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v551, v77, v601);
												v603 = fla(cx.fp as u64 + 27392, 128);
												v605 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i1e6218dccd8941b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v551, splat64(v77 as u64), v162, v223, v602, v193, v603, v222, splat(if false { u32::MAX } else { 0 }), orr_r(v605, add_r(v218, splat(1u32 as u32))));
												break 'b76;
											} else {
												break 'b76;
											}
										}
										v611 = orr_r(v482, v515);
										v556 = v611;
										break 'b57;
									} else {
										v556 = v482;
										break 'b57;
									}
								}
								v557 = bic_r(v483, v556);
								v558 = any(&v557);
								if v558 {
									v617 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(5u32 as u32), v193), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v557);
									v618 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v557, v77, v617);
									(v621, v622) = (v557, splat(0u32 as u32));
									'l72: loop {
										'b83: {
											v623 = any(&v621);
											if v623 {
												v630 = clt_r(v622, v222);
												v631 = and_r(v621, v630);
												v632 = any(&v631);
												if v632 {
													v635 = (words1(v622)[first(&v631)] as u32);
													v636 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v631, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v635);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v631, v618, v218, v622, v636);
													v638 = bic_r(v631, v556);
													v639 = any(&v638);
													if v639 {
														v643 = bsl_r(v638, add_r(v622, splat(1u32 as u32)), v622);
														(v621, v622) = (v638, v643);
														continue 'l72;
													} else {
														break 'b83;
													}
												} else {
													break 'b83;
												}
											} else {
												break 'b83;
											}
										}
										'b88: {
											v625 = and_r(v557, v497);
											v626 = bic_r(v557, v497);
											v627 = any(&v625);
											if v627 {
												v646 = (words1(v187)[first(&v625)] as u32);
												v647 = (words1(v189)[first(&v625)] as u32);
												v648 = ia0869937e60829e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v625, v153, v162, v165, v119, v646, v647);
												v649 = i4c16986c4056e16b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v625, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v168, v119, v217, v648, v646, v647);
												v652 = v649;
												break 'b88;
											} else {
												v652 = splat(v43 as u32);
												break 'b88;
											}
										}
										'b91: {
											v653 = bsl_r(v626, splat(4294967295u32 as u32), v652);
											if v627 {
												v661 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v653), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v625);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v625, v618, v218, v222, cat_w(sub_r(splat(4294967295u32 as u32), v661), R([vdupq_n_u32(0); 1])));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										'b94: {
											v667 = v512;
											v669 = lda_u64(add64(v618, splat64(600u64 as u64)), v557);
											v674 = add64(v618, add64(v669, cat_w(mul_r(splat(4u32 as u32), v218), R([vdupq_n_u32(0); 1]))));
											v675 = v667;
											sta_u32(v674, v557, v675);
											i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v557, v618, v218, v675);
											v678 = and_r(v557, v503);
											v679 = any(&v678);
											if v679 {
												v681 = lda_u32(v227, v678);
												v682 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v678, v77, v681);
												v683 = fla(cx.fp as u64 + 27392, 128);
												v684 = ic8f60690081eb90e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v678, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v191);
												v685 = cne_r(v684, splat(4294967295u32 as u32));
												v686 = R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i1e6218dccd8941b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v678, splat64(v77 as u64), v162, v223, v682, v193, v683, v222, v685, orr_r(v686, add_r(v218, splat(1u32 as u32))));
												break 'b94;
											} else {
												break 'b94;
											}
										}
										v694 = and_r(v502, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v512.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v695 = and_r(v557, v694);
										v696 = any(&v695);
										if v696 {
											v698 = lda_u32(v227, v695);
											v699 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v695, v77, v698);
											v700 = lda_u32(v224, v695);
											v701 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v695, v77, v700);
											v703 = lda_u32(add64(v701, splat64(360u64 as u64)), v695);
											if2089b7461c2d26c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v695, v699, v703, v193, v618, v218);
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
		i5e7e36c6d692b0a4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v71, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `row_blob`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i360f221861d7bf31(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: u32;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<2>;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: bool;
	let mut v39: u32;
	let mut v37: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a5)[first(&v0)] as u64);
		v17 = eq64(a5, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = fla(cx.fp as u64 + 6912, 32);
					v30 = ((v27 as u64)).wrapping_mul(8u64);
					v31 = add64(v28, splat64(v30 as u64));
					v33 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, splat64(a2 as u64), a3, splat(a4.wrapping_add(v27) as u32));
					{ let i = words1(iota(0)); stj_u64(v0, v33, |j| (((cx.fp as u64 + 6912).wrapping_add((v30 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v35 = any(&v0);
					if v35 {
						v39 = v27.wrapping_add(1u32);
						if v35 {
							if ((v39 < 4u32)) {
								v27 = v39;
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v37 = i59485a977770f3d9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, a0, splat(a1 as u32), v28, a5);
				v25 = v37;
				break 'b4;
			}
		} else {
			v23 = iaffd80974c73764e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2, a3, a4, v15);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `own_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36253e6cdd03ee68(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v44: R<2>;
	v3 = k;
	v13 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = fla(cx.fp as u64 + 6912, 240);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 6920, 240);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))) as u64), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 6928, 240);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v3, splat(((v26 as u32)) as u32), |j| (((cx.fp as u64 + 6928)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6932, 240);
	v30 = fla(cx.fp as u64 + 14592, 64);
	i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, splat(v13 as u32));
	v32 = fla(cx.fp as u64 + 27648, 64);
	cpy(at((cx.fp as u64 + 14592), iota(0), 64), at((cx.fp as u64 + 27648), iota(0), 64), &v3, 64);
	v35 = ld_u32(((cx.fp as u64 + 14592).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words1(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64 + 6932)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6936, 240);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u8(v3, and_r(splat(if ((v39 != 0u32)) { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6936)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	cpy(at((cx.fp as u64 + 6912).wrapping_add(32u64), iota(0), 240), [(a0 as u64); 8], &v3, 208);
	v44 = fla(cx.fp as u64 + 16896, 240);
	cpy(at((cx.fp as u64 + 16896), iota(0), 240), at((cx.fp as u64 + 6912), iota(0), 240), &v3, 240);
	return ;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i364bd30354acc1c8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = iac8f9307f064de7f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = ifadd4d2b50da1154(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `wave_gate_pick`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i367a090c725c9645(cx: Cx) {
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
	i01c1cb13ffa8297e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3681c91e37f99733(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v79: R<1>;
	let mut v86: u32;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v103: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v23 = (l64(a3)[first(&v2)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v31 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
			v32 = i51aac000fef2f7d1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, splat(v31 as u32), splat(64u32 as u32));
			v34 = ceq_r(v32, splat(4294967295u32 as u32));
			v35 = and_r(v2, v34);
			v36 = bic_r(v2, v35);
			v37 = any(&v36);
			if v37 {
				v43 = fla(cx.fp as u64 + 2304, 4);
				{ let i = words1(iota(0)); stj_u32(v36, splat(0u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = v36;
				'l6: loop {
					'b11: {
						v48 = any(&v47);
						if v48 {
							v63 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
							v65 = clt_r(v63, splat(v31 as u32));
							v66 = and_r(v47, v65);
							v67 = any(&v66);
							if v67 {
								v70 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
								v71 = add_r(v32, v70);
								{ let i = words1(v71); stj_u64(v66, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v75 = bic_r(v66, v35);
								v76 = any(&v75);
								if v76 {
									v79 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
									{ let i = words1(iota(0)); stj_u32(v75, add_r(v79, splat(8u32 as u32)), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v47 = v75;
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b16: {
						v50 = add_r(v32, splat(0u32 as u32));
						{ let i = words1(v50); stj_u32(v36, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v54 = add_r(v32, splat(208u32 as u32));
						{ let i = words1(v54); stj_u32(v36, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v60 = add64(add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
						v61 = (a5 == 4294967295u32);
						if v61 {
							v86 = 0u32;
							break 'b16;
						} else {
							v86 = a5;
							break 'b16;
						}
					}
					'b19: {
						{ let i = words1(v32); stj_u16(v36, splat(((v86 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v89 = add_r(v32, splat(32u32 as u32));
						v91 = add64(splat64(a0 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
						if v61 {
							v95 = 0u32;
							break 'b19;
						} else {
							v95 = 1u32;
							break 'b19;
						}
					}
					{ let i = words1(v89); stj_u32(v36, splat(v95 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v97 = add_r(v32, splat(40u32 as u32));
					v98 = add_r(v32, splat(256u32 as u32));
					v99 = i4c72cdd3d56186bc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a6);
					i57f6d3322ec1ef25(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v97, v98, a3, a4, v99);
					zro(at((cx.fp as u64 + 2304), iota(0), 4), &v36, 4);
					{ let i = words1(iota(0)); stj_u32(v36, splat(4u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v103 = add_r(v32, splat(72u32 as u32));
					i57f6d3322ec1ef25(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v103, add_r(v98, splat(a4.wrapping_mul(776u32) as u32)), v43, 1u32, 6u32);
					v107 = bsl_r(v36, v32, splat(4294967295u32 as u32));
					v41 = v107;
					break 'b5;
				}
			} else {
				v41 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v39 = ifeff1412980de349(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, a1, a2, v23, a4, a5, a6);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i369c8271a233c745(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	v1 = k;
	v8 = 0i64;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v13 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v11);
	(v16, v17, v18, v19) = (v1, splat(v13 as u32), splat(v14 as u32), splat64(v8 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v18);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = R(core::array::from_fn(|r| vshlq_u32(add_r(v17, v18).0[r], vdupq_n_s32(-1))));
					v35 = i0fe660e174367771(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, v11, 0u32, v34, splat(0u32 as u32), 0u64);
					v37 = bsl_w(v29, v35, v19);
					v39 = lt64s(v37, a1);
					v40 = and_r(v29, v39);
					v41 = bic_r(v29, v39);
					v43 = bsl_r(v40, add_r(v34, splat(1u32 as u32)), v17);
					v44 = bsl_r(v41, v34, v18);
					(v16, v17, v18, v19) = (v29, v43, v44, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v22 = clt_r(v17, splat(v14 as u32));
			v23 = v22;
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v47 = i0fe660e174367771(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v24, v11, 0u32, v17, splat(0u32 as u32), 0u64);
				v50 = bsl_r(v24, eq64(v47, a1), v22);
				v53 = v50;
				break 'b9;
			} else {
				v53 = v22;
				break 'b9;
			}
		}
		v54 = v53;
		v55 = bic_r(v1, v54);
		return bsl_r(v55, splat(4294967295u32 as u32), v17);
	}
}

/// `consolidate_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36a786517ac44825(cx: Cx) {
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
	i59b6d8b3f09a4c61(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_negates_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36bb80b3bc7cc456(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v65: R<1>;
	let mut v88: u32;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: bool;
	let mut v81: bool;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v70: bool;
	let mut v71: R<1>;
	let mut v102: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v22 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49, v50) = (v3, v39, v18, v8, 0u32);
			'l3: loop {
				'b12: {
					'b9: {
						v54 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v58 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((((v58.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v58 & 255u32)) == 255u32)) {
								'b13: {
									if ((v54 == v32)) {
										break 'b13;
									} else {
										v81 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, a0, a1, a2, v54, v32);
										if v81 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v70 = if any(&v46) { true } else { v48 };
								v71 = orr_r(v49, v46);
								(v95, v96, v97) = (v71, v47, v70);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v88 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v93 = if any(&v46) { v47.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v88)))) } else { v47 };
					(v95, v96, v97) = (v49, v93, v48);
					break 'b12;
				}
				v98 = bic_r(v46, v95);
				v99 = any(&v98);
				if v99 {
					v102 = if any(&v98) { v50.wrapping_add(1u32) } else { v50 };
					if v99 {
						if ((v102 < v43)) {
							(v46, v47, v48, v49, v50) = (v98, v96, v97, v95, v102);
							continue 'l3;
						} else {
							(v63, v64) = (v95, v97);
							break 'b4;
						}
					} else {
						(v63, v64) = (v95, v97);
						break 'b4;
					}
				} else {
					(v63, v64) = (v95, v97);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v8, v18);
			break 'b4;
		}
	}
	v65 = bic_r(v3, v63);
	return (if any(&v65) { false } else { v64 });
}

/// `killed_above`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3739cd0103a026f7(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v54: R<1>;
	'b4: {
		v2 = k;
		v12 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v13 = i400254d01123e9e7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = ib40289743198f185(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, add64(splat64(a0 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v54 = bsl_r(v49, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26, v27) = (v49, v54, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `merge_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3766073071e8523a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 54272, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 54272), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, splat(v16 as u32));
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v21 = (l64(v17)[first(&v2)] as u64);
		v23 = eq64(v17, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v17, v19);
			v28 = fla(cx.fp as u64 + 37888, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 37888), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v21, v19);
			v32 = fla(cx.fp as u64 + 37888, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 37888), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v36 = (((v15 as u64)) as *const u32).read_unaligned();
		v37 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, splat(v36 as u32));
		v38 = fla(cx.fp as u64 + 34816, 64);
		cpy(at((cx.fp as u64 + 34816), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v40 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 64);
		v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v2);
		v44 = cne_r(v42, splat(0u32 as u32));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			'b9: {
				v48 = fla(cx.fp as u64 + 25088, 280);
				v49 = (l64(v8)[first(&v45)] as u64);
				v51 = eq64(v8, splat64(v49 as u64));
				v52 = bic_r(v45, v51);
				v53 = (l64(v37)[first(&v45)] as u64);
				v55 = eq64(v37, splat64(v53 as u64));
				v56 = bic_r(v45, v55);
				v57 = orr_r(v52, v56);
				v58 = any(&v57);
				if v58 {
					ic630c8e3785f8995(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v45, v8, v37);
					v64 = fla(cx.fp as u64 + 58880, 280);
					cpy(at((cx.fp as u64 + 25088), iota(0), 280), at((cx.fp as u64 + 58880), iota(0), 280), &v45, 280);
					break 'b9;
				} else {
					i64b4208a05b778aa(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v45, v49, v53);
					v68 = fla(cx.fp as u64 + 58880, 280);
					cpy(at((cx.fp as u64 + 25088), iota(0), 280), at((cx.fp as u64 + 58880), iota(0), 280), &v45, 280);
					break 'b9;
				}
			}
			v71 = fla(cx.fp as u64 + 34816, 280);
			cpy(at((cx.fp as u64 + 34816), iota(0), 280), at((cx.fp as u64 + 25088), iota(0), 280), &v45, 280);
			v73 = fla(cx.fp as u64 + 34828, 280);
			v74 = ld_u32(((cx.fp as u64 + 34828)) as *const u8, iota(0), 280);
			v75 = fla(cx.fp as u64 + 34840, 280);
			v76 = ld_u32(((cx.fp as u64 + 34840)) as *const u8, iota(0), 280);
			v77 = mul_r(v74, v76);
			v78 = fla(cx.fp as u64 + 34832, 280);
			v79 = ld_u32(((cx.fp as u64 + 34832)) as *const u8, iota(0), 280);
			v80 = fla(cx.fp as u64 + 34844, 280);
			v81 = ld_u32(((cx.fp as u64 + 34844)) as *const u8, iota(0), 280);
			v83 = add_r(v77, mul_r(v79, v81));
			v84 = fla(cx.fp as u64 + 34836, 280);
			v85 = ld_u32(((cx.fp as u64 + 34836)) as *const u8, iota(0), 280);
			v86 = fla(cx.fp as u64 + 34848, 280);
			v87 = ld_u32(((cx.fp as u64 + 34848)) as *const u8, iota(0), 280);
			v90 = bsl_r(v45, add_r(v83, mul_r(v85, v87)), splat(0u32 as u32));
			v61 = v90;
			break 'b8;
		} else {
			v61 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v61;
}

