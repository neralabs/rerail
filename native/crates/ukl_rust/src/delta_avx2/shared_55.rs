//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c2cdec2ce89e95f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i1824f62d510d4d1d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
		i91622e151bd4af18(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c5037a1ec95ec98(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v188: R<2>;
	let mut v192: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v202: R<1>;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: bool;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v236: R<1>;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v259: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v273: R<1>;
	let mut v283: bool;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v297: R<1>;
	let mut v299: u32;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v829: u32;
	let mut v830: R<1>;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v321: R<1>;
	let mut v322: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v353: bool;
	let mut v840: bool;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v342: R<1>;
	let mut v361: u32;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v355: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v842: R<1>;
	let mut v995: bool;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: bool;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: bool;
	let mut v997: R<1>;
	let mut v389: u32;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v863: R<1>;
	let mut v865: R<1>;
	let mut v868: R<1>;
	let mut v891: u32;
	let mut v892: u64;
	let mut v893: u32;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v900: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<2>;
	let mut v903: R<1>;
	let mut v904: R<2>;
	let mut v1005: u32;
	let mut v1006: u32;
	let mut v1007: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v430: bool;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v910: bool;
	let mut v1015: R<1>;
	let mut v1011: R<1>;
	let mut v1013: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v873: u32;
	let mut v874: u32;
	let mut v876: R<1>;
	let mut v879: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v980: u32;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1052: u32;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<2>;
	let mut v1058: R<2>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v438: u32;
	let mut v440: u32;
	let mut v441: u32;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v1023: u32;
	let mut v1024: R<1>;
	let mut v1029: R<1>;
	let mut v1031: R<2>;
	let mut v1035: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v423: R<1>;
	let mut v462: bool;
	let mut v884: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v930: R<1>;
	let mut v1041: R<1>;
	let mut v1042: bool;
	let mut v1065: bool;
	let mut v1194: u64;
	let mut v1195: u64;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v1045: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v1067: R<1>;
	let mut v474: u32;
	let mut v475: u32;
	let mut v477: u32;
	let mut v482: u32;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v466: bool;
	let mut v935: u32;
	let mut v936: u32;
	let mut v938: R<1>;
	let mut v941: R<1>;
	let mut v1081: u32;
	let mut v1082: u32;
	let mut v1083: bool;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: bool;
	let mut v496: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v1086: R<1>;
	let mut v1088: R<1>;
	let mut v1091: R<1>;
	let mut v1107: u32;
	let mut v1108: u64;
	let mut v1109: u32;
	let mut v1110: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1116: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<2>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v590: R<1>;
	let mut v591: u64;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v951: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v961: R<1>;
	let mut v962: R<2>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v1130: bool;
	let mut v511: u32;
	let mut v512: u32;
	let mut v513: u32;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v966: u32;
	let mut v967: u32;
	let mut v969: R<1>;
	let mut v970: u32;
	let mut v973: R<2>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v1100: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: bool;
	let mut v1186: u32;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v518: bool;
	let mut v580: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: bool;
	let mut v977: R<1>;
	let mut v1138: u32;
	let mut v1139: u32;
	let mut v1140: bool;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v611: u32;
	let mut v612: u64;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v1147: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v576: R<1>;
	let mut v536: u32;
	let mut v537: u64;
	let mut v539: u32;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: u32;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v617: bool;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: bool;
	let mut v553: bool;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v1155: u32;
	let mut v1156: R<1>;
	let mut v1161: R<1>;
	let mut v1163: R<2>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<1>;
	let mut v1172: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<2>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v632: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v1179: R<1>;
	let mut v1180: bool;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v561: R<1>;
	let mut v641: R<1>;
	let mut v652: bool;
	let mut v1183: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v661: u32;
	let mut v662: u32;
	let mut v664: u32;
	let mut v669: u32;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v674: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v700: u32;
	let mut v701: u32;
	let mut v702: u32;
	let mut v691: R<1>;
	let mut v692: bool;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v707: bool;
	let mut v821: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v817: R<1>;
	let mut v720: u32;
	let mut v721: u32;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v730: u32;
	let mut v731: u64;
	let mut v733: u32;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v740: u32;
	let mut v742: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v754: R<1>;
	let mut v756: R<2>;
	let mut v759: R<1>;
	let mut v763: R<1>;
	let mut v767: R<1>;
	let mut v769: R<2>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v804: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v793: R<1>;
	let mut v795: R<1>;
	let mut v813: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64 + 7936);
	v88 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64 + 48640);
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			'b13: {
				v147 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v147);
				v150 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v150);
				v153 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v154 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v153);
				v156 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v157 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v156);
				v159 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v159);
				v162 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v163 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v162);
				v164 = (((v104 as u64)) as *const u32).read_unaligned();
				v166 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v168 = (((v160.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v169 = fla(cx.fp as u64 + 22528, 48);
				v170 = v101.wrapping_add(56u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v171);
				v173 = v101.wrapping_add(60u64);
				v174 = (((v173 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v174);
				v176 = fla(cx.fp as u64 + 24064, 48);
				v178 = splat(if ((v172 == v172)) { u32::MAX } else { 0 });
				v179 = bic_r(v134, v178);
				v181 = splat(if ((v175 == v175)) { u32::MAX } else { 0 });
				v182 = bic_r(v134, v181);
				v183 = orr_r(v179, v182);
				v184 = any(&v183);
				if v184 {
					i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v101, splat64(v172 as u64), splat64(v175 as u64), 5u32, v166, 2u32);
					v188 = fla(cx.fp as u64 + 34816, 48);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v134, 48);
					break 'b13;
				} else {
					ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v101, v172, v175, 5u32, v166, 2u32);
					v192 = (cx.fp as u64 + 34816);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v192 as u64); 8], &v134, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 22528), iota(0), 48), at((cx.fp as u64 + 24064), iota(0), 48), &v134, 48);
			(v197, v198, v199) = (v134, splat(0u32 as u32), splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v200 = any(&v197);
					if v200 {
						v213 = clt_r(v198, splat(v168 as u32));
						v214 = and_r(v197, v213);
						v215 = any(&v214);
						if v215 {
							'b24: {
								v218 = (words1(v198)[first(&v214)] as u32);
								v219 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v214, v148, v157, v160, v218, v164, v166);
								v220 = (v219 != 4294967295u32);
								if v220 {
									v223 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v214, v148, v157, v160, v218, v164);
									v224 = bsl_r(v214, v223, splat(if v220 { u32::MAX } else { 0 }));
									v227 = v224;
									break 'b24;
								} else {
									v227 = splat(if v220 { u32::MAX } else { 0 });
									break 'b24;
								}
							}
							v228 = v227;
							v229 = and_r(v214, v228);
							v231 = bsl_r(v229, add_r(v199, splat(1u32 as u32)), v199);
							v232 = bic_r(v214, v133);
							v233 = any(&v232);
							if v233 {
								v236 = bsl_r(v232, add_r(v198, splat(1u32 as u32)), v198);
								(v197, v198, v199) = (v232, v236, v231);
								continue 'l14;
							} else {
								v202 = v231;
								break 'b19;
							}
						} else {
							v202 = v199;
							break 'b19;
						}
					} else {
						v202 = v199;
						break 'b19;
					}
				}
				'b25: {
					v203 = (((v170 as u64)) as *const u32).read_unaligned();
					v204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = cgt_r(v202, splat(0u32 as u32));
					v208 = v207;
					v209 = and_r(v134, v208);
					v210 = any(&v209);
					if v210 {
						v243 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v209, v112, 14u32, cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v206 as u32), v202))), R([vdupq_n_u32(0); 1])));
						v245 = bsl_r(v209, ceq_r(v243, R([vdupq_n_u32(0); 1])), v207);
						v248 = v245;
						break 'b25;
					} else {
						v248 = v207;
						break 'b25;
					}
				}
				v249 = v248;
				v250 = and_r(v134, v249);
				v251 = orr_r(v133, v250);
				v252 = bic_r(v134, v251);
				v253 = any(&v252);
				if v253 {
					'b33: {
						v255 = (((v170 as u64)) as *const u32).read_unaligned();
						v256 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v252, v87, v255);
						v258 = (((v256.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
						v259 = (v258 != 0u32);
						v260 = splat(if v259 { u32::MAX } else { 0 });
						v261 = and_r(v252, v260);
						v262 = v256.wrapping_add(360u64);
						v263 = (((base_on(&v261, (v262 as u64)) as u64)) as *const u32).read_unaligned();
						v266 = splat(if ((v259 & ((v263 == 0u32)))) { u32::MAX } else { 0 });
						v267 = and_r(v252, v266);
						v268 = any(&v267);
						if v268 {
							(v277, v278, v279, v280, v281, v282) = (v267, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l32: loop {
								'b40: {
									v283 = any(&v277);
									if v283 {
										v291 = clt_r(v278, splat(8u32 as u32));
										v292 = and_r(v277, v291);
										v293 = any(&v292);
										if v293 {
											'b49: {
												v297 = add_r(splat(v166.wrapping_mul(8u32) as u32), v278);
												v299 = (((v157.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
												v302 = add_r(add_r(splat(v299 as u32), mul_r(splat(128u32 as u32), v297)), splat(8u32 as u32));
												v305 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v292, v302), 1);
												v307 = bsl_r(v292, cne_r(v305, splat(0u32 as u32)), v279);
												v309 = ceq_r(v307, R([vdupq_n_u32(0); 1]));
												v310 = and_r(v292, v309);
												v311 = bic_r(v292, v310);
												v312 = bic_r(v311, v251);
												v313 = any(&v312);
												if v313 {
													v316 = bsl_r(v312, splat(if true { u32::MAX } else { 0 }), v280);
													v317 = add_r(splat(5u32 as u32), v278);
													v321 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v312, v317), 4);
													v322 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v312, v87, v321);
													v324 = lda_u32(add64(v322, splat64(328u64 as u64)), v312);
													v326 = bsl_r(v312, ceq_r(v324, splat(810440018u32 as u32)), v281);
													v327 = v326;
													v328 = and_r(v312, v327);
													v330 = lda_u32(add64(v322, splat64(332u64 as u64)), v328);
													v332 = bsl_r(v328, add_r(v282, v330), v282);
													(v335, v336, v337) = (v316, v326, v332);
													break 'b49;
												} else {
													(v335, v336, v337) = (v280, v281, v282);
													break 'b49;
												}
											}
											v338 = bic_r(v292, v251);
											v339 = any(&v338);
											if v339 {
												v342 = bsl_r(v338, add_r(v278, splat(1u32 as u32)), v278);
												(v277, v278, v279, v280, v281, v282) = (v338, v342, v307, v335, v336, v337);
												continue 'l32;
											} else {
												(v285, v286) = (v337, v335);
												break 'b40;
											}
										} else {
											(v285, v286) = (v282, v280);
											break 'b40;
										}
									} else {
										(v285, v286) = (v282, v280);
										break 'b40;
									}
								}
								v287 = bic_r(v267, v251);
								v288 = any(&v287);
								if v288 {
									(v347, v348, v349, v350, v351, v352) = (v287, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v285);
									'l50: loop {
										'b63: {
											v353 = any(&v347);
											if v353 {
												v361 = (((v157.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v362 = bsl_r(v347, splat(v361 as u32), v349);
												v364 = clt_r(v348, v362);
												v365 = and_r(v347, v364);
												v366 = any(&v365);
												if v366 {
													'b80: {
														v369 = mul_r(splat(8u32 as u32), v348);
														v372 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v369, splat(4u32 as u32))));
														v375 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v365, v372), 1);
														v376 = bsl_r(v365, v375, v350);
														v377 = cne_r(v376, splat(4294967295u32 as u32));
														v378 = v377;
														v379 = and_r(v365, v378);
														v382 = and_r(v377, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v376.0[r], vdupq_n_s32(-3)))), splat(v166 as u32)));
														v383 = v382;
														v384 = and_r(v365, v383);
														v385 = any(&v384);
														if v385 {
															v389 = (((v157.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v392 = add_r(add_r(splat(v389 as u32), mul_r(splat(128u32 as u32), v376)), splat(8u32 as u32));
															v395 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v384, v392), 1);
															v397 = bsl_r(v384, cne_r(v395, splat(0u32 as u32)), v382);
															v400 = v397;
															break 'b80;
														} else {
															v400 = v382;
															break 'b80;
														}
													}
													'b102: {
														v401 = v400;
														v402 = and_r(v365, v401);
														v403 = any(&v402);
														if v403 {
															v407 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v369, splat(2u32 as u32))));
															v410 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v402, v407), 1);
															v411 = bsl_r(v402, v410, v351);
															v412 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v402, v87, v411);
															v414 = bsl_r(v402, add_r(v352, v412), v352);
															(v417, v418) = (v411, v414);
															break 'b102;
														} else {
															(v417, v418) = (v351, v352);
															break 'b102;
														}
													}
													v419 = bic_r(v365, v251);
													v420 = any(&v419);
													if v420 {
														v423 = bsl_r(v419, add_r(v348, splat(1u32 as u32)), v348);
														(v347, v348, v349, v350, v351, v352) = (v419, v423, v362, v376, v417, v418);
														continue 'l50;
													} else {
														v355 = v418;
														break 'b63;
													}
												} else {
													v355 = v352;
													break 'b63;
												}
											} else {
												v355 = v352;
												break 'b63;
											}
										}
										v356 = v286;
										v357 = and_r(v287, v356);
										v358 = any(&v357);
										if v358 {
											(v428, v429) = (v357, splat(16u32 as u32));
											'l81: loop {
												'b105: {
													v430 = any(&v428);
													if v430 {
														v445 = clt_r(v429, mul_r(splat(2u32 as u32), v355));
														v446 = and_r(v428, v445);
														v447 = any(&v446);
														if v447 {
															v451 = bsl_r(v446, mul_r(v429, splat(2u32 as u32)), v429);
															v452 = bic_r(v446, v251);
															(v428, v429) = (v452, v451);
															continue 'l81;
														} else {
															break 'b105;
														}
													} else {
														break 'b105;
													}
												}
												v432 = bic_r(v357, v251);
												v434 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v429));
												v436 = add_r(add_r(v434, splat(4u32 as u32)), splat(160u32 as u32));
												v438 = (((base_on(&v432, (v148.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												v440 = (((base_on(&v432, (v148.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
												v441 = v438.wrapping_add(v440);
												(v455, v456, v457, v458, v459, v460, v461) = (v432, splat(0u32 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v436);
												'l117: loop {
													'b137: {
														v462 = any(&v455);
														if v462 {
															v469 = clt_r(v456, splat(v441 as u32));
															v470 = and_r(v455, v469);
															v471 = any(&v470);
															if v471 {
																v474 = (words1(v456)[first(&v470)] as u32);
																v475 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v470, v148, v474);
																v477 = (((v148.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v482 = (((v148.wrapping_add(((v477.wrapping_add(4u32.wrapping_mul(v475)) as u64))) as u64)) as *const u32).read_unaligned();
																v483 = bsl_r(v470, splat(v482 as u32), v457);
																v484 = add_r(v483, splat(24u32 as u32));
																v487 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v470, v484), 1);
																(v490, v491, v492, v493, v494, v495) = (v470, splat(1u32 as u32), v458, v459, v460, v461);
																'l143: loop {
																	'b162: {
																		v496 = any(&v490);
																		if v496 {
																			v506 = clt_r(v491, v487);
																			v507 = and_r(v490, v506);
																			v508 = any(&v507);
																			if v508 {
																				'b185: {
																					v511 = (words1(v456)[first(&v507)] as u32);
																					v512 = (words1(v491)[first(&v507)] as u32);
																					v513 = ic319fe6270d65825(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v507, v148, v157, v166, v511, v512);
																					if ((v513 == 0u32)) {
																						(v523, v524, v525, v526) = (v492, v493, v494, v495);
																						break 'b185;
																					} else {
																						v518 = i3e88ea7572fe9d14(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v507, v148, v157, v166, v511, v512, v513);
																						if ((!v518)) {
																							(v523, v524, v525, v526) = (v492, v493, v494, v495);
																							break 'b185;
																						} else {
																							if v508 {
																								v536 = (((v101.wrapping_add((((5u32.wrapping_add(((v513.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																								v537 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v507, v87, v536);
																								v539 = (((v537.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																								v541 = bsl_r(v507, splat(if ((v539 == 810440018u32)) { u32::MAX } else { 0 }), v492);
																								v542 = v541;
																								v543 = and_r(v507, v542);
																								v544 = bic_r(v507, v542);
																								v546 = (((base_on(&v543, (v537.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																								v548 = bsl_r(v544, splat(0u32 as u32), bsl_r(v543, splat(v546 as u32), v493));
																								(v551, v552) = (v507, splat(16u32 as u32));
																								'l200: loop {
																									'b213: {
																										v553 = any(&v551);
																										if v553 {
																											v565 = clt_r(v552, mul_r(splat(2u32 as u32), v548));
																											v566 = and_r(v551, v565);
																											v567 = any(&v566);
																											if v567 {
																												v571 = bsl_r(v566, mul_r(v552, splat(2u32 as u32)), v552);
																												v572 = bic_r(v566, v251);
																												(v551, v552) = (v572, v571);
																												continue 'l200;
																											} else {
																												break 'b213;
																											}
																										} else {
																											break 'b213;
																										}
																									}
																									v555 = bic_r(v507, v251);
																									v557 = bsl_r(v555, add_r(v494, splat(1u32 as u32)), v494);
																									v561 = bsl_r(v555, add_r(v495, mul_r(splat(4u32 as u32), add_r(v552, v548))), v495);
																									(v523, v524, v525, v526) = (v541, v548, v557, v561);
																									break 'b185;
																								}
																							} else {
																								(v523, v524, v525, v526) = (v492, v493, v494, v495);
																								break 'b185;
																							}
																						}
																					}
																				}
																				v527 = bic_r(v507, v251);
																				v528 = any(&v527);
																				if v528 {
																					v576 = bsl_r(v527, add_r(v491, splat(1u32 as u32)), v491);
																					(v490, v491, v492, v493, v494, v495) = (v527, v576, v523, v524, v525, v526);
																					continue 'l143;
																				} else {
																					(v498, v499, v500, v501) = (v523, v524, v525, v526);
																					break 'b162;
																				}
																			} else {
																				(v498, v499, v500, v501) = (v492, v493, v494, v495);
																				break 'b162;
																			}
																		} else {
																			(v498, v499, v500, v501) = (v492, v493, v494, v495);
																			break 'b162;
																		}
																	}
																	v502 = bic_r(v470, v251);
																	v503 = any(&v502);
																	if v503 {
																		v580 = bsl_r(v502, add_r(v456, splat(1u32 as u32)), v456);
																		(v455, v456, v457, v458, v459, v460, v461) = (v502, v580, v483, v498, v499, v500, v501);
																		continue 'l117;
																	} else {
																		(v464, v465) = (v500, v501);
																		break 'b137;
																	}
																}
															} else {
																(v464, v465) = (v460, v461);
																break 'b137;
															}
														} else {
															(v464, v465) = (v460, v461);
															break 'b137;
														}
													}
													v466 = any(&v432);
													if v466 {
														'b163: {
															v584 = cgt_r(v464, splat(8u32 as u32));
															v585 = and_r(v432, v584);
															v586 = any(&v585);
															if v586 {
																{ let a = [(v256.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v585); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v591 = v112.wrapping_add(360u64);
																(((v591 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v594 = orr_r(v251, v585);
																v597 = v594;
																break 'b163;
															} else {
																v597 = v251;
																break 'b163;
															}
														}
														v598 = bic_r(v432, v597);
														v599 = any(&v598);
														if v599 {
															v602 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v598, v112, 15u32, cat_w(v465, R([vdupq_n_u32(0); 1])));
															v604 = ceq_r(v602, R([vdupq_n_u32(0); 1]));
															v605 = and_r(v598, v604);
															v606 = orr_r(v597, v605);
															v607 = bic_r(v598, v606);
															v608 = any(&v607);
															if v608 {
																v611 = (((v173 as u64)) as *const u32).read_unaligned();
																v612 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v607, v87, v611);
																(v615, v616) = (v607, splat(0u32 as u32));
																'l198: loop {
																	'b209: {
																		v617 = any(&v615);
																		if v617 {
																			v626 = clt_r(v616, v429);
																			v627 = and_r(v615, v626);
																			v628 = any(&v627);
																			if v628 {
																				v632 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v616));
																				{ let i = words1(v632); stj_u32(v627, splat(0u32 as u32), |j| ((0u64.wrapping_add((v612 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v636 = bic_r(v627, v606);
																				v637 = any(&v636);
																				if v637 {
																					v641 = bsl_r(v636, add_r(v616, splat(1u32 as u32)), v616);
																					(v615, v616) = (v636, v641);
																					continue 'l198;
																				} else {
																					break 'b209;
																				}
																			} else {
																				break 'b209;
																			}
																		} else {
																			break 'b209;
																		}
																	}
																	(((v612.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v607)] as u32));
																	{ let i = words1(v434); stj_u32(v607, v464, |j| ((0u64.wrapping_add((v612 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v644, v645, v646, v647, v648, v649, v650, v651) = (v607, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v436);
																	'l216: loop {
																		'b223: {
																			v652 = any(&v644);
																			if v652 {
																				v656 = clt_r(v645, splat(v441 as u32));
																				v657 = and_r(v644, v656);
																				v658 = any(&v657);
																				if v658 {
																					v661 = (words1(v645)[first(&v657)] as u32);
																					v662 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v657, v148, v661);
																					v664 = (((v148.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																					v669 = (((v148.wrapping_add(((v664.wrapping_add(4u32.wrapping_mul(v662)) as u64))) as u64)) as *const u32).read_unaligned();
																					v670 = bsl_r(v657, splat(v669 as u32), v646);
																					v671 = add_r(v670, splat(24u32 as u32));
																					v674 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v657, v671), 1);
																					(v677, v678, v679, v680, v681, v682, v683) = (v657, splat(1u32 as u32), v647, v648, v649, v650, v651);
																					'l224: loop {
																						'b231: {
																							v684 = any(&v677);
																							if v684 {
																								v695 = clt_r(v678, v674);
																								v696 = and_r(v677, v695);
																								v697 = any(&v696);
																								if v697 {
																									'b236: {
																										v700 = (words1(v645)[first(&v696)] as u32);
																										v701 = (words1(v678)[first(&v696)] as u32);
																										v702 = ic319fe6270d65825(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v696, v148, v157, v166, v700, v701);
																										if ((v702 == 0u32)) {
																											(v712, v713, v714, v715, v716) = (v679, v680, v681, v682, v683);
																											break 'b236;
																										} else {
																											v707 = i3e88ea7572fe9d14(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v696, v148, v157, v166, v700, v701, v702);
																											if ((!v707)) {
																												(v712, v713, v714, v715, v716) = (v679, v680, v681, v682, v683);
																												break 'b236;
																											} else {
																												if v697 {
																													v720 = v702.wrapping_sub(1u32);
																													v721 = (v720 & 255u32);
																													v722 = bsl_r(v696, v434, v679);
																													v723 = add_r(v722, splat(4u32 as u32));
																													v725 = add_r(v723, mul_r(splat(20u32 as u32), v680));
																													v730 = (((v101.wrapping_add((((5u32.wrapping_add(v721) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																													v731 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v696, v87, v730);
																													v733 = (((v731.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																													v735 = bsl_r(v696, splat(if ((v733 == 810440018u32)) { u32::MAX } else { 0 }), v681);
																													v736 = v735;
																													v737 = and_r(v696, v736);
																													v738 = bic_r(v696, v736);
																													v740 = (((base_on(&v737, (v731.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																													v742 = bsl_r(v738, splat(0u32 as u32), bsl_r(v737, splat(v740 as u32), v682));
																													(v745, v746) = (v696, splat(16u32 as u32));
																													'l243: loop {
																														'b248: {
																															v747 = any(&v745);
																															if v747 {
																																v776 = clt_r(v746, mul_r(splat(2u32 as u32), v742));
																																v777 = and_r(v745, v776);
																																v778 = any(&v777);
																																if v778 {
																																	v782 = bsl_r(v777, mul_r(v746, splat(2u32 as u32)), v746);
																																	v783 = bic_r(v777, v606);
																																	(v745, v746) = (v783, v782);
																																	continue 'l243;
																																} else {
																																	break 'b248;
																																}
																															} else {
																																break 'b248;
																															}
																														}
																														v749 = bic_r(v696, v606);
																														v750 = add_r(v725, splat(0u32 as u32));
																														{ let i = words1(v750); stj_u32(v749, splat(v721 as u32), |j| ((0u64.wrapping_add((v612 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v754 = add_r(v725, splat(4u32 as u32));
																														v756 = add64(splat64(v612 as u64), cat_w(v754, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v754); stj_u32(v749, splat(v720.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v612 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v759 = add_r(v725, splat(8u32 as u32));
																														{ let i = words1(v759); stj_u32(v749, v746, |j| ((0u64.wrapping_add((v612 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v763 = add_r(v725, splat(12u32 as u32));
																														{ let i = words1(v763); stj_u32(v749, v683, |j| ((0u64.wrapping_add((v612 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v767 = add_r(v725, splat(16u32 as u32));
																														v769 = add64(splat64(v612 as u64), cat_w(v767, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v767); stj_u32(v749, add_r(v683, mul_r(splat(4u32 as u32), v746)), |j| ((0u64.wrapping_add((v612 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														(v786, v787) = (v749, splat(0u32 as u32));
																														'l249: loop {
																															'b254: {
																																v788 = any(&v786);
																																if v788 {
																																	v798 = clt_r(v787, v746);
																																	v799 = and_r(v786, v798);
																																	v800 = any(&v799);
																																	if v800 {
																																		v804 = add_r(v683, mul_r(splat(4u32 as u32), v787));
																																		{ let i = words1(v804); stj_u32(v799, splat(0u32 as u32), |j| ((0u64.wrapping_add((v612 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																		v808 = bic_r(v799, v606);
																																		v809 = any(&v808);
																																		if v809 {
																																			v813 = bsl_r(v808, add_r(v787, splat(1u32 as u32)), v787);
																																			(v786, v787) = (v808, v813);
																																			continue 'l249;
																																		} else {
																																			break 'b254;
																																		}
																																	} else {
																																		break 'b254;
																																	}
																																} else {
																																	break 'b254;
																																}
																															}
																															v793 = bsl_r(v749, add_r(v683, mul_r(splat(4u32 as u32), add_r(v746, v742))), v683);
																															v795 = bsl_r(v749, add_r(v680, splat(1u32 as u32)), v680);
																															(v712, v713, v714, v715, v716) = (v722, v795, v735, v742, v793);
																															break 'b236;
																														}
																													}
																												} else {
																													(v712, v713, v714, v715, v716) = (v679, v680, v681, v682, v683);
																													break 'b236;
																												}
																											}
																										}
																									}
																									v717 = bic_r(v696, v606);
																									v718 = any(&v717);
																									if v718 {
																										v817 = bsl_r(v717, add_r(v678, splat(1u32 as u32)), v678);
																										(v677, v678, v679, v680, v681, v682, v683) = (v717, v817, v712, v713, v714, v715, v716);
																										continue 'l224;
																									} else {
																										(v686, v687, v688, v689, v690) = (v712, v713, v714, v715, v716);
																										break 'b231;
																									}
																								} else {
																									(v686, v687, v688, v689, v690) = (v679, v680, v681, v682, v683);
																									break 'b231;
																								}
																							} else {
																								(v686, v687, v688, v689, v690) = (v679, v680, v681, v682, v683);
																								break 'b231;
																							}
																						}
																						v691 = bic_r(v657, v606);
																						v692 = any(&v691);
																						if v692 {
																							v821 = bsl_r(v691, add_r(v645, splat(1u32 as u32)), v645);
																							(v644, v645, v646, v647, v648, v649, v650, v651) = (v691, v821, v670, v686, v687, v688, v689, v690);
																							continue 'l216;
																						} else {
																							break 'b223;
																						}
																					}
																				} else {
																					break 'b223;
																				}
																			} else {
																				break 'b223;
																			}
																		}
																		if v608 {
																			(((v262 as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v607)] as u32));
																			v273 = v606;
																			break 'b33;
																		} else {
																			v273 = v606;
																			break 'b33;
																		}
																	}
																}
															} else {
																v273 = v606;
																break 'b33;
															}
														} else {
															v273 = v597;
															break 'b33;
														}
													} else {
														v273 = v251;
														break 'b33;
													}
												}
											}
										} else {
											v273 = v251;
											break 'b33;
										}
									}
								} else {
									v273 = v251;
									break 'b33;
								}
							}
						} else {
							v273 = v251;
							break 'b33;
						}
					}
					v274 = bic_r(v252, v273);
					v275 = any(&v274);
					if v275 {
						'b48: {
							if v275 {
								(v829, v830, v831) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
								'l47: loop {
									(v837, v838, v839) = (v274, splat(0u32 as u32), splat(0u32 as u32));
									'l51: loop {
										'b66: {
											v840 = any(&v837);
											if v840 {
												v851 = clt_r(v838, splat(v168 as u32));
												v852 = and_r(v837, v851);
												v853 = any(&v852);
												if v853 {
													'b82: {
														v856 = ie0d6be6c5cf46df1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v852, splat64(v87 as u64), splat64(v148 as u64), splat64(v151 as u64), splat64(v154 as u64), splat64(v157 as u64), v169, splat64(v160 as u64), splat64(v163 as u64), v838, v164, v166);
														v857 = cne_r(v856, splat(4294967295u32 as u32));
														v858 = v857;
														v859 = and_r(v852, v858);
														v860 = any(&v859);
														if v860 {
															v863 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, splat64(v148 as u64), splat64(v157 as u64), splat64(v160 as u64), v838, v164);
															v865 = bsl_r(v859, ceq_r(v863, splat(v829 as u32)), v857);
															v868 = v865;
															break 'b82;
														} else {
															v868 = v857;
															break 'b82;
														}
													}
													'b106: {
														v869 = v868;
														v870 = and_r(v852, v869);
														v871 = any(&v870);
														if v871 {
															v873 = (words1(v856)[first(&v870)] as u32);
															v874 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v870, v163, v873);
															v876 = bsl_r(v870, add_r(v839, splat(v874 as u32)), v839);
															v879 = v876;
															break 'b106;
														} else {
															v879 = v839;
															break 'b106;
														}
													}
													v880 = bic_r(v852, v273);
													v881 = any(&v880);
													if v881 {
														v884 = bsl_r(v880, add_r(v838, splat(1u32 as u32)), v838);
														(v837, v838, v839) = (v880, v884, v879);
														continue 'l51;
													} else {
														v842 = v879;
														break 'b66;
													}
												} else {
													v842 = v839;
													break 'b66;
												}
											} else {
												v842 = v839;
												break 'b66;
											}
										}
										'b84: {
											v844 = ceq_r(v842, splat(0u32 as u32));
											v845 = and_r(v274, v844);
											v846 = bic_r(v274, v845);
											v847 = bic_r(v846, v273);
											v848 = any(&v847);
											if v848 {
												v891 = (((v101.wrapping_add((((5u32.wrapping_add(v829) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v892 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v847, v87, v891);
												v893 = (words1(v842)[first(&v847)] as u32);
												v894 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v847, splat64(v892 as u64), v893);
												v896 = ceq_r(v894, splat(4294967295u32 as u32));
												v897 = and_r(v847, v896);
												v898 = bic_r(v847, v896);
												v900 = bsl_r(v898, v894, bsl_r(v897, splat(268435455u32 as u32), v830));
												(v906, v907, v908, v909) = (v847, splat(0u32 as u32), v900, v831);
												'l83: loop {
													v910 = any(&v906);
													if v910 {
														v913 = clt_r(v907, splat(v168 as u32));
														v914 = and_r(v906, v913);
														v915 = any(&v914);
														if v915 {
															'b130: {
																v918 = ie0d6be6c5cf46df1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v914, splat64(v87 as u64), splat64(v148 as u64), splat64(v151 as u64), splat64(v154 as u64), splat64(v157 as u64), v169, splat64(v160 as u64), splat64(v163 as u64), v907, v164, v166);
																v919 = ceq_r(v918, splat(4294967295u32 as u32));
																v920 = v919;
																v921 = bic_r(v914, v920);
																v922 = any(&v921);
																if v922 {
																	v925 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v921, splat64(v148 as u64), splat64(v157 as u64), splat64(v160 as u64), v907, v164);
																	v927 = bsl_r(v921, cne_r(v925, splat(v829 as u32)), v919);
																	v930 = v927;
																	break 'b130;
																} else {
																	v930 = v919;
																	break 'b130;
																}
															}
															'b146: {
																v931 = v930;
																v932 = bic_r(v914, v931);
																v933 = any(&v932);
																if v933 {
																	v935 = (words1(v918)[first(&v932)] as u32);
																	v936 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v932, v163, v935);
																	v938 = bsl_r(v932, splat(if ((v936 == 0u32)) { u32::MAX } else { 0 }), v930);
																	v941 = v938;
																	break 'b146;
																} else {
																	v941 = v930;
																	break 'b146;
																}
															}
															'b166: {
																v942 = v941;
																v943 = and_r(v914, v942);
																v944 = bic_r(v914, v943);
																v945 = bic_r(v944, v273);
																v946 = any(&v945);
																if v946 {
																	v951 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v918), splat(3u32 as u32))));
																	{ let i = words1(v951); stj_u32(v945, v908, |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v956 = cne_r(v908, splat(268435455u32 as u32));
																	v957 = and_r(v945, v956);
																	v958 = any(&v957);
																	if v958 {
																		v966 = (words1(v918)[first(&v957)] as u32);
																		v967 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v957, v163, v966);
																		v969 = bsl_r(v957, add_r(v908, splat(v967 as u32)), v908);
																		v970 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v957, v163, v966);
																		v973 = bsl_w(v957, add64(v909, splat64(((v970 as u64)) as u64)), v909);
																		(v961, v962) = (v969, v973);
																		break 'b166;
																	} else {
																		(v961, v962) = (v908, v909);
																		break 'b166;
																	}
																} else {
																	(v961, v962) = (v908, v909);
																	break 'b166;
																}
															}
															v963 = bic_r(v914, v273);
															v964 = any(&v963);
															if v964 {
																v977 = bsl_r(v963, add_r(v907, splat(1u32 as u32)), v907);
																(v906, v907, v908, v909) = (v963, v977, v961, v962);
																continue 'l83;
															} else {
																(v903, v904) = (v900, v962);
																break 'b84;
															}
														} else {
															(v903, v904) = (v900, v909);
															break 'b84;
														}
													} else {
														(v903, v904) = (v900, v909);
														break 'b84;
													}
												}
											} else {
												(v903, v904) = (v830, v831);
												break 'b84;
											}
										}
										if v275 {
											v980 = v829.wrapping_add(1u32);
											if v275 {
												if ((v980 < 8u32)) {
													(v829, v830, v831) = (v980, v903, v904);
													continue 'l47;
												} else {
													v833 = v904;
													break 'b48;
												}
											} else {
												v833 = v904;
												break 'b48;
											}
										} else {
											v833 = v904;
											break 'b48;
										}
									}
								}
							} else {
								v833 = splat64(0u64 as u64);
								break 'b48;
							}
						}
						if v275 {
							(v990, v991, v992, v993, v994) = (v274, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v206 as u32));
							'l60: loop {
								'b79: {
									v995 = any(&v990);
									if v995 {
										v1000 = clt_r(v991, splat(v168 as u32));
										v1001 = and_r(v990, v1000);
										v1002 = any(&v1001);
										if v1002 {
											'b99: {
												v1005 = (words1(v991)[first(&v1001)] as u32);
												v1006 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1001, v148, v157, v160, v1005, v164, v166);
												v1007 = (v1006 == 4294967295u32);
												if v1007 {
													v1015 = splat(if v1007 { u32::MAX } else { 0 });
													break 'b99;
												} else {
													v1011 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1001, v148, v157, v160, v1005, v164);
													v1013 = bsl_r(v1001, ceq_r(v1011, R([vdupq_n_u32(0); 1])), splat(if v1007 { u32::MAX } else { 0 }));
													v1015 = v1013;
													break 'b99;
												}
											}
											'b124: {
												v1016 = v1015;
												v1017 = and_r(v1001, v1016);
												v1018 = bic_r(v1001, v1017);
												v1019 = bic_r(v1018, v273);
												v1020 = any(&v1019);
												if v1020 {
													v1023 = (((v160.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v1024 = bsl_r(v1019, splat(v1023 as u32), v992);
													v1029 = bsl_r(v1019, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1024, v991), splat(3u32 as u32)))), v993);
													v1031 = add64(splat64(v160 as u64), cat_w(v1029, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v1029); stj_u32(v1019, orr_r(splat(1610612736u32 as u32), v994), |j| ((0u64.wrapping_add((v160 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v1035 = bsl_r(v1019, add_r(v994, splat(1u32 as u32)), v994);
													(v1038, v1039, v1040) = (v1024, v1029, v1035);
													break 'b124;
												} else {
													(v1038, v1039, v1040) = (v992, v993, v994);
													break 'b124;
												}
											}
											v1041 = bic_r(v1001, v273);
											v1042 = any(&v1041);
											if v1042 {
												v1045 = bsl_r(v1041, add_r(v991, splat(1u32 as u32)), v991);
												(v990, v991, v992, v993, v994) = (v1041, v1045, v1038, v1039, v1040);
												continue 'l60;
											} else {
												v997 = v1040;
												break 'b79;
											}
										} else {
											v997 = v994;
											break 'b79;
										}
									} else {
										v997 = v994;
										break 'b79;
									}
								}
								if v275 {
									'b114: {
										(((v256.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v997)[last(&v274)] as u32));
										if v275 {
											(v1052, v1053, v1054, v1055, v1056) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v833);
											'l113: loop {
												(v1062, v1063, v1064) = (v274, splat(0u32 as u32), splat(0u32 as u32));
												'l125: loop {
													'b142: {
														v1065 = any(&v1062);
														if v1065 {
															v1076 = clt_r(v1063, splat(v168 as u32));
															v1077 = and_r(v1062, v1076);
															v1078 = any(&v1077);
															if v1078 {
																'b157: {
																	v1081 = (words1(v1063)[first(&v1077)] as u32);
																	v1082 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1077, v148, v157, v160, v1081, v164, v166);
																	v1083 = (v1082 == v1052);
																	if v1083 {
																		v1086 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1077, v148, v157, v160, v1081, v164);
																		v1088 = bsl_r(v1077, ceq_r(v1086, R([vdupq_n_u32(0); 1])), splat(if v1083 { u32::MAX } else { 0 }));
																		v1091 = v1088;
																		break 'b157;
																	} else {
																		v1091 = splat(if v1083 { u32::MAX } else { 0 });
																		break 'b157;
																	}
																}
																v1092 = v1091;
																v1093 = and_r(v1077, v1092);
																v1095 = bsl_r(v1093, add_r(v1064, splat(1u32 as u32)), v1064);
																v1096 = bic_r(v1077, v273);
																v1097 = any(&v1096);
																if v1097 {
																	v1100 = bsl_r(v1096, add_r(v1063, splat(1u32 as u32)), v1063);
																	(v1062, v1063, v1064) = (v1096, v1100, v1095);
																	continue 'l125;
																} else {
																	v1067 = v1095;
																	break 'b142;
																}
															} else {
																v1067 = v1064;
																break 'b142;
															}
														} else {
															v1067 = v1064;
															break 'b142;
														}
													}
													'b159: {
														v1069 = ceq_r(v1067, splat(0u32 as u32));
														v1070 = and_r(v274, v1069);
														v1071 = bic_r(v274, v1070);
														v1072 = bic_r(v1071, v273);
														v1073 = any(&v1072);
														if v1073 {
															v1107 = (((v101.wrapping_add((((5u32.wrapping_add(v1052) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v1108 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1072, v87, v1107);
															v1109 = (words1(v1067)[first(&v1072)] as u32);
															v1110 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1072, splat64(v1108 as u64), v1109);
															v1112 = ceq_r(v1110, splat(4294967295u32 as u32));
															v1113 = and_r(v1072, v1112);
															v1114 = bic_r(v1072, v1112);
															v1116 = bsl_r(v1114, v1110, bsl_r(v1113, splat(268435455u32 as u32), v1053));
															(v1124, v1125, v1126, v1127, v1128, v1129) = (v1072, splat(0u32 as u32), v1054, v1055, v1116, v1056);
															'l158: loop {
																v1130 = any(&v1124);
																if v1130 {
																	v1133 = clt_r(v1125, splat(v168 as u32));
																	v1134 = and_r(v1124, v1133);
																	v1135 = any(&v1134);
																	if v1135 {
																		'b199: {
																			v1138 = (words1(v1125)[first(&v1134)] as u32);
																			v1139 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1134, v148, v157, v160, v1138, v164, v166);
																			v1140 = (v1139 != v1052);
																			if v1140 {
																				v1147 = splat(if v1140 { u32::MAX } else { 0 });
																				break 'b199;
																			} else {
																				v1144 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1134, v148, v157, v160, v1138, v164);
																				v1145 = bsl_r(v1134, v1144, splat(if v1140 { u32::MAX } else { 0 }));
																				v1147 = v1145;
																				break 'b199;
																			}
																		}
																		'b210: {
																			v1148 = v1147;
																			v1149 = and_r(v1134, v1148);
																			v1150 = bic_r(v1134, v1149);
																			v1151 = bic_r(v1150, v273);
																			v1152 = any(&v1151);
																			if v1152 {
																				v1155 = (((v160.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1156 = bsl_r(v1151, splat(v1155 as u32), v1126);
																				v1161 = bsl_r(v1151, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1156, v1125), splat(3u32 as u32)))), v1127);
																				v1163 = add64(splat64(v160 as u64), cat_w(v1161, R([vdupq_n_u32(0); 1])));
																				{ let i = words1(v1161); stj_u32(v1151, orr_r(splat(1610612736u32 as u32), v1128), |j| ((0u64.wrapping_add((v160 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1167 = cne_r(v1128, splat(268435455u32 as u32));
																				v1168 = and_r(v1151, v1167);
																				v1170 = bsl_r(v1168, add_r(v1128, splat(1u32 as u32)), v1128);
																				v1172 = bsl_w(v1168, add64(v1129, splat64(1u64 as u64)), v1129);
																				(v1175, v1176, v1177, v1178) = (v1156, v1161, v1170, v1172);
																				break 'b210;
																			} else {
																				(v1175, v1176, v1177, v1178) = (v1126, v1127, v1128, v1129);
																				break 'b210;
																			}
																		}
																		v1179 = bic_r(v1134, v273);
																		v1180 = any(&v1179);
																		if v1180 {
																			v1183 = bsl_r(v1179, add_r(v1125, splat(1u32 as u32)), v1125);
																			(v1124, v1125, v1126, v1127, v1128, v1129) = (v1179, v1183, v1175, v1176, v1177, v1178);
																			continue 'l158;
																		} else {
																			(v1119, v1120, v1121, v1122) = (v1116, v1175, v1176, v1178);
																			break 'b159;
																		}
																	} else {
																		(v1119, v1120, v1121, v1122) = (v1116, v1126, v1127, v1129);
																		break 'b159;
																	}
																} else {
																	(v1119, v1120, v1121, v1122) = (v1116, v1126, v1127, v1129);
																	break 'b159;
																}
															}
														} else {
															(v1119, v1120, v1121, v1122) = (v1053, v1054, v1055, v1056);
															break 'b159;
														}
													}
													if v275 {
														v1186 = v1052.wrapping_add(1u32);
														if v275 {
															if ((v1186 < 8u32)) {
																(v1052, v1053, v1054, v1055, v1056) = (v1186, v1119, v1120, v1121, v1122);
																continue 'l113;
															} else {
																v1058 = v1122;
																break 'b114;
															}
														} else {
															v1058 = v1122;
															break 'b114;
														}
													} else {
														v1058 = v1122;
														break 'b114;
													}
												}
											}
										} else {
											v1058 = v833;
											break 'b114;
										}
									}
									if v275 {
										v1194 = v256.wrapping_add(344u64);
										v1195 = (((v1194 as u64)) as *const u64).read_unaligned();
										(((v1194 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1195 as u64), v1058))[last(&v274)] as u64));
										return ;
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
		} else {
			return ;
		}
	}
}

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c85f44953c445eb(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c89f5f46b6064c2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v273: R<2>;
	let mut v274: u64;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v286: R<2>;
	let mut v290: R<2>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 107008);
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla(cx.fp as u64 + 19968, 216);
				v114 = fla(cx.fp as u64 + 26880, 216);
				i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v68, v71, true);
				v116 = fla(cx.fp as u64 + 110080, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 110080), iota(0), 216), &v101, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v101, 216);
				v119 = fla(cx.fp as u64 + 33792, 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v121);
				v123 = fla(cx.fp as u64 + 20180, 216);
				v124 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v125 = fla(cx.fp as u64 + 35840, 64);
				v127 = splat(if ((v122 == v122)) { u32::MAX } else { 0 });
				v128 = bic_r(v101, v127);
				v129 = any(&v128);
				if v129 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, splat64(v122 as u64), v124);
					v133 = fla(cx.fp as u64 + 93184, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v101, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v122, v124);
					v137 = fla(cx.fp as u64 + 93184, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v101, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v101, 64);
				v141 = (((v120 as u64)) as *const u32).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v141);
				v143 = fla(cx.fp as u64 + 38144, 104);
				v145 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v145);
				v147 = fla(cx.fp as u64 + 90112, 64);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
				v149 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v151 = lda_u32(add64(v149, splat64(4u64 as u64)), v101);
				v152 = fla(cx.fp as u64 + 41472, 104);
				v154 = splat(if ((v146 == v146)) { u32::MAX } else { 0 });
				v155 = bic_r(v101, v154);
				v156 = (l64(v113)[first(&v101)] as u64);
				v158 = eq64(v113, splat64(v156 as u64));
				v159 = bic_r(v101, v158);
				v160 = orr_r(v155, v159);
				v161 = any(&v160);
				if v161 {
					if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, splat64(v146 as u64), v113, v151);
					v164 = fla(cx.fp as u64 + 116224, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v101, 104);
					break 'b16;
				} else {
					ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v146, v156, v151);
					v168 = fla(cx.fp as u64 + 116224, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v101, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v101, 104);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
				v173 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(0u64 as u64)), v101);
				v177 = clt_r(v82, v175);
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					i6414b92a67e27d76(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, v113, v119, v82);
					i6c99850861b278f7(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, v113, v119, v82);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v185 = fla(cx.fp as u64 + 44800, 216);
				v186 = any(&v159);
				if v186 {
					icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
					v189 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b22;
				} else {
					icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v156);
					v193 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b22;
				}
			}
			'b25: {
				v196 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
				v197 = fla(cx.fp as u64 + 51712, 216);
				if v186 {
					icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
					v200 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b25;
				} else {
					icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v156);
					v204 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b25;
				}
			}
			'b30: {
				v208 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v209 = add_r(v196, v208);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
				v211 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v213 = lda_u32(add64(v211, splat64(4u64 as u64)), v101);
				v216 = clt_r(v82, mul_r(v209, v213));
				v217 = and_r(v101, v216);
				v218 = any(&v217);
				if v218 {
					'b31: {
						v220 = fla(cx.fp as u64 + 58624, 480);
						v221 = (l64(v113)[first(&v217)] as u64);
						v223 = eq64(v113, splat64(v221 as u64));
						v224 = bic_r(v217, v223);
						v226 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v227 = bic_r(v217, v226);
						v228 = orr_r(v224, v227);
						v229 = any(&v228);
						if v229 {
							i1ded93c931ee16fd(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v217, v113, splat64(v142 as u64));
							v244 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v217, 480);
							break 'b31;
						} else {
							i73854fd3e995eb4b(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v217, v221, v142);
							v248 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v217, 480);
							break 'b31;
						}
					}
					ib3d62bf180d7530c(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v217, splat64(v142 as u64), v143, v220, v82);
					break 'b30;
				} else {
					break 'b30;
				}
			}
			v232 = fla(cx.fp as u64 + 20152, 216);
			v233 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
			v234 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v233);
			cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
			v236 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
			v238 = lda_u32(add64(v236, splat64(4u64 as u64)), v101);
			v241 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v238, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v253, v254) = (v101, splat(1u32 as u32));
			'l32: loop {
				'b37: {
					v255 = any(&v253);
					if v255 {
						v264 = clt_r(v254, v241);
						v265 = and_r(v253, v264);
						v266 = any(&v265);
						if v266 {
							v270 = bsl_r(v265, mul_r(v254, splat(2u32 as u32)), v254);
							(v253, v254) = (v265, v270);
							continue 'l32;
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				v259 = clt_r(v82, mul_r(v234, v254));
				v260 = and_r(v101, v259);
				v261 = any(&v260);
				if v261 {
					'b42: {
						v273 = fla(cx.fp as u64 + 73984, 480);
						v274 = (l64(v113)[first(&v260)] as u64);
						v276 = eq64(v113, splat64(v274 as u64));
						v277 = bic_r(v260, v276);
						v279 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v280 = bic_r(v260, v279);
						v281 = orr_r(v277, v280);
						v282 = any(&v281);
						if v282 {
							i1ded93c931ee16fd(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v260, v113, splat64(v142 as u64));
							v286 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v260, 480);
							break 'b42;
						} else {
							i73854fd3e995eb4b(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v260, v274, v142);
							v290 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v260, 480);
							break 'b42;
						}
					}
					ib992ee6bb2f3c50c(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v260, v113, splat64(v142 as u64), v273, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `enc_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c8bc837906a39da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v54: u32;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v70: bool;
	let mut v225: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v78: R<1>;
	let mut v90: bool;
	let mut v233: R<1>;
	let mut v245: bool;
	let mut v85: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v240: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v107: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v253: R<1>;
	let mut v265: bool;
	let mut v114: R<1>;
	let mut v121: bool;
	let mut v260: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v275: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v282: R<1>;
	let mut v287: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v288: R<1>;
	let mut v292: R<1>;
	let mut v296: R<1>;
	let mut v152: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v182: R<1>;
	let mut v301: u32;
	let mut v330: bool;
	let mut v171: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v304: R<2>;
	let mut v306: u64;
	let mut v307: R<2>;
	let mut v311: u8;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v178: R<1>;
	let mut v320: u32;
	let mut v350: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v332: R<1>;
	let mut v340: R<1>;
	let mut v360: R<1>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v31 > 1u32)) {
			v36 = v31;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b8: {
		v38 = (((v29.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v38 == 2u32)) {
			'b9: {
				v43 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v43 > 1u32)) {
					v54 = v43;
					break 'b9;
				} else {
					v54 = 1u32;
					break 'b9;
				}
			}
			v55 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, 16u32, 4u32);
			v56 = 24u32.wrapping_mul(v36);
			v57 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, v56, 4u32);
			v58 = ceq_r(v55, splat(4294967295u32 as u32));
			v61 = orr_r(v58, ceq_r(v57, splat(4294967295u32 as u32)));
			v62 = and_r(v3, v61);
			v63 = bic_r(v3, v62);
			v64 = any(&v63);
			if v64 {
				(v68, v69) = (v63, splat(0u32 as u32));
				'l17: loop {
					'b25: {
						v70 = any(&v68);
						if v70 {
							v73 = clt_r(v69, splat(16u32 as u32));
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v78 = add_r(v55, v69);
								{ let i = words1(v78); stj_u32(v74, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v75 {
									v85 = bsl_r(v74, add_r(v69, splat(4u32 as u32)), v69);
									(v68, v69) = (v74, v85);
									continue 'l17;
								} else {
									(v88, v89) = (v63, splat(0u32 as u32));
									break 'b25;
								}
							} else {
								(v88, v89) = (v63, splat(0u32 as u32));
								break 'b25;
							}
						} else {
							(v88, v89) = (v63, splat(0u32 as u32));
							break 'b25;
						}
					}
					'l25: loop {
						'b39: {
							v90 = any(&v88);
							if v90 {
								v102 = clt_r(v89, splat(v56 as u32));
								v103 = and_r(v88, v102);
								v104 = any(&v103);
								if v104 {
									v107 = add_r(v57, v89);
									{ let i = words1(v107); stj_u32(v103, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v104 {
										v114 = bsl_r(v103, add_r(v89, splat(4u32 as u32)), v89);
										(v88, v89) = (v103, v114);
										continue 'l25;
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
						v92 = add_r(v55, splat(0u32 as u32));
						{ let i = words1(v92); stj_u32(v63, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v96 = add_r(v55, splat(4u32 as u32));
						{ let i = words1(v96); stj_u32(v63, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v117, v118, v119, v120) = (v63, splat(0u32 as u32), splat(4294967295u32 as u32), v62);
						'l45: loop {
							'b57: {
								v121 = any(&v117);
								if v121 {
									v129 = clt_r(v118, splat(v31 as u32));
									v130 = and_r(v117, v129);
									v131 = any(&v130);
									if v131 {
										'b68: {
											v135 = add_r(v57, mul_r(v118, splat(24u32 as u32)));
											v136 = 64u32.wrapping_mul(v54);
											v137 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v130, a3, 1u32, v136, 8u32);
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = and_r(v130, v139);
											v141 = bsl_r(v140, splat(4294967295u32 as u32), v119);
											v142 = orr_r(v120, v140);
											v143 = bic_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												(v150, v151) = (v143, splat(0u32 as u32));
												'l67: loop {
													'b80: {
														v152 = any(&v150);
														if v152 {
															v166 = clt_r(v151, splat(v136 as u32));
															v167 = and_r(v150, v166);
															v168 = any(&v167);
															if v168 {
																v171 = add_r(v137, v151);
																{ let i = words1(v171); stj_u32(v167, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v168 {
																	v178 = bsl_r(v167, add_r(v151, splat(4u32 as u32)), v151);
																	(v150, v151) = (v167, v178);
																	continue 'l67;
																} else {
																	break 'b80;
																}
															} else {
																break 'b80;
															}
														} else {
															break 'b80;
														}
													}
													v154 = add_r(v135, splat(0u32 as u32));
													{ let i = words1(v154); stj_u32(v143, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v158 = add_r(v135, splat(8u32 as u32));
													{ let i = words1(v158); stj_u32(v143, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a1, add_r(v135, splat(16u32 as u32)), v137, v43, 8u32);
													break 'b68;
												}
											} else {
												break 'b68;
											}
										}
										if v144 {
											v182 = bsl_r(v143, add_r(v118, splat(1u32 as u32)), v118);
											(v117, v118, v119, v120) = (v143, v182, v141, v142);
											continue 'l45;
										} else {
											(v123, v124) = (v142, v141);
											break 'b57;
										}
									} else {
										(v123, v124) = (v120, v119);
										break 'b57;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b57;
								}
							}
							v125 = bic_r(v63, v123);
							v126 = any(&v125);
							if v126 {
								ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v125, a1, add_r(v55, splat(8u32 as u32)), v57, v31, 4u32);
								v187 = bsl_r(v125, v55, v124);
								v188 = orr_r(v123, v125);
								(v47, v48, v49) = (v8, v187, v188);
								break 'b8;
							} else {
								(v47, v48, v49) = (v125, v124, v123);
								break 'b8;
							}
						}
					}
				}
			} else {
				(v47, v48, v49) = (v63, splat(4294967295u32 as u32), v62);
				break 'b8;
			}
		} else {
			(v47, v48, v49) = (v3, splat(v11 as u32), v8);
			break 'b8;
		}
	}
	'b16: {
		v50 = any(&v47);
		if v50 {
			v191 = fla(cx.fp as u64 + 8448, 216);
			icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
			v193 = fla(cx.fp as u64 + 33280, 216);
			cpy(at((cx.fp as u64 + 8448), iota(0), 216), at((cx.fp as u64 + 33280), iota(0), 216), &v47, 216);
			v196 = ld_u32(((cx.fp as u64 + 8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v198 = cgt_r(v196, splat(1u32 as u32));
			v199 = bic_r(v47, v198);
			v200 = bsl_r(v199, splat(1u32 as u32), v196);
			v201 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 112u32, 8u32);
			v202 = 136u32.wrapping_mul(v36);
			v203 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v202, 8u32);
			v204 = mul_r(splat(200u32 as u32), v200);
			v205 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v204, 8u32);
			v206 = ceq_r(v201, splat(4294967295u32 as u32));
			v208 = orr_r(v206, ceq_r(v203, splat(4294967295u32 as u32)));
			v211 = orr_r(v208, ceq_r(v205, splat(4294967295u32 as u32)));
			v212 = and_r(v47, v211);
			v213 = bsl_r(v212, splat(4294967295u32 as u32), v48);
			v214 = orr_r(v49, v212);
			v215 = bic_r(v47, v214);
			v216 = any(&v215);
			if v216 {
				(v223, v224) = (v215, splat(0u32 as u32));
				'l18: loop {
					'b28: {
						v225 = any(&v223);
						if v225 {
							v228 = clt_r(v224, splat(112u32 as u32));
							v229 = and_r(v223, v228);
							v230 = any(&v229);
							if v230 {
								v233 = add_r(v201, v224);
								{ let i = words1(v233); stj_u32(v229, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v230 {
									v240 = bsl_r(v229, add_r(v224, splat(4u32 as u32)), v224);
									(v223, v224) = (v229, v240);
									continue 'l18;
								} else {
									(v243, v244) = (v215, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v243, v244) = (v215, splat(0u32 as u32));
								break 'b28;
							}
						} else {
							(v243, v244) = (v215, splat(0u32 as u32));
							break 'b28;
						}
					}
					'l28: loop {
						'b42: {
							v245 = any(&v243);
							if v245 {
								v248 = clt_r(v244, splat(v202 as u32));
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									v253 = add_r(v203, v244);
									{ let i = words1(v253); stj_u32(v249, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v250 {
										v260 = bsl_r(v249, add_r(v244, splat(4u32 as u32)), v244);
										(v243, v244) = (v249, v260);
										continue 'l28;
									} else {
										(v263, v264) = (v215, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v263, v264) = (v215, splat(0u32 as u32));
									break 'b42;
								}
							} else {
								(v263, v264) = (v215, splat(0u32 as u32));
								break 'b42;
							}
						}
						'l42: loop {
							'b54: {
								v265 = any(&v263);
								if v265 {
									v270 = clt_r(v264, v204);
									v271 = and_r(v263, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v205, v264);
										{ let i = words1(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v264, splat(4u32 as u32)), v264);
											(v263, v264) = (v271, v282);
											continue 'l42;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
							'b66: {
								if ((v31 < 8u32)) {
									v287 = v31;
									break 'b66;
								} else {
									v287 = 8u32;
									break 'b66;
								}
							}
							'b77: {
								v288 = add_r(v201, splat(0u32 as u32));
								{ let i = words1(v288); stj_u32(v215, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v292 = add_r(v201, splat(4u32 as u32));
								{ let i = words1(v292); stj_u32(v215, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v296 = add_r(v201, splat(8u32 as u32));
								{ let i = words1(v296); stj_u32(v215, splat(v287 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v216 {
									if ((0u32 < v287)) {
										v301 = 0u32;
										'l81: loop {
											v304 = add64(add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v306 = (2u32.wrapping_mul(v301) as u64);
											v307 = add64(v304, splat64(v306 as u64));
											v311 = (((v29.wrapping_add(((48u32.wrapping_add(v301) as u64))) as u64)) as *const u8).read_unaligned();
											{ let i = words1(v201); stj_u16(v215, splat(((v311 as u16)) as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v306 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v216 {
												v320 = v301.wrapping_add(1u32);
												if v216 {
													if ((v320 < v287)) {
														v301 = v320;
														continue 'l81;
													} else {
														(v328, v329) = (v215, splat(0u32 as u32));
														break 'b77;
													}
												} else {
													(v328, v329) = (v215, splat(0u32 as u32));
													break 'b77;
												}
											} else {
												(v328, v329) = (v215, splat(0u32 as u32));
												break 'b77;
											}
										}
									} else {
										(v328, v329) = (v215, splat(0u32 as u32));
										break 'b77;
									}
								} else {
									(v328, v329) = (v215, splat(0u32 as u32));
									break 'b77;
								}
							}
							'l77: loop {
								'b90: {
									v330 = any(&v328);
									if v330 {
										v343 = clt_r(v329, v196);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											v350 = add_r(add_r(v205, mul_r(v329, splat(200u32 as u32))), splat(0u32 as u32));
											v352 = add64(splat64(a1 as u64), cat_w(v350, R([vdupq_n_u32(0); 1])));
											v353 = ic13463d04c5ad273(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v344, v29, v329);
											{ let i = words1(v350); stj_u32(v344, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v355 = bic_r(v344, v214);
											v356 = any(&v355);
											if v356 {
												v360 = bsl_r(v355, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329) = (v355, v360);
												continue 'l77;
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v332 = add_r(v201, splat(12u32 as u32));
								{ let i = words1(v332); stj_u32(v215, v196, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(32u32 as u32)), v203, v31, 8u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(40u32 as u32)), v205, v196, 8u32);
								v340 = bsl_r(v215, v201, v213);
								v219 = v340;
								break 'b16;
							}
						}
					}
				}
			} else {
				v219 = v213;
				break 'b16;
			}
		} else {
			v219 = v48;
			break 'b16;
		}
	}
	return v219;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c8e1d5105a55b3e(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v12: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v23: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v8 {
			v16 = v10.wrapping_sub(v12);
			v23 = v16;
			break 'b3;
		} else {
			v18 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v14);
			v20 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = v18.wrapping_sub(v20);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

