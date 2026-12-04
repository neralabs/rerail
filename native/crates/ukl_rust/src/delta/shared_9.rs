//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_f16_number`, called.
pub(super) unsafe fn i1b508db5b260217c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<2, 4>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i117297f20961bf1c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `merge_xpasses_again_inner`, called.
pub(super) unsafe fn i1b699b0784f7fc3f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v196: R<2>;
	let mut v173: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 2]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 2])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = iad1a8eb8e2b6879a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 2])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = ide88cae47285eb7d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words2(v191)[first(&v124)] as u32);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				if v60 {
					i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i2d0cc69c54836d3c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_count`'s chunk of every lane.
pub(super) unsafe fn i1b7c27c53b0c6541(cx: Cx) {
	let mut v6: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v50: i32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<2>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<2>;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v175: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<2>;
	let mut v182: R<4>;
	let mut v186: R<4>;
	let mut v190: u32;
	let mut v191: R<4>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v228: bool;
	let mut v230: u32;
	let mut v237: u32;
	let mut v232: u32;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v238: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v280: u32;
	let mut v287: u32;
	let mut v282: u32;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v288: u32;
	let mut v289: u32;
	let mut v256: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v258: R<2>;
	let mut v329: R<4>;
	let mut v330: u64;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v333: u32;
	let mut v334: u32;
	let mut v339: R<4>;
	let mut v340: u64;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v343: u32;
	let mut v303: bool;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v259: u32;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v305: R<2>;
	let mut v277: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v306: u32;
	let mut v324: R<2>;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 2]);
		v7 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as u64);
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v41 = 0u32;
		v50 = 0i32;
		v52 = (((v10.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v10.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v10 as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v7, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33);
	v92 = (cx.fp as u64 + 65536);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v12, v10, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v12, v10, v95);
			v103 = v8.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v9.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v11.wrapping_add(v112);
			v114 = v12.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v40.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words2(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words2(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 208);
				v162 = fla(cx.fp as u64 + 35840, 208);
				i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v89, v103, v106, false);
				v164 = fla(cx.fp as u64 + 68096, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 68096), iota(0), 208), &v6, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v6, 208);
				v167 = fla(cx.fp as u64 + 42496, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v89, splat(v169 as u32));
				v171 = fla(cx.fp as u64 + 29388, 208);
				v172 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v173 = (((cx.fp as u64 + 29388).wrapping_add(first(&v6) as u64 * 208)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 44544, 64);
				v175 = (l64(v170)[first(&v6)] as u64);
				v177 = eq64(v170, splat64(v175 as u64));
				v178 = bic_r(v6, v177);
				v179 = any(&v178);
				if v179 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v170, splat(v173 as u32));
					v182 = fla(cx.fp as u64 + 51712, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 51712), iota(0), 64), &v6, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v175, splat(v173 as u32));
					v186 = fla(cx.fp as u64 + 51712, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 51712), iota(0), 64), &v6, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v6, 64);
			v190 = (((v168 as u64)) as *const u32).read_unaligned();
			v191 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v6, v89, splat(v190 as u32));
			(v193, v194, v195, v196, v197, v198) = (0u32, splat(v50 as u32), splat(v41 as u32), 0u32, splat(v41 as u32), 0u32);
			'l29: loop {
				'b32: {
					v201 = add_r(splat(v115.wrapping_mul(64u32).wrapping_add(v193) as u32), v87);
					v203 = clt_r(add_r(splat(v193 as u32), v87), splat(64u32 as u32));
					v204 = v203;
					v205 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
					v208 = and_r(v203, clt_r(v201, v205));
					v209 = bic_r(v6, v208);
					v210 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 64);
					v211 = fla(cx.fp as u64 + 42520, 64);
					v212 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 64);
					v217 = lda_u32(add64(v210, cat_w(add_r(v212, mul_r(splat(4u32 as u32), v201)), R([vdupq_n_u32(0); 2]))), v208);
					v219 = bsl_r(v209, splat((0i64 as i32) as u32), bsl_r(v208, v217, v194));
					v221 = cne_r(v219, splat((0i64 as i32) as u32));
					v222 = bic_r(v6, v221);
					v224 = bsl_r(v222, splat(0u32 as u32), bsl_r(v221, splat(1u32 as u32), v195));
					v225 = and_r(v87, splat(7));
					v226 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
					v227 = v88.checked_div(8u32).unwrap_or(0);
					v228 = (v227 <= 1u32);
					if v228 {
						v230 = { let v = words2(v224); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v237 = v230;
						break 'b32;
					} else {
						'b37: {
							v232 = { let v = words2(v224); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v234 = ceq_r(v225, splat(0u32 as u32));
							v235 = any(&v234);
							if v235 {
								{ let i = words2(v226); stj_u32(v234, splat(v232 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b37;
							} else {
								break 'b37;
							}
						}
						(v253, v254, v255) = (v6, v225, splat(0u32 as u32));
						'l41: loop {
							'b52: {
								v256 = any(&v253);
								if v256 {
									v263 = clt_r(v254, splat(v227 as u32));
									v264 = and_r(v253, v263);
									v265 = any(&v264);
									if v265 {
										v271 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v264, v254), 4);
										v273 = bsl_r(v264, add_r(v255, v271), v255);
										if v265 {
											v277 = bsl_r(v264, add_r(v254, splat(8u32 as u32)), v254);
											(v253, v254, v255) = (v264, v277, v273);
											continue 'l41;
										} else {
											v258 = v273;
											break 'b52;
										}
									} else {
										v258 = v255;
										break 'b52;
									}
								} else {
									v258 = v255;
									break 'b52;
								}
							}
							v259 = { let v = words2(v258); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v237 = v259;
							break 'b32;
						}
					}
				}
				'b38: {
					v238 = v196.wrapping_add(v237);
					v240 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v219.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v241 = bic_r(v6, v240);
					v243 = bsl_r(v241, splat(0u32 as u32), bsl_r(v240, splat(1u32 as u32), v197));
					if v228 {
						v280 = { let v = words2(v243); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v287 = v280;
						break 'b38;
					} else {
						'b44: {
							v282 = { let v = words2(v243); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v284 = ceq_r(v225, splat(0u32 as u32));
							v285 = any(&v284);
							if v285 {
								{ let i = words2(v226); stj_u32(v284, splat(v282 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b44;
							} else {
								break 'b44;
							}
						}
						(v300, v301, v302) = (v6, v225, splat(0u32 as u32));
						'l49: loop {
							'b59: {
								v303 = any(&v300);
								if v303 {
									v310 = clt_r(v301, splat(v227 as u32));
									v311 = and_r(v300, v310);
									v312 = any(&v311);
									if v312 {
										v318 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v311, v301), 4);
										v320 = bsl_r(v311, add_r(v302, v318), v302);
										if v312 {
											v324 = bsl_r(v311, add_r(v301, splat(8u32 as u32)), v301);
											(v300, v301, v302) = (v311, v324, v320);
											continue 'l49;
										} else {
											v305 = v320;
											break 'b59;
										}
									} else {
										v305 = v302;
										break 'b59;
									}
								} else {
									v305 = v302;
									break 'b59;
								}
							}
							v306 = { let v = words2(v305); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v287 = v306;
							break 'b38;
						}
					}
				}
				v288 = v198.wrapping_add(v287);
				v289 = v193.wrapping_add(v88);
				if ((v289 < 64u32)) {
					(v193, v194, v195, v196, v197, v198) = (v289, v219, v224, v238, v243, v288);
					continue 'l29;
				} else {
					if v118 {
						v329 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 64);
						v330 = (((cx.fp as u64 + 42496).wrapping_add(first(&v117) as u64 * 64)) as *const u64).read_unaligned();
						v331 = fla(cx.fp as u64 + 42524, 64);
						v332 = ld_u32(((cx.fp as u64 + 42524)) as *const u8, iota(0), 64);
						v333 = (((cx.fp as u64 + 42524).wrapping_add(first(&v117) as u64 * 64)) as *const u32).read_unaligned();
						v334 = 4u32.wrapping_mul(v115);
						(((v330.wrapping_add(((v333.wrapping_add(v334) as u64))) as u64)) as *mut u32).write_unaligned(v238);
						v339 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 64);
						v340 = (((cx.fp as u64 + 42496).wrapping_add(first(&v117) as u64 * 64)) as *const u64).read_unaligned();
						v341 = fla(cx.fp as u64 + 42528, 64);
						v342 = ld_u32(((cx.fp as u64 + 42528)) as *const u8, iota(0), 64);
						v343 = (((cx.fp as u64 + 42528).wrapping_add(first(&v117) as u64 * 64)) as *const u32).read_unaligned();
						(((v340.wrapping_add(((v343.wrapping_add(v334) as u64))) as u64)) as *mut u32).write_unaligned(v288);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `doc_of`, called.
pub(super) unsafe fn i1bc46014200cee01(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64) {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v25: u32;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	'b3: {
		v3 = k;
		v8 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v8 as u64) as *mut u8, 32); }
		v11 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v12 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v11 as u32));
		v13 = (((v8 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v15 as u32));
		v17 = (cx.fp as u64 + 6160);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		v19 = (cx.fp as u64 + 6168);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v22 as u32));
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v26 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v25 as u32));
		v27 = fla(cx.fp as u64 + 7168, 168);
		v28 = (l64(v12)[first(&v3)] as u64);
		v30 = eq64(v12, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = (l64(v16)[first(&v3)] as u64);
		v34 = eq64(v16, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(v23)[first(&v3)] as u64);
		v39 = eq64(v23, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(v26)[first(&v3)] as u64);
		v44 = eq64(v26, splat64(v42 as u64));
		v45 = bic_r(v3, v44);
		v46 = orr_r(v41, v45);
		v47 = any(&v46);
		if v47 {
			i216f9b548e21fe5c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v12, splat64(v13 as u64), v16, splat64(v18 as u64), splat64(v20 as u64), v23, v26);
			v50 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		} else {
			i520970b942a12144(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v28, splat64(v13 as u64), v32, splat64(v18 as u64), splat64(v20 as u64), v37, v42);
			v54 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		}
	}
	v57 = fla(cx.fp as u64 + 12800, 168);
	cpy(at((cx.fp as u64 + 12800), iota(0), 168), at((cx.fp as u64 + 7168), iota(0), 168), &v3, 168);
	return ;
}

/// `merge_ranks_items_n`, called.
pub(super) unsafe fn i1bf015ecd9e316db(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v59: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: u64;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v95: R<4>;
	let mut v99: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v3, 208);
					break 'b6;
				} else {
					i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
			v67 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v3);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v77 = lda_u32(add64(v75, splat64(20u64 as u64)), v72);
					cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v72, 64);
					v79 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v81 = lda_u32(add64(v79, splat64(0u64 as u64)), v72);
					v83 = cgt_r(v77, v81);
					v84 = bic_r(v72, v83);
					v85 = bsl_r(v84, v81, v77);
					v86 = fla(cx.fp as u64 + 25088, 216);
					v87 = (l64(v24)[first(&v72)] as u64);
					v89 = eq64(v24, splat64(v87 as u64));
					v90 = bic_r(v72, v89);
					v91 = any(&v90);
					if v91 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v95 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v87);
						v99 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v102 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v103 = fla(cx.fp as u64 + 32000, 216);
					if v91 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v106 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v87);
						v110 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					}
				}
				v114 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v115 = add_r(v102, v114);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v72, 64);
				v117 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v119 = lda_u32(add64(v117, splat64(4u64 as u64)), v72);
				v120 = mul_r(v115, v119);
				v122 = cgt_r(v85, v120);
				v123 = bic_r(v72, v122);
				v125 = bsl_r(v72, bsl_r(v123, v120, v85), splat(0u32 as u32));
				v30 = v125;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i14eba5d7e319bfaa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `merge_ranks_items_inner`, called.
pub(super) unsafe fn i1bf7912ad0cddaba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i14eba5d7e319bfaa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `order_open_items_n`, called.
pub(super) unsafe fn i1c0ebe113f410322(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v14: u32;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 7424, 144);
	v8 = fla(cx.fp as u64 + 12032, 144);
	i1d7af85dd9a50f7e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla(cx.fp as u64 + 31744, 144);
	cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
	cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v14 as u32));
	v16 = fla(cx.fp as u64 + 7560, 144);
	v17 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe fn i1c0f827ab1b50e83(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = ieda640e9c86ea1a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i90e7d84e5feaf9aa(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i94bc15f7f547382b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = icc249ce77be785ca(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `blob_find`, called.
pub(super) unsafe fn i1c251bf168b3e1af(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: i64;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v36: R<2>;
	let mut v50: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v52: R<2>;
	let mut v68: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v86: u64;
	let mut v87: R<4>;
	let mut v90: u64;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = fla(cx.fp as u64 + 6400, 352);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla(cx.fp as u64 + 17664, 352);
	ib161eff5d4a21862(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, splat64(v20 as u64));
	v23 = fla(cx.fp as u64 + 59392, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v3, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v3, 352);
	v26 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v18);
	(v28, v29, v30, v31) = (v3, v26, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = cne_r(v29, splat(4294967295u32 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					(v47, v48, v49) = (v41, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v50 = any(&v47);
							if v50 {
								v63 = and_r(clt_r(v48, splat(4u32 as u32)), v49);
								v64 = and_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v64, a0, a1, v29, v48);
									v72 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v64, v48), 8);
									v74 = bsl_r(v64, eq64(v68, v72), v49);
									v75 = bic_r(v64, v30);
									v76 = any(&v75);
									if v76 {
										v80 = bsl_r(v75, add_r(v48, splat(1u32 as u32)), v48);
										(v47, v48, v49) = (v75, v80, v74);
										continue 'l7;
									} else {
										v52 = v74;
										break 'b12;
									}
								} else {
									v52 = v49;
									break 'b12;
								}
							} else {
								v52 = v49;
								break 'b12;
							}
						}
						'b17: {
							v53 = bic_r(v41, v30);
							v55 = ceq_r(v52, R([vdupq_n_u32(0); 2]));
							v56 = and_r(v53, v55);
							v57 = bic_r(v53, v56);
							v58 = bic_r(v57, v30);
							v59 = any(&v58);
							if v59 {
								v83 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a0, a1, v29, splat(4u32 as u32));
								(((a3 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v83)))[last(&v58)] as u32));
								v86 = a3.wrapping_add(4u64);
								v87 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a0, a1, v29, splat(5u32 as u32));
								(((v86 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v87)))[last(&v58)] as u32));
								v90 = a3.wrapping_add(8u64);
								v91 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a0, a1, v29, splat(6u32 as u32));
								(((v90 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v91)))[last(&v58)] as u32));
								v94 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v31);
								v95 = orr_r(v30, v58);
								(v98, v99) = (v95, v94);
								break 'b17;
							} else {
								(v98, v99) = (v30, v31);
								break 'b17;
							}
						}
						v100 = bic_r(v41, v98);
						v101 = any(&v100);
						if v101 {
							v103 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v100, v18);
							v104 = bsl_r(v100, v103, v29);
							(v28, v29, v30, v31) = (v100, v104, v98, v99);
							continue 'l1;
						} else {
							(v34, v35) = (v98, v99);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
	}
}

/// `consolidate_count_items_inner`, called.
pub(super) unsafe fn i1c35ee34f89fe87e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
									v167 = ibad707c4695906ce(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i137604d99c6d4dba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_passes_items_inner`, called.
pub(super) unsafe fn i1c4408cbbb84fa8b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
									v167 = i3544543a2708ebd4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i4b4bd69d6481eb37(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_place`'s chunk of every lane.
pub(super) unsafe fn i1ce13261e94818c8(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v53: i32;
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
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<2>;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v192: u32;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v201: u32;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v264: bool;
	let mut v266: R<4>;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v269: R<4>;
	let mut v316: R<2>;
	let mut v317: u32;
	let mut v318: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: u32;
	let mut v289: R<2>;
	let mut v291: R<4>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: u32;
	let mut v298: R<4>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v443: R<4>;
	let mut v448: R<2>;
	let mut v449: u32;
	let mut v450: R<2>;
	let mut v446: R<4>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v461: R<2>;
	let mut v462: u32;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: u32;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v367: R<2>;
	let mut v368: u32;
	let mut v369: R<2>;
	let mut v466: R<2>;
	let mut v468: R<4>;
	let mut v471: R<4>;
	let mut v472: R<2>;
	let mut v473: u32;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v481: R<4>;
	let mut v484: bool;
	let mut v511: R<4>;
	let mut v512: R<2>;
	let mut v384: R<4>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v424: u32;
	let mut v399: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v408: R<4>;
	let mut v412: u32;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<4>;
	let mut v617: R<4>;
	let mut v618: R<4>;
	let mut v619: R<2>;
	let mut v620: u32;
	let mut v621: R<4>;
	let mut v622: R<2>;
	let mut v624: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v635: R<2>;
	let mut v636: R<4>;
	let mut v637: R<4>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v644: R<4>;
	let mut v645: R<4>;
	let mut v646: R<2>;
	let mut v649: R<4>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v655: R<4>;
	let mut v656: R<4>;
	let mut v657: R<2>;
	let mut v662: R<4>;
	let mut v663: R<4>;
	let mut v665: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v415: u32;
	let mut v416: u32;
	let mut v690: R<4>;
	let mut v691: R<4>;
	let mut v692: R<2>;
	let mut v679: R<4>;
	let mut v680: R<2>;
	let mut v681: u32;
	let mut v682: R<2>;
	let mut v683: R<4>;
	let mut v684: R<2>;
	let mut v685: u32;
	let mut v686: R<2>;
	let mut v687: u32;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v536: R<2>;
	let mut v537: u32;
	let mut v538: R<2>;
	let mut v419: u64;
	let mut v420: u32;
	let mut v422: u32;
	let mut v700: bool;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v549: u32;
	let mut v435: u32;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v553: R<4>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v561: R<4>;
	let mut v562: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v593: u32;
	let mut v568: R<4>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v577: R<4>;
	let mut v581: u32;
	let mut v706: R<4>;
	let mut v708: R<4>;
	let mut v709: R<4>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v533: R<4>;
	let mut v584: u32;
	let mut v585: u32;
	let mut v718: bool;
	let mut v588: u64;
	let mut v589: u32;
	let mut v591: u32;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v604: u32;
	let mut v727: R<4>;
	let mut v729: R<2>;
	let mut v730: u32;
	let mut v731: R<4>;
	let mut v732: R<2>;
	let mut v734: R<2>;
	let mut v738: R<2>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = 0u32;
		v53 = 0i32;
		v55 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v95 = (cx.fp as u64 + 64512);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v14, v12, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v14, v12, v98);
			v106 = v10.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v11.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v13.wrapping_add(v115);
			v117 = v14.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v42.wrapping_add(0u64);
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
		v134 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v164 = fla(cx.fp as u64 + 29184, 208);
				v165 = fla(cx.fp as u64 + 35840, 208);
				i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v92, v106, v109, true);
				v167 = fla(cx.fp as u64 + 67072, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 67072), iota(0), 208), &v8, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v8, 208);
				v170 = fla(cx.fp as u64 + 42496, 64);
				v171 = v106.wrapping_add(4u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v92, splat(v172 as u32));
				v174 = fla(cx.fp as u64 + 29388, 208);
				v175 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v176 = fla(cx.fp as u64 + 44544, 64);
				v177 = (l64(v173)[first(&v8)] as u64);
				v179 = eq64(v173, splat64(v177 as u64));
				v180 = bic_r(v8, v179);
				v181 = any(&v180);
				if v181 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v173, v175);
					v184 = fla(cx.fp as u64 + 50688, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 50688), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v177, v175);
					v188 = fla(cx.fp as u64 + 50688, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 50688), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v8, 64);
			v192 = (((v171 as u64)) as *const u32).read_unaligned();
			v193 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v8, v92, splat(v192 as u32));
			v194 = fla(cx.fp as u64 + 47616, 208);
			cpy(at((cx.fp as u64 + 47616), iota(0), 208), at((cx.fp as u64 + 29184), iota(0), 208), &v8, 208);
			v196 = fla(cx.fp as u64 + 54272, 64);
			cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v8, 64);
			v198 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v199 = fla(cx.fp as u64 + 54300, 64);
			v200 = ld_u32(((cx.fp as u64 + 54300)) as *const u8, iota(0), 64);
			v201 = 4u32.wrapping_mul(v118);
			v205 = lda_u32(add64(v198, cat_w(add_r(v200, splat(v201 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
			v206 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
			v207 = fla(cx.fp as u64 + 54304, 64);
			v208 = ld_u32(((cx.fp as u64 + 54304)) as *const u8, iota(0), 64);
			v212 = lda_u32(add64(v206, cat_w(add_r(v208, splat(v201 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
			(v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231, v232) = (0u32, splat(v53 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v205, v212, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32));
			'l29: loop {
				'b38: {
					v235 = add_r(splat(v118.wrapping_mul(64u32).wrapping_add(v214) as u32), v90);
					v237 = clt_r(add_r(splat(v214 as u32), v90), splat(64u32 as u32));
					v238 = v237;
					v239 = fla(cx.fp as u64 + 47820, 208);
					v240 = ld_u32(((cx.fp as u64 + 47820)) as *const u8, iota(0), 208);
					v243 = and_r(v237, clt_r(v235, v240));
					v244 = bic_r(v8, v243);
					v245 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
					v246 = fla(cx.fp as u64 + 54296, 64);
					v247 = ld_u32(((cx.fp as u64 + 54296)) as *const u8, iota(0), 64);
					v248 = mul_r(splat(4u32 as u32), v235);
					v252 = lda_u32(add64(v245, cat_w(add_r(v247, v248), R([vdupq_n_u32(0); 2]))), v243);
					v254 = bsl_r(v244, splat((0i64 as i32) as u32), bsl_r(v243, v252, v215));
					v255 = fla(cx.fp as u64 + 58880, 8);
					v257 = cne_r(v254, splat((0i64 as i32) as u32));
					v258 = bic_r(v8, v257);
					v260 = bsl_r(v258, splat(0u32 as u32), bsl_r(v257, splat(1u32 as u32), v216));
					v261 = and_r(v90, splat(7));
					v262 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
					v263 = v91.checked_div(8u32).unwrap_or(0);
					v264 = (v263 <= 1u32);
					if v264 {
						v266 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(4 * r), v.0[r]); } }
						(v271, v272, v273) = (v260, 1u32, v217);
						'l32: loop {
							v274 = { let v = words2(v271); let l = words2(splat(v272 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v275 = iota(cx.lid0 % 32);
							v277 = cge_r(v275, splat(v272 as u32));
							v278 = bic_r(v8, v277);
							v280 = bsl_r(v278, v271, bsl_r(v277, v274, v273));
							v282 = cge_r(v261, splat(v272 as u32));
							v284 = bsl_r(v282, add_r(v271, v280), v271);
							v285 = v272.wrapping_shl(1u32 as u32);
							if ((v285 < 8u32)) {
								(v271, v272, v273) = (v284, v285, v280);
								continue 'l32;
							} else {
								v289 = { let v = words2(v284); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v289; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(4 * r), v.0[r]); } }
								v291 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v284, v260), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v294 = fla(cx.fp as u64 + 63748, 8);
								v295 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(4 * r))));
								v296 = (((cx.fp as u64 + 64000).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v296 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v298 = fla(cx.fp as u64 + 65024, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v8, 8);
								(v301, v302, v303, v304) = (v280, v218, v219, v220);
								break 'b38;
							}
						}
					} else {
						v269 = fla(cx.fp as u64 + 64000, 4);
						(v316, v317, v318) = (v260, 1u32, v218);
						'l33: loop {
							v319 = { let v = words2(v316); let l = words2(splat(v317 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v320 = iota(cx.lid0 % 32);
							v322 = cge_r(v320, splat(v317 as u32));
							v323 = bic_r(v8, v322);
							v325 = bsl_r(v323, v316, bsl_r(v322, v319, v318));
							v327 = cge_r(v261, splat(v317 as u32));
							v329 = bsl_r(v327, add_r(v316, v325), v316);
							v330 = v317.wrapping_shl(1u32 as u32);
							if ((v330 < 8u32)) {
								(v316, v317, v318) = (v329, v330, v325);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<2> = v329; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(4 * r), v.0[r]); } }
									v336 = ceq_r(v261, splat(7u32 as u32));
									v337 = any(&v336);
									if v337 {
										v341 = add64(splat64(v42 as u64), mul64(cat_w(v262, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v342 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(4 * r))));
										{ let i = words2(v262); stj_u32(v336, v342, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v263 <= 8u32)) {
										v350 = clt_r(v261, splat(v263 as u32));
										v351 = bic_r(v8, v350);
										v355 = ld_u32(base_on(&v350, 0u64.wrapping_add((v42 as u64))), ix_on(v350, v261), 4);
										v357 = bsl_r(v351, splat(0u32 as u32), bsl_r(v350, v355, v219));
										(v367, v368, v369) = (v357, 1u32, v220);
										'l52: loop {
											v370 = { let v = words2(v367); let l = words2(splat(v368 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v372 = cge_r(v320, splat(v368 as u32));
											v373 = bic_r(v8, v372);
											v375 = bsl_r(v373, v367, bsl_r(v372, v370, v369));
											v377 = cge_r(v261, splat(v368 as u32));
											v379 = bsl_r(v377, add_r(v367, v375), v367);
											v380 = v368.wrapping_shl(1u32 as u32);
											if ((v380 < 8u32)) {
												(v367, v368, v369) = (v379, v380, v375);
												continue 'l52;
											} else {
												v384 = fla(cx.fp as u64 + 63744, 8);
												v385 = sub_r(v379, v357);
												v387 = { let v = words2(v385); let l = words2(and_r(v262, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v388 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v387, v388), v260), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v392 = fla(cx.fp as u64 + 63748, 8);
												v393 = { let v = words2(v379); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v393, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v360, v361) = (v357, v375);
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v121 {
												'b69: {
													if v121 {
														if ((0u32 < v263)) {
															(v415, v416) = (0u32, 0u32);
															'l75: loop {
																v419 = v42.wrapping_add((((v415 as u64)).wrapping_mul(4u64)));
																v420 = (((v419 as u64)) as *const u32).read_unaligned();
																(((v419 as u64)) as *mut u32).write_unaligned(v416);
																v422 = v416.wrapping_add(v420);
																if v121 {
																	v435 = v415.wrapping_add(1u32);
																	if v121 {
																		if ((v435 < v263)) {
																			(v415, v416) = (v435, v422);
																			continue 'l75;
																		} else {
																			v424 = v422;
																			break 'b69;
																		}
																	} else {
																		v424 = v422;
																		break 'b69;
																	}
																} else {
																	v424 = v422;
																	break 'b69;
																}
															}
														} else {
															v424 = 0u32;
															break 'b69;
														}
													} else {
														v424 = 0u32;
														break 'b69;
													}
												}
												(((v42.wrapping_add((((v263 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v424);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v399 = fla(cx.fp as u64 + 63744, 8);
										v403 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v262, 4);
										v404 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v403, v404), v260), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v408 = fla(cx.fp as u64 + 63748, 8);
										v412 = (((v42.wrapping_add((((v263 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v412 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v360, v361) = (v219, v220);
										break 'b66;
									}
								}
								v363 = fla(cx.fp as u64 + 63744, 8);
								v364 = fla(cx.fp as u64 + 65024, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v8, 8);
								(v301, v302, v303, v304) = (v217, v325, v360, v361);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v305 = fla(cx.fp as u64 + 65024, 8);
					v306 = fla(cx.fp as u64 + 59136, 8);
					cpy(at((cx.fp as u64 + 59136), iota(0), 8), at((cx.fp as u64 + 65024), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 58880), iota(0), 8), at((cx.fp as u64 + 59136), iota(0), 8), &v8, 8);
					v309 = fla(cx.fp as u64 + 59392, 8);
					v310 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v254.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v311 = v310;
					v312 = bic_r(v8, v311);
					v314 = bsl_r(v312, splat(0u32 as u32), bsl_r(v311, splat(1u32 as u32), v221));
					if v264 {
						v443 = fla(cx.fp as u64 + 64000, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(4 * r), v.0[r]); } }
						(v448, v449, v450) = (v314, 1u32, v222);
						'l44: loop {
							v451 = { let v = words2(v448); let l = words2(splat(v449 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v452 = iota(cx.lid0 % 32);
							v454 = cge_r(v452, splat(v449 as u32));
							v455 = bic_r(v8, v454);
							v457 = bsl_r(v455, v448, bsl_r(v454, v451, v450));
							v459 = cge_r(v261, splat(v449 as u32));
							v461 = bsl_r(v459, add_r(v448, v457), v448);
							v462 = v449.wrapping_shl(1u32 as u32);
							if ((v462 < 8u32)) {
								(v448, v449, v450) = (v461, v462, v457);
								continue 'l44;
							} else {
								v466 = { let v = words2(v461); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v466; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(4 * r), v.0[r]); } }
								v468 = fla(cx.fp as u64 + 63744, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v461, v314), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v471 = fla(cx.fp as u64 + 63748, 8);
								v472 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(4 * r))));
								v473 = (((cx.fp as u64 + 64000).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v473 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v8, 8);
								(v477, v478, v479, v480) = (v457, v223, v224, v225);
								break 'b55;
							}
						}
					} else {
						v446 = fla(cx.fp as u64 + 64000, 4);
						(v486, v487, v488) = (v314, 1u32, v223);
						'l45: loop {
							v489 = { let v = words2(v486); let l = words2(splat(v487 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v490 = iota(cx.lid0 % 32);
							v492 = cge_r(v490, splat(v487 as u32));
							v493 = bic_r(v8, v492);
							v495 = bsl_r(v493, v486, bsl_r(v492, v489, v488));
							v497 = cge_r(v261, splat(v487 as u32));
							v499 = bsl_r(v497, add_r(v486, v495), v486);
							v500 = v487.wrapping_shl(1u32 as u32);
							if ((v500 < 8u32)) {
								(v486, v487, v488) = (v499, v500, v495);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<2> = v499; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64000)) as *mut u32).add(4 * r), v.0[r]); } }
									v506 = ceq_r(v261, splat(7u32 as u32));
									v507 = any(&v506);
									if v507 {
										v511 = add64(splat64(v42 as u64), mul64(cat_w(v262, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v512 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(4 * r))));
										{ let i = words2(v262); stj_u32(v506, v512, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v263 <= 8u32)) {
										v520 = clt_r(v261, splat(v263 as u32));
										v521 = bic_r(v8, v520);
										v525 = ld_u32(base_on(&v520, 0u64.wrapping_add((v42 as u64))), ix_on(v520, v261), 4);
										v527 = bsl_r(v521, splat(0u32 as u32), bsl_r(v520, v525, v224));
										(v536, v537, v538) = (v527, 1u32, v225);
										'l79: loop {
											v539 = { let v = words2(v536); let l = words2(splat(v537 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v541 = cge_r(v490, splat(v537 as u32));
											v542 = bic_r(v8, v541);
											v544 = bsl_r(v542, v536, bsl_r(v541, v539, v538));
											v546 = cge_r(v261, splat(v537 as u32));
											v548 = bsl_r(v546, add_r(v536, v544), v536);
											v549 = v537.wrapping_shl(1u32 as u32);
											if ((v549 < 8u32)) {
												(v536, v537, v538) = (v548, v549, v544);
												continue 'l79;
											} else {
												v553 = fla(cx.fp as u64 + 63744, 8);
												v554 = sub_r(v548, v527);
												v556 = { let v = words2(v554); let l = words2(and_r(v262, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v557 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v556, v557), v314), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v561 = fla(cx.fp as u64 + 63748, 8);
												v562 = { let v = words2(v548); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v562, |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v530, v531) = (v527, v544);
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v121 {
												'b98: {
													if v121 {
														if ((0u32 < v263)) {
															(v584, v585) = (0u32, 0u32);
															'l102: loop {
																v588 = v42.wrapping_add((((v584 as u64)).wrapping_mul(4u64)));
																v589 = (((v588 as u64)) as *const u32).read_unaligned();
																(((v588 as u64)) as *mut u32).write_unaligned(v585);
																v591 = v585.wrapping_add(v589);
																if v121 {
																	v604 = v584.wrapping_add(1u32);
																	if v121 {
																		if ((v604 < v263)) {
																			(v584, v585) = (v604, v591);
																			continue 'l102;
																		} else {
																			v593 = v591;
																			break 'b98;
																		}
																	} else {
																		v593 = v591;
																		break 'b98;
																	}
																} else {
																	v593 = v591;
																	break 'b98;
																}
															}
														} else {
															v593 = 0u32;
															break 'b98;
														}
													} else {
														v593 = 0u32;
														break 'b98;
													}
												}
												(((v42.wrapping_add((((v263 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v593);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v568 = fla(cx.fp as u64 + 63744, 8);
										v572 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v262, 4);
										v573 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64000)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v572, v573), v314), |j| (((cx.fp as u64 + 63744)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v577 = fla(cx.fp as u64 + 63748, 8);
										v581 = (((v42.wrapping_add((((v263 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v581 as u32), |j| (((cx.fp as u64 + 63748)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v530, v531) = (v224, v225);
										break 'b95;
									}
								}
								v533 = fla(cx.fp as u64 + 63744, 8);
								cpy(at((cx.fp as u64 + 65024), iota(0), 8), at((cx.fp as u64 + 63744), iota(0), 8), &v8, 8);
								(v477, v478, v479, v480) = (v222, v495, v530, v531);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v481 = fla(cx.fp as u64 + 59648, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 65024), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 59392), iota(0), 8), at((cx.fp as u64 + 59648), iota(0), 8), &v8, 8);
					v484 = any(&v257);
					if v484 {
						'b76: {
							v612 = ld_u32(((cx.fp as u64 + 58880)) as *const u8, iota(0), 8);
							v613 = add_r(v226, v612);
							v614 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
							v615 = add_r(v227, v614);
							v616 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v617 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v618 = fla(cx.fp as u64 + 54288, 64);
							v619 = ld_u32(((cx.fp as u64 + 54288)) as *const u8, iota(0), 64);
							v620 = (((cx.fp as u64 + 54288).wrapping_add(first(&v257) as u64 * 64)) as *const u32).read_unaligned();
							v621 = fla(cx.fp as u64 + 54292, 64);
							v622 = ld_u32(((cx.fp as u64 + 54292)) as *const u8, iota(0), 64);
							v624 = lda_u32(add64(v617, splat64(16u64 as u64)), v257);
							v626 = cne_r(v624, splat(0u32 as u32));
							v627 = and_r(v257, v626);
							v628 = bic_r(v257, v626);
							v630 = bsl_r(v628, splat(v620 as u32), bsl_r(v627, v622, v228));
							v631 = bsl_r(v257, v630, v229);
							v635 = lda_u32(add64(v616, cat_w(add_r(v631, v248), R([vdupq_n_u32(0); 2]))), v257);
							v636 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v637 = fla(cx.fp as u64 + 54308, 64);
							v638 = ld_u32(((cx.fp as u64 + 54308)) as *const u8, iota(0), 64);
							v639 = mul_r(splat(4u32 as u32), v613);
							sta_u32(add64(v636, cat_w(add_r(v638, v639), R([vdupq_n_u32(0); 2]))), v257, v635);
							v644 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v645 = fla(cx.fp as u64 + 54312, 64);
							v646 = ld_u32(((cx.fp as u64 + 54312)) as *const u8, iota(0), 64);
							v649 = add64(v644, cat_w(add_r(v646, v639), R([vdupq_n_u32(0); 2])));
							v650 = and_r(v257, v311);
							v651 = bic_r(v257, v311);
							v653 = bsl_r(v651, splat(4294967295u32 as u32), bsl_r(v650, splat(1u32 as u32), v230));
							sta_u32(v649, v257, v653);
							v655 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
							v656 = fla(cx.fp as u64 + 54320, 64);
							v657 = ld_u32(((cx.fp as u64 + 54320)) as *const u8, iota(0), 64);
							sta_u32(add64(v655, cat_w(add_r(v657, v639), R([vdupq_n_u32(0); 2]))), v257, v615);
							v662 = fla(cx.fp as u64 + 47800, 208);
							v663 = ld_u64(((cx.fp as u64 + 47800)) as *const u8, iota(0), 208);
							v665 = lda_u32(add64(v663, splat64(12u64 as u64)), v650);
							v668 = and_r(v310, cne_r(v665, splat(0u32 as u32)));
							v669 = and_r(v257, v668);
							v670 = bic_r(v257, v668);
							v671 = any(&v669);
							if v671 {
								v690 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
								v691 = fla(cx.fp as u64 + 54332, 64);
								v692 = ld_u32(((cx.fp as u64 + 54332)) as *const u8, iota(0), 64);
								sta_u32(add64(v690, cat_w(add_r(v692, mul_r(splat(4u32 as u32), v615)), R([vdupq_n_u32(0); 2]))), v669, v635);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v700 = any(&v670);
						if v700 {
							v702 = and_r(v670, v311);
							v703 = any(&v702);
							if v703 {
								v706 = fla(cx.fp as u64 + 61952, 208);
								cpy(at((cx.fp as u64 + 61952), iota(0), 208), at((cx.fp as u64 + 47616), iota(0), 208), &v702, 208);
								v708 = fla(cx.fp as u64 + 62136, 208);
								v709 = ld_u64(((cx.fp as u64 + 62136)) as *const u8, iota(0), 208);
								v711 = lda_u32(add64(v709, splat64(0u64 as u64)), v702);
								v712 = bsl_r(v702, v711, v231);
								(v715, v716, v717) = (v702, splat(0u32 as u32), v232);
								'l101: loop {
									v718 = any(&v715);
									if v718 {
										v721 = clt_r(v716, v712);
										v722 = and_r(v715, v721);
										v723 = any(&v722);
										if v723 {
											v727 = lda_u64(add64(v193, splat64(336u64 as u64)), v722);
											v729 = bsl_r(v722, (lo::<2, 4>(v727)), v717);
											v730 = (words2(v716)[first(&v722)] as u32);
											v731 = i52c0e77caee34fad(Cx { fp: cx.fp.wrapping_add(61952), ..cx }, v722, v194, v635, splat(v730 as u32));
											v732 = add_r(v729, splat(40u32 as u32));
											v734 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v722, v193, v732, v615, v730, v731);
											if v723 {
												v738 = bsl_r(v722, add_r(v716, splat(1u32 as u32)), v716);
												(v715, v716, v717) = (v722, v738, v729);
												continue 'l101;
											} else {
												(v674, v675, v676, v677, v678) = (v630, v631, v653, v712, v729);
												break 'b72;
											}
										} else {
											(v674, v675, v676, v677, v678) = (v630, v631, v653, v712, v717);
											break 'b72;
										}
									} else {
										(v674, v675, v676, v677, v678) = (v630, v631, v653, v712, v717);
										break 'b72;
									}
								}
							} else {
								(v674, v675, v676, v677, v678) = (v630, v631, v653, v231, v232);
								break 'b72;
							}
						} else {
							(v674, v675, v676, v677, v678) = (v630, v631, v653, v231, v232);
							break 'b72;
						}
					} else {
						(v674, v675, v676, v677, v678) = (v228, v229, v230, v231, v232);
						break 'b72;
					}
				}
				v679 = fla(cx.fp as u64 + 58884, 8);
				v680 = ld_u32(((cx.fp as u64 + 58884)) as *const u8, iota(0), 8);
				v681 = (((cx.fp as u64 + 58884).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v682 = add_r(v226, splat(v681 as u32));
				v683 = fla(cx.fp as u64 + 59396, 8);
				v684 = ld_u32(((cx.fp as u64 + 59396)) as *const u8, iota(0), 8);
				v685 = (((cx.fp as u64 + 59396).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v686 = add_r(v227, splat(v685 as u32));
				v687 = v214.wrapping_add(v91);
				if ((v687 < 64u32)) {
					(v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231, v232) = (v687, v254, v260, v301, v302, v303, v304, v314, v477, v478, v479, v480, v682, v686, v674, v675, v676, v677, v678);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `ix_rank`, called.
pub(super) unsafe fn i1cfff6b5eca1cf5c(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v23: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = ica25aadef6348803(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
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

