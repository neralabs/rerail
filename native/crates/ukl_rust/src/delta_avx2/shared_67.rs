//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c5f88a3fcef6e24(cx: Cx) {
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
	ib0b089a441cd0972(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c650274aed84a38(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v87: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u32;
	let mut v180: R<2>;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v187: u64;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v209: R<2>;
	v10 = k;
	v52 = (l64(a3)[first(&v10)] as u64);
	v54 = eq64(a3, splat64(v52 as u64));
	v55 = bic_r(v10, v54);
	v56 = any(&v55);
	if v56 {
		v58 = (cx.fp as u64 + 7936);
		v59 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v61 = (cx.fp as u64 + 41472);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
		{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
		v64 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v10, v66);
		v68 = bic_r(v10, v67);
		v69 = any(&v68);
		if v69 {
			'b7: {
				v73 = (words1(v64)[first(&v68)] as u32);
				v74 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v68, a5, a3, v73);
				v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v68);
				v81 = bsl_w(v68, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v64, v76), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v83 = lda_u32(add64(a3, splat64(16u64 as u64)), v68);
				v87 = bsl_w(v68, add64(splat64(a2 as u64), cat_w(mul_r(v64, v83), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v93 = mul64(cat_w(mul_r(v64, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v95 = bsl_w(v68, add64(splat64(a4 as u64), v93), splat64(a4 as u64));
				v97 = bsl_w(v68, add64(splat64(a5 as u64), v93), splat64(a5 as u64));
				v100 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(8u32 as u32)), a28);
				v101 = lda_u32(a3, v68);
				v106 = lda_u32(add64(v95, mul64(cat_w(add_r(splat(0u32 as u32), v101), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v68);
				v107 = cge_r(v100, v106);
				v108 = v107;
				v109 = bic_r(v68, v108);
				v110 = any(&v109);
				if v110 {
					v114 = lda_u32(add64(v97, splat64(360u64 as u64)), v109);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = bic_r(v109, v116);
					v119 = lda_u32(add64(v97, splat64(364u64 as u64)), v117);
					v122 = bsl_r(v109, orr_r(v115, cne_r(v119, splat(0u32 as u32))), v107);
					v125 = v122;
					break 'b7;
				} else {
					v125 = v107;
					break 'b7;
				}
			}
			v126 = v125;
			v127 = and_r(v68, v126);
			v128 = orr_r(v67, v127);
			v129 = bic_r(v68, v128);
			v130 = any(&v129);
			if v130 {
				v133 = lda_u32(add64(v81, splat64(0u64 as u64)), v129);
				v134 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v133);
				v136 = lda_u32(add64(v81, splat64(4u64 as u64)), v129);
				v137 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v136);
				v138 = add64(v81, splat64(20u64 as u64));
				v139 = lda_u32(v138, v129);
				v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v139);
				v141 = lda_u32(v87, v129);
				v142 = (words1(v141)[first(&v129)] as u32);
				v143 = i05b49dd6d433665e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v134, v140, v137, v100, v142, 1u32);
				v145 = ceq_r(v143, splat(4294967295u32 as u32));
				v146 = and_r(v129, v145);
				v147 = orr_r(v128, v146);
				v148 = bic_r(v129, v147);
				v149 = any(&v148);
				if v149 {
					'b14: {
						v152 = fla(cx.fp as u64 + 20736, 48);
						v153 = add64(v81, splat64(24u64 as u64));
						v154 = lda_u32(v153, v148);
						v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v154);
						v157 = lda_u32(add64(v81, splat64(64u64 as u64)), v148);
						v158 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v157);
						v160 = lda_u32(add64(v87, splat64(12u64 as u64)), v148);
						v162 = lda_u32(add64(v87, splat64(8u64 as u64)), v148);
						v163 = fla(cx.fp as u64 + 22272, 48);
						v164 = (l64(v155)[first(&v148)] as u64);
						v166 = eq64(v155, splat64(v164 as u64));
						v167 = bic_r(v148, v166);
						v168 = (l64(v158)[first(&v148)] as u64);
						v170 = eq64(v158, splat64(v168 as u64));
						v171 = bic_r(v148, v170);
						v172 = orr_r(v167, v171);
						v173 = any(&v172);
						if v173 {
							v176 = (l64(v81)[first(&v148)] as u64);
							v177 = (words1(v160)[first(&v148)] as u32);
							v178 = (words1(v162)[first(&v148)] as u32);
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v176, v155, v158, 8u32, v177, v178);
							v180 = fla(cx.fp as u64 + 27648, 48);
							cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v148, 48);
							break 'b14;
						} else {
							v183 = (l64(v81)[first(&v148)] as u64);
							v184 = (words1(v160)[first(&v148)] as u32);
							v185 = (words1(v162)[first(&v148)] as u32);
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v183, v164, v168, 8u32, v184, v185);
							v187 = (cx.fp as u64 + 27648);
							cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v187 as u64); 8], &v148, 48);
							break 'b14;
						}
					}
					cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v148, 48);
					v192 = lda_u32(add64(v81, splat64(8u64 as u64)), v148);
					v193 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v192);
					v195 = lda_u32(add64(v81, splat64(12u64 as u64)), v148);
					v196 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v195);
					v197 = lda_u32(v138, v148);
					v198 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v197);
					v199 = lda_u32(v153, v148);
					v200 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v199);
					v201 = i7a5b172ebfdc81d0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, splat64(v58 as u64), v134, v193, v196, v198, v200, v152, v137, v100, v143, 1u32);
					v203 = lda_u32(add64(v137, splat64(324u64 as u64)), v148);
					v209 = add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v203, v100), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
					sta_u32(v209, v148, orr_r(splat(268435456u32 as u32), v201));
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
		ied37d7d1af030e58(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v52, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `fx_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c6ce3088f4cca0c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `po_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cda7d07c573549e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v28: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			v20 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
			v22 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
			v24 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
			v25 = i21b52943e79338de(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v22, v24, a2);
			v26 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v20, v25, splat(5u32 as u32));
			v30 = v26;
			break 'b3;
		} else {
			v28 = i74c19af56df9446a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `wave_join_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d164959de89d569(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v7 = k;
	v37 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v82, v83, v84) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v124 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v58, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v125 = bsl_r(v58, v124, v83);
								v127 = bsl_r(v58, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								(v112, v113) = (v127, v125);
								break 'b18;
							} else {
								(v112, v113) = (splat(if v98 { u32::MAX } else { 0 }), v83);
								break 'b18;
							}
						}
						'b22: {
							v114 = v112;
							v115 = and_r(v58, v114);
							v116 = any(&v115);
							if v116 {
								v132 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v58, v114);
							if v116 {
								v143 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v115, 176);
								v147 = (((v143.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v148 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v144, splat(v147 as u32));
								v150 = lda_u32(add64(v148, splat64(320u64 as u64)), v115);
								v151 = bsl_r(v115, v150, v84);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v84;
								break 'b25;
							}
						}
						v155 = bsl_r(v138, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v91, a3, v156);
						if v59 {
							v159 = v82.wrapping_add(1u32);
							if v59 {
								if ((v159 < v46)) {
									(v82, v83, v84) = (v159, v113, v155);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d3b75f757adcf0e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `plan_order_patterns_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d671cb2ab97eb67(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
		i3e78c4c39378c7dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e09bb6074c61e20(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32, a6: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: bool;
	let mut v24: i32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v133: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	'b5: {
		v3 = k;
		v15 = false;
		v24 = 0i32;
		v26 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v29 = a0.wrapping_add(208u64);
		v30 = fla(cx.fp as u64 + 13312, 48);
		cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v29 as u64); 8], &v3, 48);
		v32 = fla(cx.fp as u64 + 13356, 48);
		v33 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
		v34 = ceq_r(v33, splat(2u32 as u32));
		v35 = v34;
		v36 = and_r(v3, v35);
		v37 = fla(cx.fp as u64 + 13348, 48);
		v38 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
		v40 = and_r(v34, ceq_r(v38, splat(1u32 as u32)));
		v41 = v40;
		v42 = and_r(v3, v41);
		v43 = fla(cx.fp as u64 + 13344, 48);
		v44 = ld_u32(((cx.fp as u64 + 13344)) as *const u8, iota(0), 48);
		v47 = and_r(v40, cne_r(v44, splat(0u32 as u32)));
		v48 = and_r(v3, v47);
		v49 = bic_r(v3, v48);
		v50 = any(&v49);
		if v50 {
			v52 = fla(cx.fp as u64 + 10496, 4);
			{ let i = words1(iota(0)); stj_u32(v49, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v54 = i7d947723b8842a62(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v49, splat64(a0 as u64), a1, a2, v52);
			v56 = ceq_r(v54, splat(4294967295u32 as u32));
			v57 = and_r(v49, v56);
			v58 = orr_r(v48, v57);
			v59 = bic_r(v49, v58);
			v60 = any(&v59);
			if v60 {
				v65 = fla(cx.fp as u64 + 18944, 48);
				cpy(at((cx.fp as u64 + 18944), iota(0), 48), [(v29 as u64); 8], &v59, 48);
				v67 = ld_u64(((cx.fp as u64 + 18944)) as *const u8, iota(0), 48);
				v68 = fla(cx.fp as u64 + 18968, 48);
				v69 = ld_u32(((cx.fp as u64 + 18968)) as *const u8, iota(0), 48);
				v74 = lda_u32(add64(v67, mul64(cat_w(add_r(v69, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v75 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v59, a0, v74);
				v77 = lda_u32(add64(v75, splat64(344u64 as u64)), v59);
				v78 = sub_r(v77, splat(1u32 as u32));
				v79 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v59, a0);
				v82 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v59, v54), 1);
				(v85, v86, v87, v88, v89, v90, v91) = (v59, v82, splat(v24 as u32), v58, splat(if v15 { u32::MAX } else { 0 }), a6, a6);
				'l6: loop {
					'b11: {
						v92 = any(&v85);
						if v92 {
							v101 = cne_r(v86, splat(0u32 as u32));
							v102 = and_r(v85, v101);
							v103 = any(&v102);
							if v103 {
								'b16: {
									v106 = sub_r(v86, splat(1u32 as u32));
									v107 = i86009055df2966fa(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v102, splat64(a0 as u64), a1, v75, v106);
									v108 = v107;
									v109 = and_r(v102, v108);
									v110 = any(&v109);
									if v110 {
										if ((v79 != 0u64)) {
											{ let b = bits(&v109); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v79.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v117 = lda_u64(add64(v75, splat64(600u64 as u64)), v102);
									v118 = mul_r(splat(4u32 as u32), v106);
									v123 = lda_u32(add64(v75, add64(v117, cat_w(v118, R([vdupq_n_u32(0); 1])))), v102);
									v124 = bsl_r(v102, v123, v87);
									v126 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v124.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v127 = and_r(v102, v126);
									v128 = bic_r(v102, v127);
									v129 = bic_r(v128, v88);
									v130 = any(&v129);
									if v130 {
										'b22: {
											cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v29 as u64); 8], &v129, 48);
											v137 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
											v138 = ceq_r(v137, splat(4u32 as u32));
											v139 = v138;
											v140 = and_r(v129, v139);
											v141 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
											v144 = bsl_r(v129, and_r(v138, ceq_r(v141, splat(1u32 as u32))), v89);
											v145 = v144;
											v146 = and_r(v129, v145);
											v147 = any(&v146);
											if v147 {
												v157 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v146, v75, v106, v78);
												v160 = bsl_r(v146, lt64s(splat64(((v28 as i64)) as u64), v157), v144);
												v163 = v160;
												break 'b22;
											} else {
												v163 = v144;
												break 'b22;
											}
										}
										v164 = v163;
										v165 = and_r(v129, v164);
										v166 = orr_r(v127, v165);
										v167 = bic_r(v129, v166);
										v168 = bic_r(v167, v88);
										v169 = any(&v168);
										if v169 {
											v171 = i4f4d7e2d0469adf5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v168, splat64(a0 as u64), a1, v75, v106);
											v173 = ceq_r(v171, R([vdupq_n_u32(0); 1]));
											v174 = and_r(v168, v173);
											v175 = orr_r(v166, v174);
											v176 = bic_r(v168, v175);
											v177 = bic_r(v176, v88);
											v178 = any(&v177);
											if v178 {
												v182 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v177, splat64(a0 as u64), a1, orr_r(v106, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), splat(a5 as u32), v90);
												v183 = bsl_r(v177, v182, v90);
												if a3 {
													v186 = bsl_r(v177, v182, v91);
													v187 = orr_r(v88, v177);
													(v150, v151, v152, v153) = (v187, v144, v183, v186);
													break 'b21;
												} else {
													(v150, v151, v152, v153) = (v88, v144, v183, v91);
													break 'b21;
												}
											} else {
												(v150, v151, v152, v153) = (v88, v144, v90, v91);
												break 'b21;
											}
										} else {
											(v150, v151, v152, v153) = (v88, v144, v90, v91);
											break 'b21;
										}
									} else {
										(v150, v151, v152, v153) = (v88, v89, v90, v91);
										break 'b21;
									}
								}
								v154 = bic_r(v102, v150);
								v155 = any(&v154);
								if v155 {
									v190 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10496)) as *const u32).add(8 * r))));
									v191 = add_r(v190, v118);
									v194 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v154, v191), 1);
									v195 = bsl_r(v154, v194, v86);
									(v85, v86, v87, v88, v89, v90, v91) = (v154, v195, v124, v150, v151, v152, v153);
									continue 'l6;
								} else {
									(v94, v95, v96) = (v150, v152, v153);
									break 'b11;
								}
							} else {
								(v94, v95, v96) = (v88, v90, v91);
								break 'b11;
							}
						} else {
							(v94, v95, v96) = (v88, v90, v91);
							break 'b11;
						}
					}
					v97 = bic_r(v59, v94);
					v98 = bsl_r(v97, v95, v96);
					v63 = v98;
					break 'b5;
				}
			} else {
				v63 = a6;
				break 'b5;
			}
		} else {
			v63 = a6;
			break 'b5;
		}
	}
	return v63;
}

/// `ch_derived`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e3fb82d5be83e50(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: bool;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v19: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	'b3: {
		v2 = k;
		v7 = false;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v19 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v17 = i20b5e8af0f922145(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, v13);
			(v21, v22, v23, v24) = (v2, splat(0u32 as u32), splat(if v7 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v25 = any(&v21);
					if v25 {
						v33 = clt_r(v22, v17);
						v34 = and_r(v21, v33);
						v35 = any(&v34);
						if v35 {
							'b12: {
								v38 = ifa4d937064114542(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, a0, v13, v22);
								v39 = v38;
								v40 = and_r(v34, v39);
								v41 = any(&v40);
								if v41 {
									v44 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v40, a0, v13, v22, 2u32);
									v46 = bsl_r(v40, eq64(v44, a1), v38);
									v49 = v46;
									break 'b12;
								} else {
									v49 = v38;
									break 'b12;
								}
							}
							v50 = v49;
							v51 = and_r(v34, v50);
							v52 = bsl_r(v51, splat(if true { u32::MAX } else { 0 }), v23);
							v53 = orr_r(v24, v51);
							v54 = bic_r(v34, v53);
							v55 = any(&v54);
							if v55 {
								v58 = bsl_r(v54, add_r(v22, splat(1u32 as u32)), v22);
								(v21, v22, v23, v24) = (v54, v58, v52, v53);
								continue 'l4;
							} else {
								(v27, v28) = (v53, v52);
								break 'b9;
							}
						} else {
							(v27, v28) = (v24, v23);
							break 'b9;
						}
					} else {
						(v27, v28) = (v24, v23);
						break 'b9;
					}
				}
				v29 = bic_r(v2, v27);
				v30 = bsl_r(v29, splat(if false { u32::MAX } else { 0 }), v28);
				v19 = v30;
				break 'b3;
			}
		}
	}
	return v19;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e52b72447481e56(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v6: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v60: R<1>;
	let mut v65: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u64;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, splat(0u32 as u32), splat64(0u64 as u64), splat64(v6 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v36 = clt_r(v24, splat(64u32 as u32));
						v37 = and_r(v23, v36);
						v38 = any(&v37);
						if v38 {
							v41 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v37, a0);
							v42 = v41;
							v44 = cat_w(and_r(v42, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
							v48 = bsl_w(v37, orr_r(v25, shlv64(v44, and_r(lo::<1, 2>(cat_w(v24, R([vdupq_n_u32(0); 1]))), splat(63)))), v25);
							v51 = ceq_r(and_r(v42, splat(128u32 as u32)), splat(0u32 as u32));
							v52 = and_r(v37, v51);
							v53 = bsl_w(v52, v48, v26);
							v54 = orr_r(v27, v52);
							v55 = bic_r(v37, v54);
							v56 = any(&v55);
							if v56 {
								v60 = bsl_r(v55, add_r(v24, splat(7u32 as u32)), v24);
								(v23, v24, v25, v26, v27) = (v55, v60, v48, v53, v54);
								continue 'l3;
							} else {
								(v30, v31) = (v54, v53);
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
				v32 = bic_r(v2, v30);
				v33 = any(&v32);
				if v33 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v32, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v65 = bsl_w(v32, splat64(0u64 as u64), v31);
					v21 = v65;
					break 'b4;
				} else {
					v21 = v31;
					break 'b4;
				}
			}
		} else {
			v19 = i8c5cab0c36f87b87(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `po_colset`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e9b3ea99df132b5(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	'b4: {
		v1 = k;
		v9 = (l64(a2)[first(&v1)] as u64);
		v11 = eq64(a2, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			sta_u32(a2, v1, splat(0u32 as u32));
			(v21, v22, v23) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v26 = clt_r(v22, a0);
					v29 = and_r(v26, clt_r(v22, splat(16u32 as u32)));
					v30 = and_r(v21, v29);
					v31 = any(&v30);
					if v31 {
						'b11: {
							v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v38 = and_r(v30, v37);
							v39 = any(&v38);
							if v39 {
								v42 = cat_w(v22, R([vdupq_n_u32(0); 1]));
								v43 = lda_u32(a2, v38);
								v48 = bsl_w(v38, orr_r(v23, shlv64(v42, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v43), R([vdupq_n_u32(0); 1]))), splat(63)))), v23);
								v49 = lda_u32(a2, v38);
								sta_u32(a2, v38, add_r(v49, splat(1u32 as u32)));
								v54 = v48;
								break 'b11;
							} else {
								v54 = v23;
								break 'b11;
							}
						}
						if v31 {
							v57 = bsl_r(v30, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23) = (v30, v57, v54);
							continue 'l3;
						} else {
							v19 = v54;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i7a8aa36869b2655d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, a1, v9);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e9d2664626e351f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: u64;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v242: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<2>;
	let mut v259: u64;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: u64;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v272: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	v7 = k;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7936);
		v52 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 100864);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v57 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, a27);
		v59 = ceq_r(v57, splat(4294967295u32 as u32));
		v60 = and_r(v7, v59);
		v61 = bic_r(v7, v60);
		v62 = any(&v61);
		if v62 {
			'b7: {
				v66 = (words1(v57)[first(&v61)] as u32);
				v67 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v61, a5, a3, v66);
				v69 = lda_u32(add64(a3, splat64(12u64 as u64)), v61);
				v74 = bsl_w(v61, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v57, v69), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v76 = lda_u32(add64(a3, splat64(16u64 as u64)), v61);
				v80 = bsl_w(v61, add64(splat64(a2 as u64), cat_w(mul_r(v57, v76), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v86 = mul64(cat_w(mul_r(v57, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v88 = bsl_w(v61, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v61, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v67), splat(8u32 as u32)), a28);
				v94 = lda_u32(a3, v61);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v61);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v61, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v61, v119);
			v121 = orr_r(v60, v120);
			v122 = bic_r(v61, v121);
			v123 = any(&v122);
			if v123 {
				'b12: {
					v125 = fla(cx.fp as u64 + 19968, 216);
					v126 = fla(cx.fp as u64 + 26880, 216);
					v127 = (l64(v74)[first(&v122)] as u64);
					v128 = (l64(v80)[first(&v122)] as u64);
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v51, v127, v128, false);
					v130 = fla(cx.fp as u64 + 103936, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 103936), iota(0), 216), &v122, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v122, 216);
					v133 = fla(cx.fp as u64 + 33792, 64);
					v134 = add64(v74, splat64(4u64 as u64));
					v135 = lda_u32(v134, v122);
					v136 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v51, v135);
					v137 = fla(cx.fp as u64 + 20180, 216);
					v138 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v139 = fla(cx.fp as u64 + 35840, 64);
					v140 = (l64(v136)[first(&v122)] as u64);
					v142 = eq64(v136, splat64(v140 as u64));
					v143 = bic_r(v122, v142);
					v144 = any(&v143);
					if v144 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v136, v138);
						v148 = fla(cx.fp as u64 + 87040, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v122, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v140, v138);
						v152 = fla(cx.fp as u64 + 87040, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v122, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v122, 64);
					v156 = lda_u32(v134, v122);
					v157 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v51, v156);
					v158 = fla(cx.fp as u64 + 38144, 104);
					v160 = lda_u32(add64(v74, splat64(8u64 as u64)), v122);
					v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v51, v160);
					v162 = fla(cx.fp as u64 + 83968, 64);
					cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v122, 64);
					v164 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
					v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v122);
					v167 = fla(cx.fp as u64 + 41472, 104);
					v168 = (l64(v161)[first(&v122)] as u64);
					v170 = eq64(v161, splat64(v168 as u64));
					v171 = bic_r(v122, v170);
					v172 = (l64(v125)[first(&v122)] as u64);
					v174 = eq64(v125, splat64(v172 as u64));
					v175 = bic_r(v122, v174);
					v176 = orr_r(v171, v175);
					v177 = any(&v176);
					if v177 {
						if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v161, v125, v166);
						v180 = fla(cx.fp as u64 + 110080, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v122, 104);
						break 'b15;
					} else {
						ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v168, v172, v166);
						v184 = fla(cx.fp as u64 + 110080, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v122, 104);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v122, 104);
					v188 = fla(cx.fp as u64 + 83968, 216);
					cpy(at((cx.fp as u64 + 83968), iota(0), 216), at((cx.fp as u64 + 19968), iota(0), 216), &v122, 216);
					v190 = fla(cx.fp as u64 + 84152, 216);
					v191 = ld_u64(((cx.fp as u64 + 84152)) as *const u8, iota(0), 216);
					v193 = lda_u32(add64(v191, splat64(0u64 as u64)), v122);
					v196 = clt_r(v93, add_r(v193, splat(8u32 as u32)));
					v197 = and_r(v122, v196);
					v198 = any(&v197);
					if v198 {
						'b21: {
							v200 = fla(cx.fp as u64 + 44800, 288);
							v201 = (l64(v125)[first(&v197)] as u64);
							v203 = eq64(v125, splat64(v201 as u64));
							v204 = bic_r(v197, v203);
							v205 = (l64(v157)[first(&v197)] as u64);
							v207 = eq64(v157, splat64(v205 as u64));
							v208 = bic_r(v197, v207);
							v209 = orr_r(v204, v208);
							v210 = any(&v209);
							if v210 {
								i14b86ea956d4d611(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v197, v125, v157);
								v217 = fla(cx.fp as u64 + 109056, 288);
								cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v197, 288);
								break 'b21;
							} else {
								icc6e3a4e719ce27f(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v197, v201, v205);
								v221 = fla(cx.fp as u64 + 109056, 288);
								cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v197, 288);
								break 'b21;
							}
						}
						i115907c4d0df0cc0(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v197, v157, v158, v200, v93);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					v213 = fla(cx.fp as u64 + 54016, 216);
					v214 = any(&v175);
					if v214 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v125);
						v227 = fla(cx.fp as u64 + 99840, 216);
						cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v122, 216);
						break 'b24;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v172);
						v231 = fla(cx.fp as u64 + 99840, 216);
						cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v122, 216);
						break 'b24;
					}
				}
				'b27: {
					v234 = ld_u32(((cx.fp as u64 + 54016)) as *const u8, iota(0), 216);
					v235 = fla(cx.fp as u64 + 60928, 216);
					if v214 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v125);
						v238 = fla(cx.fp as u64 + 99840, 216);
						cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v122, 216);
						break 'b27;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v172);
						v242 = fla(cx.fp as u64 + 99840, 216);
						cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v122, 216);
						break 'b27;
					}
				}
				v246 = ld_u32(((cx.fp as u64 + 60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v247 = add_r(v234, v246);
				cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v122, 64);
				v249 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
				v251 = lda_u32(add64(v249, splat64(4u64 as u64)), v122);
				v254 = clt_r(v93, mul_r(v247, v251));
				v255 = and_r(v122, v254);
				v256 = any(&v255);
				if v256 {
					'b32: {
						v258 = fla(cx.fp as u64 + 67840, 480);
						v259 = (l64(v125)[first(&v255)] as u64);
						v261 = eq64(v125, splat64(v259 as u64));
						v262 = bic_r(v255, v261);
						v263 = (l64(v157)[first(&v255)] as u64);
						v265 = eq64(v157, splat64(v263 as u64));
						v266 = bic_r(v255, v265);
						v267 = orr_r(v262, v266);
						v268 = any(&v267);
						if v268 {
							i1ded93c931ee16fd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v255, v125, v157);
							v272 = fla(cx.fp as u64 + 121344, 480);
							cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v255, 480);
							break 'b32;
						} else {
							i73854fd3e995eb4b(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v255, v259, v263);
							v276 = fla(cx.fp as u64 + 121344, 480);
							cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v255, 480);
							break 'b32;
						}
					}
					v279 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v280 = fla(cx.fp as u64 + 38168, 104);
					v281 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
					v282 = fla(cx.fp as u64 + 38172, 104);
					v283 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
					v285 = lda_u32(add64(v279, splat64(36u64 as u64)), v255);
					v287 = cne_r(v285, splat(0u32 as u32));
					v288 = bic_r(v255, v287);
					ideb2a56922552f7a(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v255, v157, v158, v258, bsl_r(v288, v281, v283), v93);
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
		i49a217337f79503d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `ix_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ebf4c75820cf63d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v36: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
			v22 = add_r(v21, splat(112u32 as u32));
			v25 = cat_w(and_r(v22, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v28 = lda_u32(add64(a0, cat_w(v22, R([vdupq_n_u32(0); 1]))), v2);
			v32 = lo::<1, 2>(add64(v25, mul64(sx64(v28), splat64((8i64 as i64) as u64))));
			v34 = add_r(v32, mul_r(a2, splat(120u32 as u32)));
			v38 = v34;
			break 'b3;
		} else {
			v36 = i6c5cb54ebb77cc1d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f0256fdf38f28ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v199: u32;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v210: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v195: R<1>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v216: u32;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v362: u64;
	let mut v363: R<2>;
	let mut v364: u64;
	let mut v313: u32;
	let mut v314: R<1>;
	let mut v319: R<1>;
	let mut v321: R<2>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v332: bool;
	let mut v351: R<1>;
	let mut v334: u32;
	let mut v335: R<1>;
	let mut v340: R<1>;
	let mut v342: R<2>;
	let mut v347: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 41984);
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v132 = 4u32.wrapping_add(v131);
			v133 = (((v80 as u64)) as *const u32).read_unaligned();
			(v136, v137, v138, v139, v140, v141, v142) = (v110, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v143 = any(&v136);
					if v143 {
						v150 = clt_r(v137, splat(v129 as u32));
						v151 = and_r(v136, v150);
						v152 = any(&v151);
						if v152 {
							'b21: {
								v156 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v157 = bsl_r(v151, splat(v156 as u32), v138);
								v162 = bsl_r(v151, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v157, v137), splat(3u32 as u32)))), v139);
								v165 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v151, v162), 1);
								v168 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
								v169 = and_r(v151, v168);
								v170 = bic_r(v151, v169);
								v171 = bic_r(v170, v109);
								v172 = any(&v171);
								if v172 {
									v175 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v171, splat64(v124 as u64), splat64(v127 as u64), v137, v133);
									v176 = v175;
									v177 = and_r(v171, v176);
									v178 = bic_r(v171, v176);
									v179 = and_r(v165, splat(268435455u32 as u32));
									v181 = bsl_r(v177, add_r(v140, v179), v140);
									v183 = bsl_r(v178, add_r(v141, v179), v141);
									v185 = bsl_r(v178, add_r(v142, splat(1u32 as u32)), v142);
									(v188, v189, v190) = (v181, v183, v185);
									break 'b21;
								} else {
									(v188, v189, v190) = (v140, v141, v142);
									break 'b21;
								}
							}
							v191 = bic_r(v151, v109);
							v192 = any(&v191);
							if v192 {
								v195 = bsl_r(v191, add_r(v137, splat(1u32 as u32)), v137);
								(v136, v137, v138, v139, v140, v141, v142) = (v191, v195, v157, v162, v188, v189, v190);
								continue 'l11;
							} else {
								(v145, v146, v147) = (v189, v188, v190);
								break 'b16;
							}
						} else {
							(v145, v146, v147) = (v141, v140, v142);
							break 'b16;
						}
					} else {
						(v145, v146, v147) = (v141, v140, v142);
						break 'b16;
					}
				}
				if v111 {
					'b26: {
						v199 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v199 != 0u32)) {
							v210 = 0u32;
							break 'b26;
						} else {
							v205 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v205);
							v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v210 = v208;
							break 'b26;
						}
					}
					v211 = v77.wrapping_add(28u64);
					v212 = (((v211 as u64)) as *const u32).read_unaligned();
					v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v212);
					v215 = (((v213.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v216 = 4u32.wrapping_mul(v132);
					v221 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v88, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v216 as u32), add_r(splat(v210 as u32), v145))), R([vdupq_n_u32(0); 1])));
					v223 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
					v224 = and_r(v110, v223);
					v225 = orr_r(v109, v224);
					v226 = bic_r(v110, v225);
					v227 = any(&v226);
					if v227 {
						v233 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v226, v88, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v216 as u32), add_r(splat(v215 as u32), v146))), R([vdupq_n_u32(0); 1])));
						v235 = ceq_r(v233, R([vdupq_n_u32(0); 1]));
						v236 = and_r(v226, v235);
						v237 = orr_r(v225, v236);
						v238 = bic_r(v226, v237);
						v239 = any(&v238);
						if v239 {
							v243 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
							v244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v243);
							i4269fbcdd19f0c9e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v124, v127, v244, v129, v133, 1u32);
							v247 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v247);
							v249 = (((v211 as u64)) as *const u32).read_unaligned();
							v250 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v249);
							v252 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v253 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v252);
							(v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v238, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v215 as u32), splat(v43 as u32), splat(v43 as u32), splat(v210 as u32));
							'l31: loop {
								'b36: {
									v266 = any(&v256);
									if v266 {
										v272 = clt_r(v257, splat(v129 as u32));
										v273 = and_r(v256, v272);
										v274 = any(&v273);
										if v274 {
											'b43: {
												v277 = v127.wrapping_add(324u64);
												v278 = (((v277 as u64)) as *const u32).read_unaligned();
												v279 = bsl_r(v273, splat(v278 as u32), v258);
												v284 = bsl_r(v273, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v279, v257), splat(3u32 as u32)))), v259);
												v287 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v273, v284), 1);
												v290 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v287.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
												v291 = and_r(v273, v290);
												v292 = bic_r(v273, v291);
												v293 = bic_r(v292, v237);
												v294 = any(&v293);
												if v294 {
													'b44: {
														v297 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v293, splat64(v124 as u64), splat64(v127 as u64), v257, v133);
														v298 = v297;
														v299 = and_r(v293, v298);
														v300 = bic_r(v293, v298);
														v301 = any(&v299);
														if v301 {
															v313 = (((v277 as u64)) as *const u32).read_unaligned();
															v314 = bsl_r(v299, splat(v313 as u32), v260);
															v319 = bsl_r(v299, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v314, v257), splat(3u32 as u32)))), v261);
															v321 = add64(splat64(v127 as u64), cat_w(v319, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v319); stj_u32(v299, orr_r(splat(268435456u32 as u32), v262), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v326 = bsl_r(v299, add_r(v262, and_r(v287, splat(268435455u32 as u32))), v262);
															(v329, v330, v331) = (v314, v319, v326);
															break 'b44;
														} else {
															(v329, v330, v331) = (v260, v261, v262);
															break 'b44;
														}
													}
													v332 = any(&v300);
													if v332 {
														v334 = (((v277 as u64)) as *const u32).read_unaligned();
														v335 = bsl_r(v300, splat(v334 as u32), v263);
														v340 = bsl_r(v300, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v335, v257), splat(3u32 as u32)))), v264);
														v342 = add64(splat64(v127 as u64), cat_w(v340, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v340); stj_u32(v300, orr_r(splat(268435456u32 as u32), v265), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v347 = bsl_r(v300, add_r(v265, and_r(v287, splat(268435455u32 as u32))), v265);
														(v304, v305, v306, v307, v308, v309) = (v329, v330, v331, v335, v340, v347);
														break 'b43;
													} else {
														(v304, v305, v306, v307, v308, v309) = (v329, v330, v331, v263, v264, v265);
														break 'b43;
													}
												} else {
													(v304, v305, v306, v307, v308, v309) = (v260, v261, v262, v263, v264, v265);
													break 'b43;
												}
											}
											v310 = bic_r(v273, v237);
											v311 = any(&v310);
											if v311 {
												v351 = bsl_r(v310, add_r(v257, splat(1u32 as u32)), v257);
												(v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v310, v351, v279, v284, v304, v305, v306, v307, v308, v309);
												continue 'l31;
											} else {
												(v268, v269) = (v309, v306);
												break 'b36;
											}
										} else {
											(v268, v269) = (v265, v262);
											break 'b36;
										}
									} else {
										(v268, v269) = (v265, v262);
										break 'b36;
									}
								}
								if v239 {
									(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v268)[last(&v238)] as u32));
									(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
									(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v269)[last(&v238)] as u32));
									(((v250.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
									v362 = v253.wrapping_add(336u64);
									v363 = cat_w(v147, R([vdupq_n_u32(0); 1]));
									v364 = (((v362 as u64)) as *const u64).read_unaligned();
									(((v362 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v364 as u64), v363))[last(&v238)] as u64));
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

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f4bb731f742e68d(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v64: i32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v114: u32;
	let mut v118: u64;
	let mut v121: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v155: R<1>;
	let mut v152: u32;
	let mut v153: bool;
	let mut v146: u32;
	let mut v147: bool;
	let mut v156: bool;
	let mut v164: R<1>;
	let mut v160: u32;
	let mut v162: R<1>;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v187: u32;
	let mut v189: u32;
	let mut v172: u32;
	let mut v166: i32;
	let mut v168: R<1>;
	let mut v194: u32;
	let mut v197: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v209: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: u32;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v227: u64;
	let mut v228: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v656: u64;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v660: u64;
	let mut v661: u32;
	let mut v662: i64;
	let mut v666: i64;
	let mut v664: i64;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v668: u64;
	let mut v670: u32;
	let mut v673: u64;
	let mut v676: u64;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v279: R<1>;
	let mut v280: u32;
	let mut v281: R<1>;
	let mut v277: R<2>;
	let mut v324: R<1>;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: u32;
	let mut v297: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v306: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v451: u32;
	let mut v458: u32;
	let mut v459: R<1>;
	let mut v453: u32;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v377: R<1>;
	let mut v510: u32;
	let mut v469: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v511: bool;
	let mut v475: bool;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v432: u32;
	let mut v407: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v416: R<2>;
	let mut v420: u32;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v477: R<1>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v423: u32;
	let mut v424: u32;
	let mut v520: R<1>;
	let mut v490: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v430: u32;
	let mut v522: u32;
	let mut v529: u32;
	let mut v524: u32;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v505: R<1>;
	let mut v443: u32;
	let mut v530: u32;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v576: R<2>;
	let mut v577: u64;
	let mut v578: u32;
	let mut v579: R<2>;
	let mut v584: R<1>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<1>;
	let mut v593: R<1>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v602: R<1>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<1>;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<1>;
	let mut v620: R<1>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v629: R<1>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v638: R<1>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v539: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: u32;
	let mut v650: u32;
	let mut v651: u32;
	let mut v544: bool;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v546: R<1>;
	let mut v547: u32;
	let mut v566: R<1>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = (cx.tg as u64 + 0);
		v50 = 0u32;
		v64 = 0i32;
		v67 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v73 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v77 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v73 >= v77)) {
				return;
			} else {
				v82 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v87 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v82 >= v87)) {
					return;
				} else {
					v91 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v96 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v91 >= v96)) {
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
	v101 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v102 = iota(cx.lid0);
	v103 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v104 = (cx.fp as u64 + 16896);
	v105 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v107 = (cx.fp as u64 + 52736);
	{ let f = [(v107 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v105 as u64) as *mut u8, 176); }
	{ let f = [(v105 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v104 as u64) as *mut u8, 176); }
	v110 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v101);
	if ((v110 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v114 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v110);
			v118 = v17.wrapping_add((((v110.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v121 = v18.wrapping_add(((v110.wrapping_mul(v69) as u64)));
			v127 = ((v110.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v128 = v20.wrapping_add(v127);
			v129 = v21.wrapping_add(v127);
			v130 = v101.wrapping_sub(v114);
			v132 = ceq_r(v102, splat(0u32 as u32));
			v133 = any(&v132);
			if v133 {
				'b17: {
					v135 = v49.wrapping_add(0u64);
					v140 = (((v128.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v141 = (v130 >= v140);
					if v141 {
						v155 = splat(if v141 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v152 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v153 = (v152 != 0u32);
							if v153 {
								v164 = splat(if v153 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v160 = (((v129.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v162 = bsl_r(v132, splat(if ((v160 != 0u32)) { u32::MAX } else { 0 }), splat(if v153 { u32::MAX } else { 0 }));
								v164 = v162;
								break 'b24;
							}
						}
						v166 = (words1(and_r(v164, splat(1)))[first(&v132)] as i32);
						v168 = bsl_r(v132, splat(if ((v166 != 0)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
						v155 = v168;
						break 'b17;
					}
				}
				'b27: {
					v156 = (words1(v155)[first(&v132)] != 0);
					if v156 {
						v172 = 1u32;
						break 'b27;
					} else {
						v172 = 0u32;
						break 'b27;
					}
				}
				(((v135 as u64)) as *mut u32).write_unaligned(v172);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v146 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v147 = (v146 != 0u32);
		if v147 {
			return;
		} else {
			'b28: {
				v176 = (cx.fp as u64 + 29184);
				{ let f = [(v121 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v176 as u64) as *mut u8, 24); }
				v179 = (((v118.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v179);
				v182 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v182);
				v184 = (((v176 as u64)) as *const u64).read_unaligned();
				v185 = (v184 as u32);
				v187 = (((v180.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v189 = (((v180.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v187 < v189)) {
					v194 = v187;
					break 'b28;
				} else {
					v194 = v189;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v194)) {
					(v197, v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209) = (0u32, splat(v64 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), 4294967295u32, splat(v50 as u32), 0u32, 0u32);
					'l31: loop {
						'b37: {
							v210 = add_r(splat(v197 as u32), v102);
							v211 = clt_r(v210, splat(v194 as u32));
							v212 = v211;
							v213 = any(&v212);
							if v213 {
								v227 = (((v180.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v228 = mul_r(splat(4u32 as u32), v210);
								v233 = ld_u32((0u64.wrapping_add((v227 as u64)).wrapping_add((v180 as u64))) as *const u8, ix_on(v212, v228), 1);
								v234 = bsl_r(v212, v233, v198);
								v236 = bsl_r(v212, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v234.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v211);
								(v239, v240) = (v236, v234);
								break 'b37;
							} else {
								(v239, v240) = (v211, v198);
								break 'b37;
							}
						}
						'b43: {
							v241 = v239;
							v242 = any(&v241);
							if v242 {
								v244 = (cx.fp as u64 + 29196);
								v245 = (((v244 as u64)) as *const u32).read_unaligned();
								v246 = fla(cx.fp as u64 + 32256, 12);
								v247 = i422f8ca6395404e3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v245, v246);
								v248 = bsl_r(v241, v247, splat(if false { u32::MAX } else { 0 }));
								v249 = (cx.fp as u64 + 29200);
								v250 = (((v249 as u64)) as *const u32).read_unaligned();
								v251 = fla(cx.fp as u64 + 32768, 12);
								v252 = i422f8ca6395404e3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v250, v251);
								v254 = bsl_r(v241, and_r(v252, v248), splat(if false { u32::MAX } else { 0 }));
								v255 = (cx.fp as u64 + 29204);
								v256 = (((v255 as u64)) as *const u32).read_unaligned();
								v257 = fla(cx.fp as u64 + 33280, 12);
								v258 = i422f8ca6395404e3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v256, v257);
								v260 = bsl_r(v241, and_r(v258, v254), splat(if false { u32::MAX } else { 0 }));
								v263 = v260;
								break 'b43;
							} else {
								v263 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v264 = fla(cx.fp as u64 + 34304, 8);
							v265 = v263;
							v266 = bic_r(v15, v265);
							v268 = bsl_r(v266, splat(0u32 as u32), bsl_r(v265, splat(1u32 as u32), v199));
							v269 = and_r(v102, splat(7));
							v270 = R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32(-3))));
							v271 = v103.checked_div(8u32).unwrap_or(0);
							v272 = (v271 <= 1u32);
							if v272 {
								v274 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v279, v280, v281) = (v268, 1u32, v200);
								'l46: loop {
									v282 = { let v = words1(v279); let l = words1(splat(v280 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v283 = iota(cx.lid0 % 32);
									v285 = cge_r(v283, splat(v280 as u32));
									v286 = bic_r(v15, v285);
									v288 = bsl_r(v286, v279, bsl_r(v285, v282, v281));
									v290 = cge_r(v269, splat(v280 as u32));
									v292 = bsl_r(v290, add_r(v279, v288), v279);
									v293 = v280.wrapping_shl(1u32 as u32);
									if ((v293 < 8u32)) {
										(v279, v280, v281) = (v292, v293, v288);
										continue 'l46;
									} else {
										v297 = { let v = words1(v292); let l = words1(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v297; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
										v299 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v292, v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v302 = fla(cx.fp as u64 + 37636, 8);
										v303 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
										v304 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v304 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v306 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v309, v310, v311, v312) = (v288, v201, v202, v203);
										break 'b52;
									}
								}
							} else {
								v277 = fla(cx.fp as u64 + 37888, 4);
								(v324, v325, v326) = (v268, 1u32, v201);
								'l47: loop {
									v327 = { let v = words1(v324); let l = words1(splat(v325 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v328 = iota(cx.lid0 % 32);
									v330 = cge_r(v328, splat(v325 as u32));
									v331 = bic_r(v15, v330);
									v333 = bsl_r(v331, v324, bsl_r(v330, v327, v326));
									v335 = cge_r(v269, splat(v325 as u32));
									v337 = bsl_r(v335, add_r(v324, v333), v324);
									v338 = v325.wrapping_shl(1u32 as u32);
									if ((v338 < 8u32)) {
										(v324, v325, v326) = (v337, v338, v333);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<1> = v337; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
											v344 = ceq_r(v269, splat(7u32 as u32));
											v345 = any(&v344);
											if v345 {
												v349 = add64(splat64(v49 as u64), mul64(cat_w(v270, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v350 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(v270); stj_u32(v344, v350, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v271 <= 8u32)) {
												v358 = clt_r(v269, splat(v271 as u32));
												v359 = bic_r(v15, v358);
												v363 = ld_u32(base_on(&v358, 0u64.wrapping_add((v49 as u64))), ix_on(v358, v269), 4);
												v365 = bsl_r(v359, splat(0u32 as u32), bsl_r(v358, v363, v202));
												(v375, v376, v377) = (v365, 1u32, v203);
												'l66: loop {
													v378 = { let v = words1(v375); let l = words1(splat(v376 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v380 = cge_r(v328, splat(v376 as u32));
													v381 = bic_r(v15, v380);
													v383 = bsl_r(v381, v375, bsl_r(v380, v378, v377));
													v385 = cge_r(v269, splat(v376 as u32));
													v387 = bsl_r(v385, add_r(v375, v383), v375);
													v388 = v376.wrapping_shl(1u32 as u32);
													if ((v388 < 8u32)) {
														(v375, v376, v377) = (v387, v388, v383);
														continue 'l66;
													} else {
														v392 = fla(cx.fp as u64 + 37632, 8);
														v393 = sub_r(v387, v365);
														v395 = { let v = words1(v393); let l = words1(and_r(v270, splat(7u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v395, v396), v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v400 = fla(cx.fp as u64 + 37636, 8);
														v401 = { let v = words1(v387); let l = words1(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v401, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v368, v369) = (v365, v383);
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v133 {
														'b83: {
															if v133 {
																if ((0u32 < v271)) {
																	(v423, v424) = (0u32, 0u32);
																	'l88: loop {
																		v427 = v49.wrapping_add((((v423 as u64)).wrapping_mul(4u64)));
																		v428 = (((v427 as u64)) as *const u32).read_unaligned();
																		(((v427 as u64)) as *mut u32).write_unaligned(v424);
																		v430 = v424.wrapping_add(v428);
																		if v133 {
																			v443 = v423.wrapping_add(1u32);
																			if v133 {
																				if ((v443 < v271)) {
																					(v423, v424) = (v443, v430);
																					continue 'l88;
																				} else {
																					v432 = v430;
																					break 'b83;
																				}
																			} else {
																				v432 = v430;
																				break 'b83;
																			}
																		} else {
																			v432 = v430;
																			break 'b83;
																		}
																	}
																} else {
																	v432 = 0u32;
																	break 'b83;
																}
															} else {
																v432 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v271 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v432);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v407 = fla(cx.fp as u64 + 37632, 8);
												v411 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v270, 4);
												v412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v411, v412), v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v416 = fla(cx.fp as u64 + 37636, 8);
												v420 = (((v49.wrapping_add((((v271 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v420 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v368, v369) = (v202, v203);
												break 'b80;
											}
										}
										v371 = fla(cx.fp as u64 + 37632, 8);
										v372 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v309, v310, v311, v312) = (v200, v333, v368, v369);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v313 = fla(cx.fp as u64 + 38912, 8);
							v314 = fla(cx.fp as u64 + 34560, 8);
							cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 38912), iota(0), 8), &v15, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 34560), iota(0), 8), &v15, 8);
							v319 = and_r(v239, ceq_r(v263, R([vdupq_n_u32(0); 1])));
							v320 = bic_r(v15, v319);
							v322 = bsl_r(v320, splat(4294967295u32 as u32), bsl_r(v319, v210, v204));
							if v272 {
								v451 = { let v = words1(v322); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v458, v459) = (v451, v205);
								break 'b58;
							} else {
								'b65: {
									v453 = { let v = words1(v322); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v455 = ceq_r(v269, splat(0u32 as u32));
									v456 = any(&v455);
									if v456 {
										{ let i = words1(v270); stj_u32(v455, splat(v453 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v469 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v472, v473, v474) = (v15, v269, v205);
								'l70: loop {
									'b87: {
										v475 = any(&v472);
										if v475 {
											v483 = clt_r(v473, splat(v271 as u32));
											v484 = and_r(v472, v483);
											v485 = any(&v484);
											if v485 {
												v490 = add64(splat64(v49 as u64), mul64(cat_w(v473, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v491 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v484, v473), 4);
												v492 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												v494 = clt_r(v491, v492);
												v495 = and_r(v484, v494);
												v496 = bic_r(v484, v494);
												v497 = ld_u32(base_on(&v495, 0u64.wrapping_add((v49 as u64))), ix_on(v495, v473), 4);
												v498 = bsl_r(v495, v497, v474);
												v499 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												v500 = bsl_r(v496, v499, v498);
												{ let i = words1(iota(0)); stj_u32(v484, v500, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v485 {
													v505 = bsl_r(v484, add_r(v473, splat(8u32 as u32)), v473);
													(v472, v473, v474) = (v484, v505, v500);
													continue 'l70;
												} else {
													v477 = v500;
													break 'b87;
												}
											} else {
												v477 = v474;
												break 'b87;
											}
										} else {
											v477 = v474;
											break 'b87;
										}
									}
									v478 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v479 = { let v = words1(v478); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									(v458, v459) = (v479, v477);
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v458 < v206)) {
								v510 = v458;
								break 'b69;
							} else {
								v510 = v206;
								break 'b69;
							}
						}
						'b84: {
							v511 = any(&v265);
							if v511 {
								v513 = fla(cx.fp as u64 + 33288, 12);
								v514 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v516 = bsl_r(v265, R(core::array::from_fn(|r| vshlq_u32(v514.0[r], vdupq_n_s32(-3)))), v207);
								v519 = v516;
								break 'b84;
							} else {
								v519 = v207;
								break 'b84;
							}
						}
						'b95: {
							v520 = bsl_r(v266, splat(0u32 as u32), v519);
							if v272 {
								v522 = { let v = words1(v520); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v529 = v522;
								break 'b95;
							} else {
								'b102: {
									v524 = { let v = words1(v520); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v526 = ceq_r(v269, splat(0u32 as u32));
									v527 = any(&v526);
									if v527 {
										{ let i = words1(v270); stj_u32(v526, splat(v524 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v539 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(8 * r), v.0[r]); } }
								(v542, v543) = (v15, v269);
								'l106: loop {
									'b113: {
										v544 = any(&v542);
										if v544 {
											v551 = clt_r(v543, splat(v271 as u32));
											v552 = and_r(v542, v551);
											v553 = any(&v552);
											if v553 {
												v559 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v552, v543), 4);
												v560 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stj_u32(v552, add_r(v560, v559), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v553 {
													v566 = bsl_r(v552, add_r(v543, splat(8u32 as u32)), v543);
													(v542, v543) = (v552, v566);
													continue 'l106;
												} else {
													break 'b113;
												}
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									}
									v546 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(8 * r))));
									v547 = { let v = words1(v546); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v529 = v547;
									break 'b95;
								}
							}
						}
						'b105: {
							v530 = v208.wrapping_add(v529);
							if v511 {
								v569 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v571 = mul_r(splat(8u32 as u32), add_r(splat(v209 as u32), v569));
								v574 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(0u32 as u32))));
								v576 = add64(splat64(v183 as u64), cat_w(v574, R([vdupq_n_u32(0); 1])));
								v577 = (cx.fp as u64 + 29192);
								v578 = (((v577 as u64)) as *const u32).read_unaligned();
								v579 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v265, v180, v210, v578);
								{ let i = words1(v574); stj_u64(v265, v579, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v584 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(1u32 as u32))));
								v586 = add64(splat64(v183 as u64), cat_w(v584, R([vdupq_n_u32(0); 1])));
								v587 = fla(cx.fp as u64 + 32256, 12);
								v588 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words1(v584); stj_u64(v265, cat_w(v588, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v593 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(2u32 as u32))));
								v595 = add64(splat64(v183 as u64), cat_w(v593, R([vdupq_n_u32(0); 1])));
								v596 = fla(cx.fp as u64 + 32768, 12);
								v597 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words1(v593); stj_u64(v265, cat_w(v597, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v602 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(3u32 as u32))));
								v604 = add64(splat64(v183 as u64), cat_w(v602, R([vdupq_n_u32(0); 1])));
								v605 = fla(cx.fp as u64 + 33280, 12);
								v606 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words1(v602); stj_u64(v265, cat_w(v606, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v611 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(4u32 as u32))));
								v613 = add64(splat64(v183 as u64), cat_w(v611, R([vdupq_n_u32(0); 1])));
								v614 = fla(cx.fp as u64 + 32260, 12);
								v615 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words1(v611); stj_u64(v265, cat_w(v615, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v620 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(5u32 as u32))));
								v622 = add64(splat64(v183 as u64), cat_w(v620, R([vdupq_n_u32(0); 1])));
								v623 = fla(cx.fp as u64 + 32264, 12);
								v624 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words1(v620); stj_u64(v265, cat_w(v624, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v629 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(6u32 as u32))));
								v631 = add64(splat64(v183 as u64), cat_w(v629, R([vdupq_n_u32(0); 1])));
								v632 = fla(cx.fp as u64 + 32772, 12);
								v633 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words1(v629); stj_u64(v265, cat_w(v633, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v638 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(7u32 as u32))));
								v640 = add64(splat64(v183 as u64), cat_w(v638, R([vdupq_n_u32(0); 1])));
								v641 = fla(cx.fp as u64 + 32776, 12);
								v642 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words1(v638); stj_u64(v265, cat_w(v642, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v647 = fla(cx.fp as u64 + 34308, 8);
						v648 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v649 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v650 = v209.wrapping_add(v649);
						v651 = v197.wrapping_add(v103);
						if ((v651 < v194)) {
							(v197, v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209) = (v651, v240, v268, v309, v310, v311, v312, v322, v459, v510, v520, v530, v650);
							continue 'l31;
						} else {
							(v215, v216, v217) = (v510, v650, v530);
							break 'b32;
						}
					}
				} else {
					(v215, v216, v217) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v220 = cne_r(v102, splat(0u32 as u32));
			v221 = bic_r(v15, v220);
			v222 = any(&v221);
			if v222 {
				'b42: {
					v656 = v183.wrapping_add(336u64);
					if ((v215 != 4294967295u32)) {
						v660 = (cx.fp as u64 + 29192);
						v661 = (((v660 as u64)) as *const u32).read_unaligned();
						v662 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v221, v180, v215, v661);
						v666 = v662;
						break 'b42;
					} else {
						v664 = (9223372036854775808u64 as i64);
						v666 = v664;
						break 'b42;
					}
				}
				(((v656 as u64)) as *mut i64).write_unaligned(v666);
				v668 = v183.wrapping_add(320u64);
				v670 = 32u32.wrapping_add(64u32.wrapping_mul(v216));
				(((v668 as u64)) as *mut u64).write_unaligned(((v670 as u64)));
				v673 = v183.wrapping_add(328u64);
				(((v673 as u64)) as *mut u64).write_unaligned(((v216 as u64)));
				v676 = v183.wrapping_add(344u64);
				(((v676 as u64)) as *mut u64).write_unaligned(((v217 as u64)));
				(((v129.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v670);
				return;
			} else {
				return;
			}
		}
	}
}

