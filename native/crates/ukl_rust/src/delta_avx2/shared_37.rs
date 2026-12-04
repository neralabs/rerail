//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ce838d53a26fc91(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = if4ed9b2c50808321(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		id23aa4577558bc7a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d27e115460f5860(cx: Cx) {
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
	ifd99c9496ffa3140(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d834b8bb1a14319(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dcf92f50a9ad378(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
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
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	v4 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 47104);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v4, v82);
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
		v93 = and_r(v4, v92);
		v94 = bic_r(v4, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla(cx.fp as u64 + 19968, 144);
			v107 = fla(cx.fp as u64 + 24576, 144);
			ia35c59efc77474bb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v61, v64);
			v109 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v94, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v94, 144);
			v113 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v114 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, splat(v113 as u32));
			v115 = i938172af81e7d368(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106);
			v116 = fla(cx.fp as u64 + 20076, 144);
			v117 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
			v118 = (((cx.fp as u64 + 20076).wrapping_add(first(&v94) as u64 * 144)) as *const u32).read_unaligned();
			v119 = iac81356e204193be(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106, v118, v75);
			v123 = add64(v114, cat_w(add_r(v115, mul_r(splat(4u32 as u32), v119)), R([vdupq_n_u32(0); 1])));
			v124 = fla(cx.fp as u64 + 20012, 144);
			v125 = ld_u32(((cx.fp as u64 + 20012)) as *const u8, iota(0), 144);
			sta_u32(v123, v94, add_r(v125, v75));
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e7e36c6d692b0a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v151: u32;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: R<2>;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v226: R<2>;
	let mut v230: u64;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	let mut v264: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v277: R<1>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v314: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v461: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v327: u32;
	let mut v328: R<2>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v373: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v335: R<1>;
	let mut v338: R<2>;
	let mut v381: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v492: u32;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v530: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v348: R<2>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v534: R<1>;
	let mut v540: R<1>;
	let mut v546: R<1>;
	let mut v548: R<2>;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v405: u32;
	let mut v406: R<2>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v383: R<1>;
	let mut v385: u32;
	let mut v387: R<2>;
	let mut v392: R<2>;
	let mut v393: i32;
	let mut v397: R<1>;
	let mut v422: bool;
	let mut v418: R<1>;
	let mut v559: R<2>;
	let mut v587: R<1>;
	let mut v591: R<1>;
	let mut v592: R<2>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v413: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v575: u32;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v579: R<1>;
	let mut v597: bool;
	let mut v442: u32;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v585: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v450: R<1>;
	let mut v609: u32;
	let mut v610: R<2>;
	let mut v612: R<1>;
	let mut v613: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v617: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v633: R<1>;
	let mut v639: R<1>;
	let mut v641: R<2>;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v653: u32;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v672: u32;
	let mut v673: R<2>;
	let mut v675: R<1>;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64 + 7936);
	v77 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64 + 49664);
	{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v76 as u64) as *mut u8, 176); }
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v136 as u32));
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v139 as u32));
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v142 as u32));
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v145 as u32));
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v148 as u32));
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v151 as u32));
			v153 = add64(v149, splat64(324u64 as u64));
			v154 = lda_u32(v153, v123);
			v161 = lda_u32(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v154, v104), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v123);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = i6a67fd23d2f14696(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171);
				v175 = ib7a3dd19b60b1911(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b17: {
						v191 = lda_u32(v153, v187);
						v198 = lda_u32(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v191, v104), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v187);
						v199 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v198, splat(v171 as u32));
						v200 = and_r(v161, splat(268435455u32 as u32));
						v204 = lda_u32(add64(v137, cat_w(add_r(v199, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v187);
						v205 = fla(cx.fp as u64 + 23552, 48);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, splat(v207 as u32));
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, splat(v210 as u32));
						v212 = fla(cx.fp as u64 + 25088, 48);
						v213 = (l64(v208)[first(&v187)] as u64);
						v215 = eq64(v208, splat64(v213 as u64));
						v216 = bic_r(v187, v215);
						v217 = (l64(v211)[first(&v187)] as u64);
						v219 = eq64(v211, splat64(v217 as u64));
						v220 = bic_r(v187, v219);
						v221 = orr_r(v216, v220);
						v222 = any(&v221);
						if v222 {
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
							v226 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v187, 48);
							break 'b17;
						} else {
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v213, v217, 5u32, v173, 2u32);
							v230 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v230 as u64); 8], &v187, 48);
							break 'b17;
						}
					}
					'b22: {
						cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v187, 48);
						v235 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v237 = lda_u32(add64(v146, splat64(324u64 as u64)), v187);
						v243 = lda_u32(add64(v146, cat_w(add_r(add_r(v237, mul_r(splat(128u32 as u32), v235)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v187);
						v244 = cne_r(v243, splat(0u32 as u32));
						v245 = i0ba82dfc0a0b17f6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v146, v149, v104, v171);
						v247 = cne_r(v245, splat(4294967295u32 as u32));
						v248 = and_r(v187, v247);
						v249 = any(&v248);
						if v249 {
							v251 = i70ba6948b68e3311(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v248, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v152, v104, v171, v173);
							v253 = ceq_r(v251, splat(4294967295u32 as u32));
							v254 = and_r(v248, v253);
							v255 = orr_r(v186, v254);
							v256 = bic_r(v248, v255);
							v257 = any(&v256);
							if v257 {
								'b28: {
									v264 = mul_r(splat(4u32 as u32), v251);
									v270 = lda_u32(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v264, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v256);
									v271 = cat_w(v270, R([vdupq_n_u32(0); 1]));
									v277 = lda_u32(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v264, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v256);
									v280 = add64(v271, sx64(v277));
									v281 = cne_r(v200, splat(268435455u32 as u32));
									v284 = and_r(v281, cne_r(v200, splat(268435454u32 as u32)));
									v285 = and_r(v256, v284);
									v286 = any(&v285);
									if v286 {
										v289 = add_r(splat(5u32 as u32), v175);
										v293 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v285, v289), 4);
										v294 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v285, v76, v293);
										(v312, v313) = (v285, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v314 = any(&v312);
												if v314 {
													v322 = clt_r(v313, v204);
													v323 = and_r(v312, v322);
													v324 = any(&v323);
													if v324 {
														v327 = (words1(v313)[first(&v323)] as u32);
														v328 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v323, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v327);
														ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v323, v294, v200, v313, v328);
														v330 = bic_r(v323, v255);
														v331 = any(&v330);
														if v331 {
															v335 = bsl_r(v330, add_r(v313, splat(1u32 as u32)), v313);
															(v312, v313) = (v330, v335);
															continue 'l27;
														} else {
															break 'b39;
														}
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
											'b51: {
												v316 = bic_r(v285, v255);
												v317 = v244;
												v318 = and_r(v316, v317);
												v319 = any(&v318);
												if v319 {
													v338 = ide3ff16867a8b432(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v318, splat64(v76 as u64), v137, v146, v205, v149, v104);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v318, v294, v200, v204, v338);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v343 = eq64(v271, splat64((0i64 as i64) as u64));
											v344 = bic_r(v316, v343);
											v346 = bsl_r(v344, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v348 = lda_u64(add64(v294, splat64(600u64 as u64)), v316);
											v353 = add64(v294, add64(v348, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
											v354 = v346;
											sta_u32(v353, v316, v354);
											i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v316, v294, v200, v354);
											break 'b28;
										}
									} else {
										break 'b28;
									}
								}
								v302 = lda_u32(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v264, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v256);
								v303 = eq64(v271, v280);
								v306 = orr_r(v303, ceq_r(v302, splat(268435455u32 as u32)));
								v307 = and_r(v256, v306);
								v308 = orr_r(v255, v307);
								v309 = bic_r(v256, v308);
								v310 = any(&v309);
								if v310 {
									'b48: {
										v358 = ia5073beb1a9fa704(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v309, v137, v146, v149, v104, v171);
										v359 = add_r(splat(5u32 as u32), v358);
										v363 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v309, v359), 4);
										v364 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v309, v76, v363);
										v366 = lt64s(splat64((0i64 as i64) as u64), v271);
										v367 = and_r(v309, v366);
										v368 = any(&v367);
										if v368 {
											(v379, v380) = (v367, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v381 = any(&v379);
													if v381 {
														v400 = clt_r(v380, v204);
														v401 = and_r(v379, v400);
														v402 = any(&v401);
														if v402 {
															v405 = (words1(v380)[first(&v401)] as u32);
															v406 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v401, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v405);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v401, v364, v302, v380, v406);
															v408 = bic_r(v401, v308);
															v409 = any(&v408);
															if v409 {
																v413 = bsl_r(v408, add_r(v380, splat(1u32 as u32)), v380);
																(v379, v380) = (v408, v413);
																continue 'l47;
															} else {
																break 'b61;
															}
														} else {
															break 'b61;
														}
													} else {
														break 'b61;
													}
												}
												v383 = bic_r(v367, v308);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v383, v364, v302, v204, v271);
												v385 = ((-1i64 as i32) as u32);
												v387 = lda_u64(add64(v364, splat64(600u64 as u64)), v383);
												v392 = add64(v364, add64(v387, cat_w(mul_r(splat(4u32 as u32), v302), R([vdupq_n_u32(0); 1]))));
												v393 = (v385 as i32);
												sta_u32(v392, v383, splat(v393 as u32));
												i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v383, v364, v302, splat(v393 as u32));
												v397 = bsl_r(v383, add_r(v302, splat(1u32 as u32)), v302);
												v373 = v397;
												break 'b48;
											}
										} else {
											v373 = v302;
											break 'b48;
										}
									}
									'b63: {
										v375 = lt64s(splat64((0i64 as i64) as u64), v280);
										v376 = and_r(v309, v375);
										v377 = any(&v376);
										if v377 {
											(v420, v421) = (v376, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v422 = any(&v420);
													if v422 {
														v437 = clt_r(v421, v204);
														v438 = and_r(v420, v437);
														v439 = any(&v438);
														if v439 {
															v442 = (words1(v421)[first(&v438)] as u32);
															v443 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v438, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v442);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v438, v364, v373, v421, v443);
															v445 = bic_r(v438, v308);
															v446 = any(&v445);
															if v446 {
																v450 = bsl_r(v445, add_r(v421, splat(1u32 as u32)), v421);
																(v420, v421) = (v445, v450);
																continue 'l62;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
												v424 = bic_r(v376, v308);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v424, v364, v373, v204, v280);
												v427 = lda_u64(add64(v364, splat64(600u64 as u64)), v424);
												sta_u32(add64(v364, add64(v427, cat_w(mul_r(splat(4u32 as u32), v373), R([vdupq_n_u32(0); 1])))), v424, splat((1i64 as i32) as u32));
												i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v424, v364, v373, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v418 = orr_r(v308, v309);
									v260 = v418;
									break 'b22;
								} else {
									v260 = v308;
									break 'b22;
								}
							} else {
								v260 = v255;
								break 'b22;
							}
						} else {
							v260 = v186;
							break 'b22;
						}
					}
					v261 = bic_r(v187, v260);
					v262 = any(&v261);
					if v262 {
						v454 = ceq_r(v200, splat(268435455u32 as u32));
						v455 = and_r(v261, v454);
						v456 = orr_r(v260, v455);
						v457 = bic_r(v261, v456);
						v458 = any(&v457);
						if v458 {
							'b42: {
								v461 = lda_u32(v153, v457);
								v468 = lda_u32(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v461, v104), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v457);
								v470 = v468;
								v471 = v244;
								v472 = and_r(v457, v471);
								v473 = fla(cx.fp as u64 + 23584, 48);
								v474 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v476 = and_r(v244, cne_r(v474, splat(0u32 as u32)));
								v477 = v476;
								v478 = and_r(v457, v477);
								v479 = any(&v478);
								if v479 {
									v482 = fla(cx.fp as u64 + 27392, 128);
									v483 = ie0a33b57f772c29a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v478, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v482);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v486 = v470;
								v488 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v486.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v489 = and_r(v457, v488);
								v490 = any(&v489);
								if v490 {
									'b64: {
										v492 = (((v206 as u64)) as *const u32).read_unaligned();
										v493 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v489, v76, splat(v492 as u32));
										v494 = ic8f60690081eb90e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v489, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v174);
										v495 = mul_r(splat(8u32 as u32), v200);
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v489, v174);
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v489, v494);
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v489, splat(0u32 as u32));
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v489, splat(268435455u32 as u32));
										v524 = add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
										v525 = and_r(v489, v477);
										v526 = bic_r(v489, v477);
										v527 = any(&v525);
										if v527 {
											v534 = mul_r(splat(8u32 as u32), v174);
											v540 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v534, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v525);
											v546 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v534, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v525);
											v548 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v525, v76, v540, v494, sub_r(v546, splat(1u32 as u32)));
											v549 = lo::<1, 2>(v548);
											v552 = v549;
											break 'b64;
										} else {
											v552 = splat(v43 as u32);
											break 'b64;
										}
									}
									'b77: {
										sta_u32(v524, v489, bsl_r(v526, splat(0u32 as u32), v552));
										v559 = add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
										sta_u32(v559, v489, bsl_r(v526, splat(0u32 as u32), splat(1u32 as u32)));
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v489, splat(0u32 as u32));
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v489, splat(0u32 as u32));
										if v527 {
											v575 = (((v209 as u64)) as *const u32).read_unaligned();
											v576 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v525, v76, splat(v575 as u32));
											v577 = fla(cx.fp as u64 + 27392, 128);
											v579 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i1e6218dccd8941b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v525, splat64(v76 as u64), v146, v205, v576, v175, v577, v204, splat(if false { u32::MAX } else { 0 }), orr_r(v579, add_r(v200, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v585 = orr_r(v456, v489);
									v530 = v585;
									break 'b58;
								} else {
									v530 = v456;
									break 'b58;
								}
							}
							v531 = bic_r(v457, v530);
							v532 = any(&v531);
							if v532 {
								v587 = add_r(splat(5u32 as u32), v175);
								v591 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v531, v587), 4);
								v592 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v531, v76, v591);
								(v595, v596) = (v531, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v597 = any(&v595);
										if v597 {
											v604 = clt_r(v596, v204);
											v605 = and_r(v595, v604);
											v606 = any(&v605);
											if v606 {
												v609 = (words1(v596)[first(&v605)] as u32);
												v610 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v605, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v609);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v605, v592, v200, v596, v610);
												v612 = bic_r(v605, v530);
												v613 = any(&v612);
												if v613 {
													v617 = bsl_r(v612, add_r(v596, splat(1u32 as u32)), v596);
													(v595, v596) = (v612, v617);
													continue 'l73;
												} else {
													break 'b84;
												}
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									}
									'b89: {
										v599 = and_r(v531, v471);
										v600 = bic_r(v531, v471);
										v601 = any(&v599);
										if v601 {
											v620 = ia0869937e60829e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v599, v137, v146, v149, v104, v171, v173);
											v621 = i4c16986c4056e16b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v599, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v152, v104, v199, v620, v171, v173);
											v624 = v621;
											break 'b89;
										} else {
											v624 = splat(v43 as u32);
											break 'b89;
										}
									}
									'b92: {
										v625 = bsl_r(v600, splat(4294967295u32 as u32), v624);
										if v601 {
											v633 = lda_u32(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v625), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v599);
											ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v599, v592, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v633), R([vdupq_n_u32(0); 1])));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									'b95: {
										v639 = v486;
										v641 = lda_u64(add64(v592, splat64(600u64 as u64)), v531);
										v646 = add64(v592, add64(v641, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
										v647 = v639;
										sta_u32(v646, v531, v647);
										i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v531, v592, v200, v647);
										v650 = and_r(v531, v477);
										v651 = any(&v650);
										if v651 {
											v653 = (((v209 as u64)) as *const u32).read_unaligned();
											v654 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v76, splat(v653 as u32));
											v655 = fla(cx.fp as u64 + 27392, 128);
											v656 = ic8f60690081eb90e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v174);
											v657 = cne_r(v656, splat(4294967295u32 as u32));
											v658 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i1e6218dccd8941b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, splat64(v76 as u64), v146, v205, v654, v175, v655, v204, v657, orr_r(v658, add_r(v200, splat(1u32 as u32))));
											break 'b95;
										} else {
											break 'b95;
										}
									}
									v666 = and_r(v476, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v486.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v667 = and_r(v531, v666);
									v668 = any(&v667);
									if v668 {
										v670 = (((v209 as u64)) as *const u32).read_unaligned();
										v671 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v667, v76, splat(v670 as u32));
										v672 = (((v206 as u64)) as *const u32).read_unaligned();
										v673 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v667, v76, splat(v672 as u32));
										v675 = lda_u32(add64(v673, splat64(360u64 as u64)), v667);
										if2089b7461c2d26c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v667, v671, v675, v175, v592, v200);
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
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e7e77055bf8a2b0(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v29;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ee1c2cca0836353(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v58: R<1>;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, splat(a5 as u32));
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v46 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a0, splat(a1 as u32), a2, v30);
							v47 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a3, a4, v30);
							v49 = ne64(v46, v47);
							v50 = and_r(v42, v49);
							v51 = bsl_r(v50, splat(if false { u32::MAX } else { 0 }), v31);
							v52 = orr_r(v32, v50);
							v53 = bic_r(v42, v52);
							v54 = any(&v53);
							if v54 {
								v58 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v53, v58, v51, v52);
								continue 'l3;
							} else {
								(v35, v36) = (v52, v51);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = ic7996b7869a8f641(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ef92cc1d8a720cd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v126: u64;
	let mut v129: R<2>;
	let mut v152: u32;
	let mut v132: u32;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: u64;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v158: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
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
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v119 = v67.wrapping_add(8u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, splat(v120 as u32));
					v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v124 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, splat(v123 as u32));
					v126 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v129 = add64(v124, splat64(((((v126 as u32)) as u64)) as u64));
					if v101 {
						v152 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v152)) {
							v132 = 0u32;
							'l18: loop {
								v135 = (344u32.wrapping_add(4u32.wrapping_mul(v132)) as u64);
								v136 = add64(v121, splat64(v135 as u64));
								v138 = lda_u32(add64(v129, splat64(v135 as u64)), v100);
								sta_u32(v136, v100, v138);
								if v101 {
									v158 = v132.wrapping_add(1u32);
									if v101 {
										if ((v158 < v152)) {
											v132 = v158;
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
				v141 = (((v119 as u64)) as *const u32).read_unaligned();
				v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, splat(v141 as u32));
				v143 = (((v53 as u64)) as *const u64).read_unaligned();
				v144 = (((v119 as u64)) as *const u32).read_unaligned();
				v145 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v143, splat(v144 as u32));
				v147 = lda_u64(add64(v145, splat64(24u64 as u64)), v100);
				v148 = (l64(v142)[first(&v100)] as u64);
				v149 = (l64(v147)[first(&v100)] as u64);
				id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v148, v149);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `house_probe_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5efbe62f3da415aa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3cc68ecc43859449(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `src_diff`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f4d284bcf83b1fb(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: i32;
	let mut v11: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v38: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	'b3: {
		v2 = k;
		v7 = 0i32;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((v11 != 0u64)) {
			v15 = (((v11.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
			v16 = mul_r(splat(4u32 as u32), a1);
			v21 = ld_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v2, v16), 1);
			v38 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 80);
				v24 = fla(cx.fp as u64 + 6912, 4);
				v25 = fla(cx.fp as u64 + 7168, 1);
				v26 = fla(cx.fp as u64 + 9984, 80);
				v27 = (l64(v24)[first(&v2)] as u64);
				v29 = eq64(v24, splat64(v27 as u64));
				v30 = bic_r(v2, v29);
				v31 = (l64(v25)[first(&v2)] as u64);
				v33 = eq64(v25, splat64(v31 as u64));
				v34 = bic_r(v2, v33);
				v35 = orr_r(v30, v34);
				v36 = any(&v35);
				if v36 {
					i662d257d1eb65ff1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v2, splat64(a0 as u64), a1, v24, v25);
					v41 = fla(cx.fp as u64 + 29184, 80);
					cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v2, 80);
					break 'b6;
				} else {
					i3c726220571abb19(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v2, a0, a1, v27, v31);
					v45 = fla(cx.fp as u64 + 29184, 80);
					cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v2, 80);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 9984), iota(0), 80), &v2, 80);
			v49 = cne_r(ld_u8(((cx.fp as u64 + 7168)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
			v50 = v49;
			v51 = bic_r(v2, v50);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = fla(cx.fp as u64 + 7488, 80);
					v55 = cne_r(ld_u8(((cx.fp as u64 + 7488)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v56 = v55;
					v57 = and_r(v51, v56);
					v58 = bic_r(v51, v56);
					v59 = any(&v57);
					if v59 {
						v62 = ld_u64(((cx.fp as u64 + 7424)) as *const u8, iota(0), 80);
						v63 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 6912)) as *const u32).add(8 * r))));
						v64 = fla(cx.fp as u64 + 7468, 80);
						v65 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
						v66 = sub_r(v63, v65);
						v68 = lda_u64(add64(v62, splat64(600u64 as u64)), v57);
						v74 = lda_u32(add64(v62, add64(v68, cat_w(mul_r(splat(4u32 as u32), v66), R([vdupq_n_u32(0); 1])))), v57);
						v77 = v74;
						break 'b11;
					} else {
						v77 = splat(v7 as u32);
						break 'b11;
					}
				}
				v79 = bsl_r(v51, bsl_r(v58, splat((1i64 as i32) as u32), v77), splat((-1i64 as i32) as u32));
				v38 = v79;
				break 'b3;
			} else {
				v38 = splat((-1i64 as i32) as u32);
				break 'b3;
			}
		}
	}
	return v38;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fa5d5d31b5db49b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v18 as u32));
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v23 = (l64(v19)[first(&v2)] as u64);
		v25 = eq64(v19, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v19, v21);
			v30 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23, v21);
			v34 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v38 = (((v17 as u64)) as *const u32).read_unaligned();
		v39 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v38 as u32));
		v40 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v42 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v50 = fla(cx.fp as u64 + 39424, 208);
				cpy(at((cx.fp as u64 + 39424), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v47, 208);
				v52 = fla(cx.fp as u64 + 39608, 208);
				v53 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
				v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v47);
				v56 = add_r(v55, splat(8u32 as u32));
				v57 = fla(cx.fp as u64 + 25088, 216);
				v58 = (l64(v10)[first(&v47)] as u64);
				v60 = eq64(v10, splat64(v58 as u64));
				v61 = bic_r(v47, v60);
				v62 = any(&v61);
				if v62 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v10);
					v68 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v58);
					v72 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v75 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v76 = fla(cx.fp as u64 + 32000, 216);
				if v62 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v10);
					v79 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v58);
					v83 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			v87 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v88 = add_r(v75, v87);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v47, 64);
			v90 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v92 = lda_u32(add64(v90, splat64(4u64 as u64)), v47);
			v93 = mul_r(v88, v92);
			v95 = cgt_r(v56, v93);
			v96 = bic_r(v47, v95);
			v98 = bsl_r(v47, bsl_r(v96, v93, v56), splat(0u32 as u32));
			v65 = v98;
			break 'b8;
		} else {
			v65 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v65;
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fa806dd6d22f37e(cx: Cx) {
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
	i50027247c3d116bf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60167cb93b0e0c7f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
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
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v128: R<2>;
	let mut v130: u32;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v156: bool;
	let mut v167: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v244: bool;
	let mut v175: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v246: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v217: bool;
	let mut v261: bool;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v263: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v235: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v316: bool;
	let mut v310: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v359: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v355: R<1>;
	v10 = k;
	v40 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 40448);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v10, v99);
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
		v110 = and_r(v10, v109);
		v111 = bic_r(v10, v110);
		v112 = any(&v111);
		if v112 {
			'b15: {
				v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v111, v64, splat(v124 as u32));
				v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v128 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v111, v64, splat(v127 as u32));
				v130 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = lda_u32(add64(v128, splat64(320u64 as u64)), v111);
				if ((v132 == 4u32)) {
					v139 = lda_u32(add64(v128, splat64(352u64 as u64)), v111);
					v140 = ceq_r(v139, splat(0u32 as u32));
					v141 = v140;
					v142 = bic_r(v111, v141);
					v144 = lda_u32(add64(v128, splat64(356u64 as u64)), v142);
					v147 = orr_r(v140, cne_r(v144, splat(0u32 as u32)));
					v148 = and_r(v111, v147);
					v149 = orr_r(v110, v148);
					v150 = bic_r(v111, v149);
					v151 = any(&v150);
					if v151 {
						v159 = lda_u32(add64(v128, splat64(364u64 as u64)), v150);
						v161 = lda_u32(add64(v128, splat64(368u64 as u64)), v150);
						(v164, v165, v166) = (v150, splat(0u32 as u32), splat(v40 as u32));
						'l16: loop {
							v167 = any(&v164);
							if v167 {
								v170 = clt_r(v165, v134);
								v171 = and_r(v164, v170);
								v172 = any(&v171);
								if v172 {
									'b31: {
										v175 = mul_r(splat(8u32 as u32), v165);
										v180 = add64(v128, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v175, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
										v181 = lda_u32(v180, v171);
										v187 = lda_u32(add64(v128, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v175, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v171);
										v188 = cne_r(v187, splat(0u32 as u32));
										v189 = ceq_r(v159, splat(1u32 as u32));
										v191 = and_r(v189, ceq_r(v181, splat(1u32 as u32)));
										v192 = v191;
										v193 = and_r(v171, v192);
										v199 = lda_u32(add64(v128, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v175, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v193);
										v202 = and_r(v191, ceq_r(v199, v161));
										v203 = and_r(v171, v202);
										v204 = bic_r(v171, v202);
										v205 = any(&v203);
										if v205 {
											v208 = v188;
											v209 = and_r(v203, v208);
											v210 = bic_r(v203, v208);
											v212 = bsl_r(v210, splat(5u32 as u32), bsl_r(v209, splat(2u32 as u32), v166));
											sta_u32(v180, v203, v212);
											v216 = v212;
											break 'b31;
										} else {
											v216 = v166;
											break 'b31;
										}
									}
									'b41: {
										v217 = any(&v204);
										if v217 {
											v219 = ceq_r(v159, splat(2u32 as u32));
											v223 = and_r(and_r(v219, ceq_r(v181, splat(3u32 as u32))), v188);
											v224 = and_r(v204, v223);
											v225 = any(&v224);
											if v225 {
												sta_u32(v180, v224, splat(6u32 as u32));
												break 'b41;
											} else {
												break 'b41;
											}
										} else {
											break 'b41;
										}
									}
									v228 = bic_r(v171, v149);
									v229 = any(&v228);
									if v229 {
										v235 = bsl_r(v228, add_r(v165, splat(1u32 as u32)), v165);
										(v164, v165, v166) = (v228, v235, v216);
										continue 'l16;
									} else {
										(v154, v155) = (v150, v149);
										break 'b15;
									}
								} else {
									(v154, v155) = (v150, v149);
									break 'b15;
								}
							} else {
								(v154, v155) = (v150, v149);
								break 'b15;
							}
						}
					} else {
						(v154, v155) = (v150, v149);
						break 'b15;
					}
				} else {
					(v154, v155) = (v111, v110);
					break 'b15;
				}
			}
			v156 = any(&v154);
			if v156 {
				(v240, v241, v242, v243) = (v154, splat(0u32 as u32), splat(v40 as u32), splat64(0u64 as u64));
				'l21: loop {
					'b30: {
						v244 = any(&v240);
						if v244 {
							v251 = clt_r(v241, splat(8u32 as u32));
							v252 = and_r(v240, v251);
							v253 = any(&v252);
							if v253 {
								(v258, v259, v260) = (v252, splat(0u32 as u32), splat(0u32 as u32));
								'l32: loop {
									'b44: {
										v261 = any(&v258);
										if v261 {
											v273 = clt_r(v259, v134);
											v274 = and_r(v258, v273);
											v275 = any(&v274);
											if v275 {
												v278 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v274, v125, v128, v259, v130, v132);
												v280 = ceq_r(v278, v241);
												v281 = and_r(v274, v280);
												v283 = bsl_r(v281, add_r(v260, splat(1u32 as u32)), v260);
												v284 = bic_r(v274, v155);
												v285 = any(&v284);
												if v285 {
													v289 = bsl_r(v284, add_r(v259, splat(1u32 as u32)), v259);
													(v258, v259, v260) = (v284, v289, v283);
													continue 'l32;
												} else {
													v263 = v283;
													break 'b44;
												}
											} else {
												v263 = v260;
												break 'b44;
											}
										} else {
											v263 = v260;
											break 'b44;
										}
									}
									'b52: {
										v264 = bic_r(v252, v155);
										v266 = ceq_r(v263, splat(0u32 as u32));
										v267 = and_r(v264, v266);
										v268 = bic_r(v264, v267);
										v269 = bic_r(v268, v155);
										v270 = any(&v269);
										if v270 {
											v292 = add_r(splat(2u32 as u32), v241);
											v296 = ld_u32((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v269, v292), 4);
											v297 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v269, v64, v296);
											v298 = (words1(v263)[first(&v269)] as u32);
											v299 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v269, v297, v298);
											v301 = ceq_r(v299, splat(4294967295u32 as u32));
											v302 = and_r(v269, v301);
											v303 = bic_r(v269, v301);
											v305 = bsl_r(v303, v299, bsl_r(v302, splat(268435455u32 as u32), v242));
											(v312, v313, v314, v315) = (v269, splat(0u32 as u32), v305, v243);
											'l51: loop {
												v316 = any(&v312);
												if v316 {
													v319 = clt_r(v313, v134);
													v320 = and_r(v312, v319);
													v321 = any(&v320);
													if v321 {
														'b61: {
															v324 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v320, v125, v128, v313, v130, v132);
															v326 = cne_r(v324, v241);
															v327 = and_r(v320, v326);
															v328 = bic_r(v320, v327);
															v329 = bic_r(v328, v155);
															v330 = any(&v329);
															if v330 {
																sta_u32(add64(v128, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v313), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v329, v314);
																v341 = cne_r(v314, splat(268435455u32 as u32));
																v342 = and_r(v329, v341);
																v344 = bsl_r(v342, add_r(v314, splat(1u32 as u32)), v314);
																v346 = bsl_w(v342, add64(v315, splat64(1u64 as u64)), v315);
																(v349, v350) = (v344, v346);
																break 'b61;
															} else {
																(v349, v350) = (v314, v315);
																break 'b61;
															}
														}
														v351 = bic_r(v320, v155);
														v352 = any(&v351);
														if v352 {
															v355 = bsl_r(v351, add_r(v313, splat(1u32 as u32)), v313);
															(v312, v313, v314, v315) = (v351, v355, v349, v350);
															continue 'l51;
														} else {
															(v308, v309) = (v305, v350);
															break 'b52;
														}
													} else {
														(v308, v309) = (v305, v315);
														break 'b52;
													}
												} else {
													(v308, v309) = (v305, v315);
													break 'b52;
												}
											}
										} else {
											(v308, v309) = (v242, v243);
											break 'b52;
										}
									}
									v310 = any(&v264);
									if v310 {
										v359 = bsl_r(v264, add_r(v241, splat(1u32 as u32)), v241);
										(v240, v241, v242, v243) = (v264, v359, v308, v309);
										continue 'l21;
									} else {
										v246 = v309;
										break 'b30;
									}
								}
							} else {
								v246 = v243;
								break 'b30;
							}
						} else {
							v246 = v243;
							break 'b30;
						}
					}
					v247 = bic_r(v154, v155);
					v248 = any(&v247);
					if v248 {
						v362 = add64(v128, splat64(344u64 as u64));
						v363 = lda_u64(v362, v247);
						sta_u64(v362, v247, add64(v363, v246));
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
	}
}

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6072c31629b01805(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i426f102f728dfb5a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i609fa4cc07c92271(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v88: u64;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: u32;
	v1 = k;
	v12 = (l64(a0)[first(&v1)] as u64);
	v14 = eq64(a0, splat64(v12 as u64));
	v15 = bic_r(v1, v14);
	v16 = (l64(a1)[first(&v1)] as u64);
	v18 = eq64(a1, splat64(v16 as u64));
	v19 = bic_r(v1, v18);
	v20 = orr_r(v15, v19);
	v21 = (l64(a2)[first(&v1)] as u64);
	v23 = eq64(a2, splat64(v21 as u64));
	v24 = bic_r(v1, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a3)[first(&v1)] as u64);
	v28 = eq64(a3, splat64(v26 as u64));
	v29 = bic_r(v1, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		'b5: {
			v33 = fla(cx.fp as u64 + 12544, 24);
			v34 = fla(cx.fp as u64 + 13312, 24);
			v35 = any(&v19);
			if v35 {
				ifafab74a93c61f81(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
				v40 = fla(cx.fp as u64 + 19456, 24);
				cpy(at((cx.fp as u64 + 13312), iota(0), 24), at((cx.fp as u64 + 19456), iota(0), 24), &v1, 24);
				break 'b5;
			} else {
				ic98096a45308656e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, v16, a4);
				v44 = fla(cx.fp as u64 + 19456, 24);
				cpy(at((cx.fp as u64 + 13312), iota(0), 24), at((cx.fp as u64 + 19456), iota(0), 24), &v1, 24);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 12544), iota(0), 24), at((cx.fp as u64 + 13312), iota(0), 24), &v1, 24);
		v48 = fla(cx.fp as u64 + 14080, 48);
		zro(at((cx.fp as u64 + 14080), iota(0), 48), &v1, 48);
		v50 = ld_u32(((cx.fp as u64 + 12544)) as *const u8, iota(0), 24);
		v51 = i0759434910c54d79(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v50);
		{ let i = words1(iota(0)); stj_u64(v1, v51, |j| (((cx.fp as u64 + 14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v53 = fla(cx.fp as u64 + 14088, 48);
		v54 = fla(cx.fp as u64 + 12548, 24);
		v55 = ld_u32(((cx.fp as u64 + 12548)) as *const u8, iota(0), 24);
		v56 = id90ddbae59018860(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v55);
		v57 = ld_u32(((cx.fp as u64 + 12544)) as *const u8, iota(0), 24);
		v58 = id90ddbae59018860(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v57);
		{ let i = words1(iota(0)); stj_u64(v1, sub64(v56, v58), |j| (((cx.fp as u64 + 14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v62 = fla(cx.fp as u64 + 14096, 48);
		v63 = fla(cx.fp as u64 + 12556, 24);
		v64 = ld_u32(((cx.fp as u64 + 12556)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u64(v1, cat_w(v64, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v67 = fla(cx.fp as u64 + 14104, 48);
		v68 = fla(cx.fp as u64 + 12560, 24);
		v69 = ld_u32(((cx.fp as u64 + 12560)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u64(v1, cat_w(v69, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v72 = fla(cx.fp as u64 + 14112, 48);
		v73 = fla(cx.fp as u64 + 12552, 24);
		v74 = ld_u32(((cx.fp as u64 + 12552)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u64(v1, cat_w(v74, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v77 = fla(cx.fp as u64 + 14120, 48);
		v78 = fla(cx.fp as u64 + 12564, 24);
		v79 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u64(v1, cat_w(v79, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v83 = 0u32;
		'l6: loop {
			v85 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
			v86 = lo::<1, 2>(v85);
			v88 = ((v83 as u64)).wrapping_mul(8u64);
			v90 = ld_u64(((cx.fp as u64 + 14080).wrapping_add((v88 as u64))) as *const u8, iota(0), 48);
			v91 = add_r(v86, splat(40u32 as u32));
			v93 = i0d8180343098f7c9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a3, v91, a4, v83, v90);
			v94 = any(&v1);
			if v94 {
				v96 = v83.wrapping_add(1u32);
				if v94 {
					if ((v96 < 6u32)) {
						v83 = v96;
						continue 'l6;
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
		i35908e5fd9f15d67(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, v26, a4);
		return ;
	}
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60d3954f97931ab3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i40adec6857c6afa0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i137ca2f7cf796877(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

