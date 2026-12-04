//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `kill_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02dd7dc3aa4626dc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v12 = mul_r(splat(4u32 as u32), a1);
		v13 = add_r(splat(v9 as u32), v12);
		v16 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v13), 1);
		v17 = mul_r(splat(4u32 as u32), a2);
		v18 = add_r(splat(v9 as u32), v17);
		v21 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = cne_r(v16, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v16, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(v11 as u32), v12);
			v32 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v29), 1);
			v33 = add_r(splat(v11 as u32), v17);
			v36 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v33), 1);
			v38 = cne_r(v32, v36);
			v39 = and_r(v26, v38);
			v41 = bsl_r(v39, clt_r(v32, v36), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v45 = bsl_r(v43, clt_r(a1, a2), v41);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v25;
			break 'b3;
		}
	}
	return v48;
}

/// `merge_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02dd9f5679b5575c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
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
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v159: u32;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v198: u32;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
									v148 = fla(cx.fp as u64 + 27904, 216);
									v149 = fla(cx.fp as u64 + 34816, 216);
									v150 = (l64(v146)[first(&v115)] as u64);
									v152 = eq64(v146, splat64(v150 as u64));
									v153 = bic_r(v115, v152);
									v154 = any(&v153);
									if v154 {
										i2330934dfd4f2c9c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, false);
										v163 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									} else {
										if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v150, v142, v145, false);
										v167 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									}
								}
								'b35: {
									cpy(at((cx.fp as u64 + 27904), iota(0), 216), at((cx.fp as u64 + 34816), iota(0), 216), &v115, 216);
									v171 = fla(cx.fp as u64 + 41728, 64);
									v172 = v142.wrapping_add(4u64);
									v173 = (((v172 as u64)) as *const u32).read_unaligned();
									v174 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v173 as u32));
									v175 = fla(cx.fp as u64 + 28116, 216);
									v176 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
									v177 = fla(cx.fp as u64 + 43776, 64);
									v178 = (l64(v174)[first(&v115)] as u64);
									v180 = eq64(v174, splat64(v178 as u64));
									v181 = bic_r(v115, v180);
									v182 = any(&v181);
									if v182 {
										iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v174, v176);
										v185 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									} else {
										i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v178, v176);
										v189 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									}
								}
								cpy(at((cx.fp as u64 + 41728), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v115, 64);
								v193 = (((v172 as u64)) as *const u32).read_unaligned();
								v194 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v193 as u32));
								v195 = fla(cx.fp as u64 + 41740, 64);
								v196 = ld_u32(((cx.fp as u64 + 41740)) as *const u8, iota(0), 64);
								v157 = v196;
								break 'b27;
							} else {
								v157 = splat(v44 as u32);
								break 'b27;
							}
						}
						v159 = (words1(bsl_r(v137, splat(0u32 as u32), v157))[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v159);
						if v62 {
							v198 = v85.wrapping_add(1u32);
							if v62 {
								if ((v198 < v47)) {
									v85 = v198;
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

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03291fb6b2d4d64e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = i6f804c0355479e98(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i032f4aae7aee8517(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v24: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v119: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v121: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v231: bool;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v233: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v178: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v191: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v310: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v275: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v322: bool;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v288: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v689: u64;
	let mut v693: R<2>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v340: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v324: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v515: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v709: R<1>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v718: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<2>;
	let mut v721: R<1>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v702: R<1>;
	let mut v703: R<2>;
	let mut v354: bool;
	let mut v537: bool;
	let mut v516: R<2>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v730: bool;
	let mut v724: R<1>;
	let mut v725: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v356: R<2>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v732: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v787: R<1>;
	let mut v788: R<2>;
	let mut v790: R<2>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v546: R<2>;
	let mut v548: R<1>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v556: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v569: R<2>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v744: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v751: R<2>;
	let mut v753: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v766: R<2>;
	let mut v774: R<2>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v733: R<1>;
	let mut v734: R<2>;
	let mut v735: R<1>;
	let mut v802: bool;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v410: R<2>;
	let mut v583: R<1>;
	let mut v600: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<2>;
	let mut v780: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v804: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v615: bool;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v805: R<2>;
	let mut v806: R<1>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v490: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v617: R<2>;
	let mut v821: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v648: R<2>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v665: R<2>;
	let mut v673: R<2>;
	let mut v674: R<1>;
	let mut v675: bool;
	let mut v618: R<2>;
	let mut v619: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v444: bool;
	let mut v679: R<1>;
	let mut v859: R<1>;
	let mut v863: R<2>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v823: R<1>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v828: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v841: R<2>;
	let mut v849: R<2>;
	let mut v850: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v876: R<1>;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v472: R<2>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v486: R<1>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v39 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v41 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v47 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v48 = add_r(a2, splat(0u32 as u32));
		v51 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v48), 1);
		v52 = add_r(a2, splat(4u32 as u32));
		v55 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v52), 1);
		v56 = add_r(a2, splat(8u32 as u32));
		v59 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v56), 1);
		v60 = add_r(a2, splat(12u32 as u32));
		v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v60), 1);
		v64 = add_r(a2, splat(16u32 as u32));
		v67 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v64), 1);
		v68 = add_r(a2, splat(24u32 as u32));
		v71 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v68), 1);
		v72 = add_r(a2, splat(32u32 as u32));
		v75 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v72), 1);
		v76 = add_r(a2, splat(40u32 as u32));
		v79 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v76), 1);
		v80 = ceq_r(v51, splat(1u32 as u32));
		v81 = ceq_r(v51, splat(3u32 as u32));
		v83 = orr_r(v80, v81);
		v84 = and_r(v7, v83);
		v85 = any(&v84);
		if v85 {
			v88 = ceq_r(v55, splat(0u32 as u32));
			v89 = and_r(v84, v88);
			v90 = bic_r(v84, v89);
			v91 = any(&v90);
			if v91 {
				v101 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v102 = cat_w(v55, R([vdupq_n_u32(0); 1]));
				v104 = lo::<1, 2>(bsl_w(v90, { let w0 = l64(v101); let w1 = l64(v102); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v105 = add64(v101, splat64(63u64 as u64));
				v107 = add64(bsl_w(v90, { let w0 = l64(v105); let w1 = l64(v102); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v110 = lt64(v107, cat_w(v59, R([vdupq_n_u32(0); 1])));
				v111 = bic_r(v90, v110);
				v113 = bsl_r(v111, v59, (lo::<1, 2>(v107)));
				(v116, v117, v118) = (v90, v104, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v119 = any(&v116);
						if v119 {
							v126 = clt_r(v117, v113);
							v127 = and_r(v116, v126);
							v128 = any(&v127);
							if v128 {
								'b25: {
									v131 = ieaade22132379632(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, a0, a3, v117);
									v132 = v131;
									v134 = sub64(v132, v71);
									v135 = v81;
									v136 = and_r(v127, v135);
									v137 = any(&v136);
									if v137 {
										v140 = cat_w(v117, R([vdupq_n_u32(0); 1]));
										v143 = mul64(v140, cat_w((lo::<1, 2>(v75)), R([vdupq_n_u32(0); 1])));
										v144 = cat_w(v117, R([vdupq_n_u32(0); 1]));
										v150 = shl64(mul64(v144, sar64(v75, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v155 = sub64(v134, add64(v150, shr64(v143, (16u64 as u32) % 64)));
										v158 = bsl_w(v136, sub64(v155, v79), v134);
										v161 = v158;
										break 'b25;
									} else {
										v161 = v134;
										break 'b25;
									}
								}
								v163 = mul64(cat_w(v117, R([vdupq_n_u32(0); 1])), v102);
								v165 = ge64(v163, add64(v101, splat64(64u64 as u64)));
								v169 = orr_r(v165, ge64(v101, add64(v163, v102)));
								v170 = and_r(v127, v169);
								v171 = bic_r(v127, v170);
								v173 = ge64(v163, v101);
								v174 = bic_r(v171, v173);
								v178 = shlv64(v161, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v163, v101))), R([vdupq_n_u32(0); 1]))), splat(63)));
								v186 = bsl_w(v127, orr_r(v118, bsl_w(v171, bsl_w(v174, shrv64(v161, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v101, v163))), R([vdupq_n_u32(0); 1]))), splat(63))), v178), splat64(0u64 as u64))), v118);
								v187 = bic_r(v127, v89);
								v188 = any(&v187);
								if v188 {
									v191 = bsl_r(v187, add_r(v117, splat(1u32 as u32)), v117);
									(v116, v117, v118) = (v187, v191, v186);
									continue 'l6;
								} else {
									v121 = v186;
									break 'b16;
								}
							} else {
								v121 = v118;
								break 'b16;
							}
						} else {
							v121 = v118;
							break 'b16;
						}
					}
					v122 = bsl_w(v90, v121, splat64(0u64 as u64));
					v123 = orr_r(v89, v90);
					(v94, v95, v96) = (v123, v121, v122);
					break 'b5;
				}
			} else {
				(v94, v95, v96) = (v89, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v94, v95, v96) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v97 = bic_r(v7, v94);
		v98 = any(&v97);
		if v98 {
			'b18: {
				v195 = ceq_r(v51, splat(2u32 as u32));
				v196 = and_r(v97, v195);
				v197 = any(&v196);
				if v197 {
					v203 = ceq_r(a4, splat(0u32 as u32));
					v204 = bic_r(v196, v203);
					v205 = bsl_r(v204, v63, v55);
					v207 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v208 = cat_w(v205, R([vdupq_n_u32(0); 1]));
					v210 = lo::<1, 2>(bsl_w(v196, { let w0 = l64(v207); let w1 = l64(v208); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v211 = add64(v207, splat64(63u64 as u64));
					v213 = add64(bsl_w(v196, { let w0 = l64(v211); let w1 = l64(v208); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v216 = lt64(v213, cat_w(v67, R([vdupq_n_u32(0); 1])));
					v217 = bic_r(v196, v216);
					v219 = bsl_r(v217, v67, (lo::<1, 2>(v213)));
					(v228, v229, v230) = (v196, v210, v95);
					'l17: loop {
						'b28: {
							v231 = any(&v228);
							if v231 {
								v239 = clt_r(v229, v219);
								v240 = and_r(v228, v239);
								v241 = any(&v240);
								if v241 {
									'b38: {
										v244 = i07c24db699a1eb4e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v240, a0, a3, v229);
										v245 = and_r(v240, v203);
										v246 = bic_r(v240, v203);
										v247 = any(&v245);
										if v247 {
											v250 = ieaade22132379632(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v245, a0, a3, v244);
											v251 = v250;
											v253 = sub64(v251, v71);
											v256 = v253;
											break 'b38;
										} else {
											v256 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v258 = bsl_w(v246, cat_w(v244, R([vdupq_n_u32(0); 1])), v256);
									v260 = mul64(cat_w(v229, R([vdupq_n_u32(0); 1])), v208);
									v262 = ge64(v260, add64(v207, splat64(64u64 as u64)));
									v266 = orr_r(v262, ge64(v207, add64(v260, v208)));
									v267 = and_r(v240, v266);
									v268 = bic_r(v240, v267);
									v270 = ge64(v260, v207);
									v271 = bic_r(v268, v270);
									v275 = shlv64(v258, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v260, v207))), R([vdupq_n_u32(0); 1]))), splat(63)));
									v283 = bsl_w(v240, orr_r(v230, bsl_w(v268, bsl_w(v271, shrv64(v258, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v207, v260))), R([vdupq_n_u32(0); 1]))), splat(63))), v275), splat64(0u64 as u64))), v230);
									v284 = bic_r(v240, v94);
									v285 = any(&v284);
									if v285 {
										v288 = bsl_r(v284, add_r(v229, splat(1u32 as u32)), v229);
										(v228, v229, v230) = (v284, v288, v283);
										continue 'l17;
									} else {
										v233 = v283;
										break 'b28;
									}
								} else {
									v233 = v230;
									break 'b28;
								}
							} else {
								v233 = v230;
								break 'b28;
							}
						}
						v234 = bic_r(v196, v94);
						v235 = bsl_w(v234, v233, v96);
						v236 = orr_r(v94, v234);
						(v222, v223, v224) = (v236, v233, v235);
						break 'b18;
					}
				} else {
					(v222, v223, v224) = (v94, v95, v96);
					break 'b18;
				}
			}
			v225 = bic_r(v97, v222);
			v226 = any(&v225);
			if v226 {
				'b37: {
					v292 = ceq_r(v51, splat(4u32 as u32));
					v293 = and_r(v225, v292);
					v294 = any(&v293);
					if v294 {
						'b40: {
							v298 = ceq_r(a4, splat(0u32 as u32));
							v299 = and_r(v293, v298);
							v300 = any(&v299);
							if v300 {
								v310 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v319, v320, v321) = (v299, v67, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v322 = any(&v319);
										if v322 {
											v328 = cgt_r(sub_r(v320, v321), splat(1u32 as u32));
											v329 = and_r(v319, v328);
											v330 = any(&v329);
											if v330 {
												v334 = R(core::array::from_fn(|r| vshlq_u32(add_r(v321, v320).0[r], vdupq_n_s32(-1))));
												v337 = add_r(add_r(splat(v41 as u32), mul_r(v334, splat(v43 as u32))), splat(48u32 as u32));
												v340 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v329, v337), 1);
												v342 = ge64(v310, v340);
												v343 = and_r(v329, v342);
												v344 = bic_r(v329, v342);
												v345 = bsl_r(v343, v334, v321);
												v346 = bsl_r(v344, v334, v320);
												v347 = bic_r(v329, v222);
												(v319, v320, v321) = (v347, v346, v345);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v324 = bic_r(v299, v222);
									(v350, v351, v352, v353) = (v324, v321, v24, v223);
									'l59: loop {
										'b76: {
											v354 = any(&v350);
											if v354 {
												v361 = clt_r(v351, v67);
												v362 = and_r(v350, v361);
												v363 = any(&v362);
												if v363 {
													'b96: {
														v367 = add_r(splat(v41 as u32), mul_r(v351, splat(v43 as u32)));
														v368 = add_r(v367, splat(48u32 as u32));
														v371 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v362, v368), 1);
														v372 = add64(v310, splat64(64u64 as u64));
														v374 = ge64(v371, v372);
														v375 = and_r(v362, v374);
														v376 = orr_r(v352, v375);
														v377 = bic_r(v362, v376);
														v378 = bic_r(v377, v222);
														v379 = any(&v378);
														if v379 {
															v384 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v378, v367), 1);
															v385 = add_r(v367, splat(8u32 as u32));
															v388 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v378, v385), 1);
															v389 = v388;
															v390 = v384;
															v391 = sub64(v389, v390);
															v392 = { let w0 = l64(v391); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v394 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v392)));
															v395 = mul_r(v351, splat(128u32 as u32));
															v396 = sub_r(v59, v395);
															v398 = clt_r(splat(128u32 as u32), v396);
															v399 = bic_r(v378, v398);
															v400 = bsl_r(v399, v396, splat(128u32 as u32));
															v402 = ceq_r(v394, splat(0u32 as u32));
															v403 = and_r(v378, v402);
															v404 = bic_r(v378, v376);
															v405 = bic_r(v404, v403);
															v406 = bic_r(v405, v222);
															v407 = any(&v406);
															if v407 {
																'b108: {
																	v413 = ge64(v371, v310);
																	v414 = bic_r(v406, v413);
																	v415 = any(&v414);
																	if v415 {
																		v418 = sub64(v310, v371);
																		v419 = cat_w(v394, R([vdupq_n_u32(0); 1]));
																		v422 = bsl_r(v414, (lo::<1, 2>(bsl_w(v414, { let w0 = l64(v418); let w1 = l64(v419); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(0u32 as u32));
																		v425 = v422;
																		break 'b108;
																	} else {
																		v425 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v426 = add64(v310, splat64(63u64 as u64));
																v427 = sub64(v426, v371);
																v428 = cat_w(v394, R([vdupq_n_u32(0); 1]));
																v431 = add_r((lo::<1, 2>(bsl_w(v406, { let w0 = l64(v427); let w1 = l64(v428); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v433 = clt_r(v400, v431);
																v434 = bic_r(v406, v433);
																v435 = bsl_r(v434, v431, v400);
																v437 = lt64(v426, v371);
																v438 = and_r(v406, v437);
																v439 = bsl_r(v438, splat(0u32 as u32), v435);
																(v441, v442, v443) = (v406, v425, v353);
																'l114: loop {
																	v444 = any(&v441);
																	if v444 {
																		v447 = clt_r(v442, v439);
																		v448 = and_r(v441, v447);
																		v449 = any(&v448);
																		if v449 {
																			v453 = ieaade22132379632(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v448, a0, a3, add_r(v395, v442));
																			v455 = sub64(v453, v390);
																			v458 = add64(v371, mul64(cat_w(v442, R([vdupq_n_u32(0); 1])), v428));
																			v459 = ge64(v458, v372);
																			v463 = orr_r(v459, ge64(v310, add64(v458, v428)));
																			v464 = and_r(v448, v463);
																			v465 = bic_r(v448, v464);
																			v467 = ge64(v458, v310);
																			v468 = bic_r(v465, v467);
																			v472 = shlv64(v455, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v458, v310))), R([vdupq_n_u32(0); 1]))), splat(63)));
																			v480 = bsl_w(v448, orr_r(v443, bsl_w(v465, bsl_w(v468, shrv64(v455, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v310, v458))), R([vdupq_n_u32(0); 1]))), splat(63))), v472), splat64(0u64 as u64))), v443);
																			v481 = bic_r(v448, v222);
																			v482 = any(&v481);
																			if v482 {
																				v486 = bsl_r(v481, add_r(v442, splat(1u32 as u32)), v442);
																				(v441, v442, v443) = (v481, v486, v480);
																				continue 'l114;
																			} else {
																				v410 = v480;
																				break 'b96;
																			}
																		} else {
																			v410 = v443;
																			break 'b96;
																		}
																	} else {
																		v410 = v443;
																		break 'b96;
																	}
																}
															} else {
																v410 = v353;
																break 'b96;
															}
														} else {
															v410 = v353;
															break 'b96;
														}
													}
													if v379 {
														v490 = bsl_r(v378, add_r(v351, splat(1u32 as u32)), v351);
														(v350, v351, v352, v353) = (v378, v490, v376, v410);
														continue 'l59;
													} else {
														v356 = v410;
														break 'b76;
													}
												} else {
													v356 = v353;
													break 'b76;
												}
											} else {
												v356 = v353;
												break 'b76;
											}
										}
										v357 = bsl_w(v324, v356, v224);
										v358 = orr_r(v222, v324);
										(v313, v314, v315) = (v358, v356, v357);
										break 'b40;
									}
								}
							} else {
								(v313, v314, v315) = (v222, v223, v224);
								break 'b40;
							}
						}
						v316 = bic_r(v293, v313);
						v317 = any(&v316);
						if v317 {
							'b61: {
								v494 = cgt_r(v55, splat(0u32 as u32));
								v495 = and_r(v316, v494);
								v496 = any(&v495);
								if v496 {
									v500 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v501 = cat_w(v55, R([vdupq_n_u32(0); 1]));
									v503 = lo::<1, 2>(bsl_w(v495, { let w0 = l64(v500); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v504 = add64(v500, splat64(63u64 as u64));
									v506 = add64(bsl_w(v495, { let w0 = l64(v504); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v509 = lt64(v506, cat_w(v67, R([vdupq_n_u32(0); 1])));
									v510 = bic_r(v495, v509);
									v512 = bsl_r(v510, v67, (lo::<1, 2>(v506)));
									(v534, v535, v536) = (v495, v503, v314);
									'l60: loop {
										v537 = any(&v534);
										if v537 {
											v540 = clt_r(v535, v512);
											v541 = and_r(v534, v540);
											v542 = any(&v541);
											if v542 {
												v546 = mul64(cat_w(v535, R([vdupq_n_u32(0); 1])), v501);
												v548 = add_r(splat(v41 as u32), mul_r(v535, splat(v43 as u32)));
												v551 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v541, v548), 1);
												v552 = v551;
												v554 = sub64(v552, v71);
												v556 = ge64(v546, add64(v500, splat64(64u64 as u64)));
												v560 = orr_r(v556, ge64(v500, add64(v546, v501)));
												v561 = and_r(v541, v560);
												v562 = bic_r(v541, v561);
												v564 = ge64(v546, v500);
												v565 = bic_r(v562, v564);
												v569 = shlv64(v554, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v546, v500))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v577 = bsl_w(v541, orr_r(v536, bsl_w(v562, bsl_w(v565, shrv64(v554, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v500, v546))), R([vdupq_n_u32(0); 1]))), splat(63))), v569), splat64(0u64 as u64))), v536);
												v578 = bic_r(v541, v313);
												v579 = any(&v578);
												if v579 {
													v583 = bsl_r(v578, add_r(v535, splat(1u32 as u32)), v535);
													(v534, v535, v536) = (v578, v583, v577);
													continue 'l60;
												} else {
													v515 = v577;
													break 'b61;
												}
											} else {
												v515 = v536;
												break 'b61;
											}
										} else {
											v515 = v536;
											break 'b61;
										}
									}
								} else {
									v515 = v314;
									break 'b61;
								}
							}
							v516 = cat_w(v67, R([vdupq_n_u32(0); 1]));
							v522 = mul64(add64(shr64(add64(mul64(v516, cat_w(v55, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v524 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v525 = add64(v524, splat64(64u64 as u64));
							v527 = ge64(v522, v525);
							v528 = and_r(v316, v527);
							v529 = bsl_w(v528, v515, v315);
							v530 = orr_r(v313, v528);
							v531 = bic_r(v316, v530);
							v532 = any(&v531);
							if v532 {
								'b89: {
									v587 = lt64(v522, v524);
									v588 = and_r(v531, v587);
									v589 = bic_r(v531, v587);
									v590 = any(&v588);
									if v590 {
										v593 = sub64(v524, v522);
										v594 = cat_w(v63, R([vdupq_n_u32(0); 1]));
										v596 = lo::<1, 2>(bsl_w(v588, { let w0 = l64(v593); let w1 = l64(v594); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v599 = v596;
										break 'b89;
									} else {
										v599 = splat(v28 as u32);
										break 'b89;
									}
								}
								v600 = bsl_r(v589, splat(0u32 as u32), v599);
								v602 = sub64(add64(v524, splat64(63u64 as u64)), v522);
								v603 = cat_w(v63, R([vdupq_n_u32(0); 1]));
								v606 = add_r((lo::<1, 2>(bsl_w(v531, { let w0 = l64(v602); let w1 = l64(v603); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v608 = clt_r(v67, v606);
								v609 = bic_r(v531, v608);
								v610 = bsl_r(v609, v606, v67);
								(v612, v613, v614) = (v531, v600, v515);
								'l97: loop {
									'b111: {
										v615 = any(&v612);
										if v615 {
											v622 = clt_r(v613, v610);
											v623 = and_r(v612, v622);
											v624 = any(&v623);
											if v624 {
												v628 = add_r(splat(v41 as u32), mul_r(v613, splat(v43 as u32)));
												v629 = add_r(v628, splat(8u32 as u32));
												v632 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v623, v629), 1);
												v633 = v632;
												v636 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v623, v628), 1);
												v638 = sub64(v633, v636);
												v639 = { let w0 = l64(v638); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v641 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v639)));
												v642 = add_r(v628, splat(48u32 as u32));
												v645 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v623, v642), 1);
												v646 = shl64(v645, (7u64 as u32) % 64);
												v648 = orr_r(v646, cat_w(v641, R([vdupq_n_u32(0); 1])));
												v651 = add64(v522, mul64(cat_w(v613, R([vdupq_n_u32(0); 1])), v603));
												v652 = ge64(v651, v525);
												v656 = orr_r(v652, ge64(v524, add64(v651, v603)));
												v657 = and_r(v623, v656);
												v658 = bic_r(v623, v657);
												v660 = ge64(v651, v524);
												v661 = bic_r(v658, v660);
												v665 = shlv64(v648, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v651, v524))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v673 = bsl_w(v623, orr_r(v614, bsl_w(v658, bsl_w(v661, shrv64(v648, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v524, v651))), R([vdupq_n_u32(0); 1]))), splat(63))), v665), splat64(0u64 as u64))), v614);
												v674 = bic_r(v623, v530);
												v675 = any(&v674);
												if v675 {
													v679 = bsl_r(v674, add_r(v613, splat(1u32 as u32)), v613);
													(v612, v613, v614) = (v674, v679, v673);
													continue 'l97;
												} else {
													v617 = v673;
													break 'b111;
												}
											} else {
												v617 = v614;
												break 'b111;
											}
										} else {
											v617 = v614;
											break 'b111;
										}
									}
									v618 = bsl_w(v531, v617, v529);
									v619 = orr_r(v530, v531);
									(v303, v304, v305) = (v619, v617, v618);
									break 'b37;
								}
							} else {
								(v303, v304, v305) = (v530, v515, v529);
								break 'b37;
							}
						} else {
							(v303, v304, v305) = (v313, v314, v315);
							break 'b37;
						}
					} else {
						(v303, v304, v305) = (v222, v223, v224);
						break 'b37;
					}
				}
				v306 = bic_r(v225, v303);
				v307 = any(&v306);
				if v307 {
					'b58: {
						v683 = ceq_r(v51, splat(5u32 as u32));
						v684 = and_r(v306, v683);
						v685 = any(&v684);
						if v685 {
							'b63: {
								v689 = v39.wrapping_add(((v45 as u64)));
								v693 = add64(splat64(v689 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v47 as u32)), R([vdupq_n_u32(0); 1])));
								v695 = ceq_r(a4, splat(1u32 as u32));
								v696 = and_r(v684, v695);
								v697 = any(&v696);
								if v697 {
									v706 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v707 = cat_w(v55, R([vdupq_n_u32(0); 1]));
									v709 = lo::<1, 2>(bsl_w(v696, { let w0 = l64(v706); let w1 = l64(v707); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v710 = add64(v706, splat64(63u64 as u64));
									v712 = add64(bsl_w(v696, { let w0 = l64(v710); let w1 = l64(v707); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v715 = lt64(v712, cat_w(v67, R([vdupq_n_u32(0); 1])));
									v716 = bic_r(v696, v715);
									v718 = bsl_r(v716, v67, (lo::<1, 2>(v712)));
									(v727, v728, v729) = (v696, v709, v304);
									'l62: loop {
										'b83: {
											v730 = any(&v727);
											if v730 {
												v738 = clt_r(v728, v718);
												v739 = and_r(v727, v738);
												v740 = any(&v739);
												if v740 {
													v744 = mul64(cat_w(v728, R([vdupq_n_u32(0); 1])), v707);
													v748 = lda_u64(add64(v693, cat_w(mul_r(splat(8u32 as u32), v728), R([vdupq_n_u32(0); 1]))), v739);
													v749 = v748;
													v751 = sub64(v749, v71);
													v753 = ge64(v744, add64(v706, splat64(64u64 as u64)));
													v757 = orr_r(v753, ge64(v706, add64(v744, v707)));
													v758 = and_r(v739, v757);
													v759 = bic_r(v739, v758);
													v761 = ge64(v744, v706);
													v762 = bic_r(v759, v761);
													v766 = shlv64(v751, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v744, v706))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v774 = bsl_w(v739, orr_r(v729, bsl_w(v759, bsl_w(v762, shrv64(v751, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v706, v744))), R([vdupq_n_u32(0); 1]))), splat(63))), v766), splat64(0u64 as u64))), v729);
													v775 = bic_r(v739, v303);
													v776 = any(&v775);
													if v776 {
														v780 = bsl_r(v775, add_r(v728, splat(1u32 as u32)), v728);
														(v727, v728, v729) = (v775, v780, v774);
														continue 'l62;
													} else {
														v732 = v774;
														break 'b83;
													}
												} else {
													v732 = v729;
													break 'b83;
												}
											} else {
												v732 = v729;
												break 'b83;
											}
										}
										v733 = bic_r(v696, v303);
										v734 = bsl_w(v733, v732, v305);
										v735 = orr_r(v303, v733);
										(v721, v722, v723) = (v735, v732, v734);
										break 'b63;
									}
								} else {
									(v721, v722, v723) = (v303, v304, v305);
									break 'b63;
								}
							}
							v724 = bic_r(v684, v721);
							v725 = any(&v724);
							if v725 {
								v784 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v785 = cat_w(v63, R([vdupq_n_u32(0); 1]));
								v787 = lo::<1, 2>(bsl_w(v724, { let w0 = l64(v784); let w1 = l64(v785); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v788 = add64(v784, splat64(63u64 as u64));
								v790 = add64(bsl_w(v724, { let w0 = l64(v788); let w1 = l64(v785); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v793 = lt64(v790, cat_w(v59, R([vdupq_n_u32(0); 1])));
								v794 = bic_r(v724, v793);
								v796 = bsl_r(v794, v59, (lo::<1, 2>(v790)));
								(v799, v800, v801) = (v724, v787, v722);
								'l84: loop {
									'b100: {
										v802 = any(&v799);
										if v802 {
											v809 = clt_r(v800, v796);
											v810 = and_r(v799, v809);
											v811 = any(&v810);
											if v811 {
												v814 = ieaade22132379632(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v810, a0, a3, v800);
												v815 = v814;
												(v818, v819, v820) = (v810, splat(0u32 as u32), v67);
												'l107: loop {
													'b119: {
														v821 = any(&v818);
														if v821 {
															v853 = clt_r(v819, v820);
															v854 = and_r(v818, v853);
															v855 = any(&v854);
															if v855 {
																v859 = R(core::array::from_fn(|r| vshlq_u32(add_r(v819, v820).0[r], vdupq_n_s32(-1))));
																v863 = lda_u64(add64(v693, cat_w(mul_r(splat(8u32 as u32), v859), R([vdupq_n_u32(0); 1]))), v854);
																v866 = lt64s(v863, v815);
																v867 = and_r(v854, v866);
																v868 = bic_r(v854, v866);
																v870 = bsl_r(v867, add_r(v859, splat(1u32 as u32)), v819);
																v871 = bsl_r(v868, v859, v820);
																v872 = bic_r(v854, v721);
																(v818, v819, v820) = (v872, v870, v871);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v823 = bic_r(v810, v721);
													v825 = mul64(cat_w(v800, R([vdupq_n_u32(0); 1])), v785);
													v826 = cat_w(v819, R([vdupq_n_u32(0); 1]));
													v828 = ge64(v825, add64(v784, splat64(64u64 as u64)));
													v832 = orr_r(v828, ge64(v784, add64(v825, v785)));
													v833 = and_r(v823, v832);
													v834 = bic_r(v823, v833);
													v836 = ge64(v825, v784);
													v837 = bic_r(v834, v836);
													v841 = shlv64(v826, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v825, v784))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v849 = bsl_w(v823, orr_r(v801, bsl_w(v834, bsl_w(v837, shrv64(v826, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v784, v825))), R([vdupq_n_u32(0); 1]))), splat(63))), v841), splat64(0u64 as u64))), v801);
													v850 = any(&v823);
													if v850 {
														v876 = bsl_r(v823, add_r(v800, splat(1u32 as u32)), v800);
														(v799, v800, v801) = (v823, v876, v849);
														continue 'l84;
													} else {
														v804 = v849;
														break 'b100;
													}
												}
											} else {
												v804 = v801;
												break 'b100;
											}
										} else {
											v804 = v801;
											break 'b100;
										}
									}
									v805 = bsl_w(v724, v804, v723);
									v806 = orr_r(v721, v724);
									(v700, v701) = (v806, v805);
									break 'b58;
								}
							} else {
								(v700, v701) = (v721, v723);
								break 'b58;
							}
						} else {
							(v700, v701) = (v303, v305);
							break 'b58;
						}
					}
					v702 = bic_r(v306, v700);
					v703 = bsl_w(v702, splat64(0u64 as u64), v701);
					v200 = v703;
					break 'b13;
				} else {
					v200 = v305;
					break 'b13;
				}
			} else {
				v200 = v224;
				break 'b13;
			}
		} else {
			v200 = v96;
			break 'b13;
		}
	}
	return v200;
}

/// `po_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0331758f8d96f994(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<1>;
	let mut v15: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i7b516bbd2767eae3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 5u32);
	return v15;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03646aaab1bd4593(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	'b3: {
		v0 = k;
		v7 = i08665a1ef45f22f5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i08665a1ef45f22f5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03899ad4b741b610(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v34: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v51: bool;
	'b10: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = 8u32.wrapping_mul(a1);
			v28 = (((v15.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = (v28 == 1u32);
					if v34 {
						v43 = (((v15.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v44 = (v43 == v21);
						v47 = v44;
						break 'b10;
					} else {
						v47 = v34;
						break 'b10;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v49 = (v28 == 3u32);
			v47 = v49;
			break 'b10;
		} else {
			v51 = (v28 == 0u32);
			v47 = v51;
			break 'b10;
		}
	}
	return v47;
}

