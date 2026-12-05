//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if627c3bfadea3bb3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v173: R<1>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66, v67, v68) = (v60, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
		'l3: loop {
			'b8: {
				v69 = any(&v65);
				if v69 {
					v73 = clt_r(v66, splat(v45 as u32));
					v74 = and_r(v65, v73);
					v75 = any(&v74);
					if v75 {
						'b13: {
							v81 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v84 = add64(splat64(a4 as u64), v83);
							v85 = add64(splat64(a5 as u64), v83);
							v88 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v89 = add64(v84, splat64(v88 as u64));
							v90 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))) as *const u8, ix_on(v74, v81), 4);
							v91 = ceq_r(v90, splat(0u32 as u32));
							v92 = v91;
							v93 = bic_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v81), 4);
								v99 = cne_r(v98, splat(0u32 as u32));
								v100 = v99;
								v101 = bic_r(v93, v100);
								v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v81), 4);
								v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
								v109 = v106;
								break 'b13;
							} else {
								v109 = v91;
								break 'b13;
							}
						}
						'b16: {
							v110 = v109;
							v111 = and_r(v74, v110);
							v112 = any(&v111);
							if v112 {
								v114 = (l64(v84)[first(&v111) & 7] as u64);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
								v118 = v111;
								break 'b16;
							} else {
								v118 = v35;
								break 'b16;
							}
						}
						'b21: {
							v119 = bic_r(v74, v118);
							v120 = bic_r(v119, v59);
							v121 = any(&v120);
							if v121 {
								'b22: {
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v130 = (l64(v126)[first(&v120) & 7] as u64);
									v131 = (l64(v129)[first(&v120) & 7] as u64);
									v132 = (l64(v84)[first(&v120) & 7] as u64);
									v133 = (l64(v85)[first(&v120) & 7] as u64);
									v134 = i310ffdfd3a5a1a23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words1(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words1(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v141 {
										v159 = (l64(v126)[first(&v136) & 7] as u64);
										v160 = (l64(v129)[first(&v136) & 7] as u64);
										v161 = (l64(v84)[first(&v136) & 7] as u64);
										v162 = (l64(v85)[first(&v136) & 7] as u64);
										v163 = i7b042e1ad09b9c57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words1(v168)[first(&v120) & 7] as u32);
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
								(v144, v145) = (v139, v168);
								break 'b21;
							} else {
								(v144, v145) = (v67, v68);
								break 'b21;
							}
						}
						v146 = bic_r(v74, v59);
						v147 = any(&v146);
						if v147 {
							v173 = bsl_r(v146, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v146, v173, v144, v145);
							continue 'l3;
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
			if v61 {
				i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if632da0288b16d9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<2>;
	let mut v186: u64;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v196: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v214: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v237: u64;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v230: R<1>;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: bool;
	let mut v258: u32;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v270: R<1>;
	let mut v280: bool;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v294: R<1>;
	let mut v296: u32;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v839: u32;
	let mut v840: R<1>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v350: bool;
	let mut v850: bool;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v339: R<1>;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v352: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v852: R<1>;
	let mut v1005: bool;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: bool;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: bool;
	let mut v1007: R<1>;
	let mut v386: u32;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v873: R<1>;
	let mut v875: R<1>;
	let mut v878: R<1>;
	let mut v901: u32;
	let mut v902: u64;
	let mut v903: u32;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<2>;
	let mut v913: R<1>;
	let mut v914: R<2>;
	let mut v1015: u32;
	let mut v1016: u32;
	let mut v1017: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v427: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v920: bool;
	let mut v1025: R<1>;
	let mut v1021: R<1>;
	let mut v1023: R<1>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v883: u32;
	let mut v884: u32;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v990: u32;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: bool;
	let mut v1062: u32;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<2>;
	let mut v1068: R<2>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v435: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v1033: u32;
	let mut v1034: R<1>;
	let mut v1039: R<1>;
	let mut v1041: R<2>;
	let mut v1045: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v420: R<1>;
	let mut v457: bool;
	let mut v894: R<1>;
	let mut v935: R<1>;
	let mut v937: R<1>;
	let mut v940: R<1>;
	let mut v1051: R<1>;
	let mut v1052: bool;
	let mut v1075: bool;
	let mut v1204: u64;
	let mut v1205: u64;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v1055: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: bool;
	let mut v1077: R<1>;
	let mut v470: u32;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v478: u32;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v461: bool;
	let mut v945: u32;
	let mut v946: u32;
	let mut v948: R<1>;
	let mut v951: R<1>;
	let mut v1091: u32;
	let mut v1092: u32;
	let mut v1093: bool;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v497: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v1096: R<1>;
	let mut v1098: R<1>;
	let mut v1101: R<1>;
	let mut v1117: u32;
	let mut v1118: u64;
	let mut v1119: u32;
	let mut v1120: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1126: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<2>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v591: R<1>;
	let mut v592: u64;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v961: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v971: R<1>;
	let mut v972: R<2>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1107: bool;
	let mut v1140: bool;
	let mut v512: u32;
	let mut v513: u32;
	let mut v514: u32;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v976: u32;
	let mut v977: u32;
	let mut v979: R<1>;
	let mut v980: u32;
	let mut v983: R<2>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v1110: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: bool;
	let mut v1196: u32;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v519: bool;
	let mut v581: R<1>;
	let mut v603: u64;
	let mut v604: bool;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v987: R<1>;
	let mut v1148: u32;
	let mut v1149: u32;
	let mut v1150: bool;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v613: u32;
	let mut v614: u64;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v1157: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v577: R<1>;
	let mut v537: u32;
	let mut v538: u64;
	let mut v540: u32;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: u32;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v619: bool;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v554: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v1165: u32;
	let mut v1166: R<1>;
	let mut v1171: R<1>;
	let mut v1173: R<2>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1180: R<1>;
	let mut v1182: R<2>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<2>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v634: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v1189: R<1>;
	let mut v1190: bool;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v562: R<1>;
	let mut v643: R<1>;
	let mut v655: bool;
	let mut v1193: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v665: u32;
	let mut v667: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v673: u32;
	let mut v675: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v709: u32;
	let mut v710: u32;
	let mut v711: u32;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v716: bool;
	let mut v830: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v826: R<1>;
	let mut v729: u32;
	let mut v730: u32;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v739: u32;
	let mut v740: u64;
	let mut v742: u32;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v749: u32;
	let mut v751: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v763: R<1>;
	let mut v765: R<2>;
	let mut v768: R<1>;
	let mut v772: R<1>;
	let mut v776: R<1>;
	let mut v778: R<2>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v813: R<1>;
	let mut v817: R<1>;
	let mut v818: bool;
	let mut v802: R<1>;
	let mut v804: R<1>;
	let mut v822: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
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
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = fla((cx.fp as u64).wrapping_add(22528), 48);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = fla((cx.fp as u64).wrapping_add(24064), 48);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
				v186 = (cx.fp as u64).wrapping_add(34816);
				cpy(at((cx.fp as u64).wrapping_add(24064), iota(0), 48), [(v186 as u64); 8], &v150, 48);
				cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(24064), &v150, 48);
				(v191, v192, v193) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v194 = any(&v191);
						if v194 {
							v207 = clt_r(v192, splat(v176 as u32));
							v208 = and_r(v191, v207);
							v209 = any(&v208);
							if v209 {
								'b23: {
									v212 = (words1(v192)[first(&v208) & 7] as u32);
									v213 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									v214 = (v213 != 4294967295u32);
									if v214 {
										v217 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
										v218 = bsl_r(v208, v217, splat(if v214 { u32::MAX } else { 0 }));
										v221 = v218;
										break 'b23;
									} else {
										v221 = splat(if v214 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v222 = v221;
								v223 = and_r(v208, v222);
								v225 = bsl_r(v223, add_r(v193, splat(1u32 as u32)), v193);
								v226 = bic_r(v208, v149);
								v227 = any(&v226);
								if v227 {
									v230 = bsl_r(v226, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v226, v230, v225);
									continue 'l13;
								} else {
									v196 = v225;
									break 'b18;
								}
							} else {
								v196 = v193;
								break 'b18;
							}
						} else {
							v196 = v193;
							break 'b18;
						}
					}
					'b24: {
						v197 = (((v178 as u64)) as *const u32).read_unaligned();
						v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v237 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 7] as u64);
							v238 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v237);
							v240 = bsl_r(v203, splat(if ((!v238)) { u32::MAX } else { 0 }), v201);
							v243 = v240;
							break 'b24;
						} else {
							v243 = v201;
							break 'b24;
						}
					}
					v244 = v243;
					v245 = and_r(v150, v244);
					v246 = orr_r(v149, v245);
					v247 = bic_r(v150, v246);
					v248 = any(&v247);
					if v248 {
						'b31: {
							v250 = (((v178 as u64)) as *const u32).read_unaligned();
							v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v247, v87, v250);
							v253 = (((v251.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v254 = (v253 != 0u32);
							if v254 {
								v258 = (((v251.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v260 = bsl_r(v247, splat(if ((v258 == 0u32)) { u32::MAX } else { 0 }), splat(if v254 { u32::MAX } else { 0 }));
								v263 = v260;
								break 'b31;
							} else {
								v263 = splat(if v254 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b35: {
							v264 = v263;
							v265 = and_r(v247, v264);
							v266 = any(&v265);
							if v266 {
								(v274, v275, v276, v277, v278, v279) = (v265, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v280 = any(&v274);
										if v280 {
											v288 = clt_r(v275, splat(8u32 as u32));
											v289 = and_r(v274, v288);
											v290 = any(&v289);
											if v290 {
												'b51: {
													v294 = add_r(splat(v174.wrapping_mul(8u32) as u32), v275);
													v296 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v299 = add_r(add_r(splat(v296 as u32), mul_r(splat(128u32 as u32), v294)), splat(8u32 as u32));
													v302 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v289, v299), 1);
													v304 = bsl_r(v289, cne_r(v302, splat(0u32 as u32)), v276);
													v306 = ceq_r(v304, R([vdupq_n_u32(0); 1]));
													v307 = and_r(v289, v306);
													v308 = bic_r(v289, v307);
													v309 = bic_r(v308, v246);
													v310 = any(&v309);
													if v310 {
														v313 = bsl_r(v309, splat(if true { u32::MAX } else { 0 }), v277);
														v314 = add_r(splat(5u32 as u32), v275);
														v318 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v309, v314), 4);
														v319 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v309, v87, v318);
														v321 = lda_u32(add64(v319, splat64(328u64 as u64)), v309);
														v323 = bsl_r(v309, ceq_r(v321, splat(810440018u32 as u32)), v278);
														v324 = v323;
														v325 = and_r(v309, v324);
														v327 = lda_u32(add64(v319, splat64(332u64 as u64)), v325);
														v329 = bsl_r(v325, add_r(v279, v327), v279);
														(v332, v333, v334) = (v313, v323, v329);
														break 'b51;
													} else {
														(v332, v333, v334) = (v277, v278, v279);
														break 'b51;
													}
												}
												v335 = bic_r(v289, v246);
												v336 = any(&v335);
												if v336 {
													v339 = bsl_r(v335, add_r(v275, splat(1u32 as u32)), v275);
													(v274, v275, v276, v277, v278, v279) = (v335, v339, v304, v332, v333, v334);
													continue 'l34;
												} else {
													(v282, v283) = (v334, v332);
													break 'b42;
												}
											} else {
												(v282, v283) = (v279, v277);
												break 'b42;
											}
										} else {
											(v282, v283) = (v279, v277);
											break 'b42;
										}
									}
									v284 = bic_r(v265, v246);
									v285 = any(&v284);
									if v285 {
										(v344, v345, v346, v347, v348, v349) = (v284, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v282);
										'l52: loop {
											'b65: {
												v350 = any(&v344);
												if v350 {
													v358 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v359 = bsl_r(v344, splat(v358 as u32), v346);
													v361 = clt_r(v345, v359);
													v362 = and_r(v344, v361);
													v363 = any(&v362);
													if v363 {
														'b82: {
															v366 = mul_r(splat(8u32 as u32), v345);
															v369 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v366, splat(4u32 as u32))));
															v372 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v362, v369), 1);
															v373 = bsl_r(v362, v372, v347);
															v374 = cne_r(v373, splat(4294967295u32 as u32));
															v375 = v374;
															v376 = and_r(v362, v375);
															v379 = and_r(v374, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v373.0[r], vdupq_n_s32(-3)))), splat(v174 as u32)));
															v380 = v379;
															v381 = and_r(v362, v380);
															v382 = any(&v381);
															if v382 {
																v386 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v389 = add_r(add_r(splat(v386 as u32), mul_r(splat(128u32 as u32), v373)), splat(8u32 as u32));
																v392 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v381, v389), 1);
																v394 = bsl_r(v381, cne_r(v392, splat(0u32 as u32)), v379);
																v397 = v394;
																break 'b82;
															} else {
																v397 = v379;
																break 'b82;
															}
														}
														'b104: {
															v398 = v397;
															v399 = and_r(v362, v398);
															v400 = any(&v399);
															if v400 {
																v404 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v366, splat(2u32 as u32))));
																v407 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v399, v404), 1);
																v408 = bsl_r(v399, v407, v348);
																v409 = i96c8f84c1060e180(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v399, v87, v408);
																v411 = bsl_r(v399, add_r(v349, v409), v349);
																(v414, v415) = (v408, v411);
																break 'b104;
															} else {
																(v414, v415) = (v348, v349);
																break 'b104;
															}
														}
														v416 = bic_r(v362, v246);
														v417 = any(&v416);
														if v417 {
															v420 = bsl_r(v416, add_r(v345, splat(1u32 as u32)), v345);
															(v344, v345, v346, v347, v348, v349) = (v416, v420, v359, v373, v414, v415);
															continue 'l52;
														} else {
															v352 = v415;
															break 'b65;
														}
													} else {
														v352 = v349;
														break 'b65;
													}
												} else {
													v352 = v349;
													break 'b65;
												}
											}
											v353 = v283;
											v354 = and_r(v284, v353);
											v355 = any(&v354);
											if v355 {
												(v425, v426) = (v354, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v427 = any(&v425);
														if v427 {
															v439 = clt_r(v426, mul_r(splat(2u32 as u32), v352));
															v440 = and_r(v425, v439);
															v441 = any(&v440);
															if v441 {
																v445 = bsl_r(v440, mul_r(v426, splat(2u32 as u32)), v426);
																v446 = bic_r(v440, v246);
																(v425, v426) = (v446, v445);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v429 = bic_r(v354, v246);
													v431 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v426));
													v433 = add_r(add_r(v431, splat(4u32 as u32)), splat(160u32 as u32));
													v435 = (((base_on(&v429, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v449, v450, v451, v452, v453, v454, v455, v456) = (v429, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v433);
													'l119: loop {
														'b139: {
															v457 = any(&v449);
															if v457 {
																v464 = clt_r(v450, splat(v435 as u32));
																v465 = and_r(v449, v464);
																v466 = any(&v465);
																if v466 {
																	v470 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v472 = add_r(splat(v470 as u32), mul_r(splat(4u32 as u32), v450));
																	v475 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v465, v472), 1);
																	v476 = bsl_r(v465, v475, v451);
																	v478 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v480 = add_r(splat(v478 as u32), mul_r(splat(4u32 as u32), v476));
																	v483 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v465, v480), 1);
																	v484 = bsl_r(v465, v483, v452);
																	v485 = add_r(v484, splat(24u32 as u32));
																	v488 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v465, v485), 1);
																	(v491, v492, v493, v494, v495, v496) = (v465, splat(1u32 as u32), v453, v454, v455, v456);
																	'l145: loop {
																		'b164: {
																			v497 = any(&v491);
																			if v497 {
																				v507 = clt_r(v492, v488);
																				v508 = and_r(v491, v507);
																				v509 = any(&v508);
																				if v509 {
																					'b187: {
																						v512 = (words1(v450)[first(&v508) & 7] as u32);
																						v513 = (words1(v492)[first(&v508) & 7] as u32);
																						v514 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v508, v156, v165, v174, v512, v513);
																						if ((v514 == 0u32)) {
																							(v524, v525, v526, v527) = (v493, v494, v495, v496);
																							break 'b187;
																						} else {
																							v519 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v508, v156, v165, v174, v512, v513, v514);
																							if ((!v519)) {
																								(v524, v525, v526, v527) = (v493, v494, v495, v496);
																								break 'b187;
																							} else {
																								if v509 {
																									v537 = (((v101.wrapping_add((((5u32.wrapping_add(((v514.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v538 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v508, v87, v537);
																									v540 = (((v538.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v542 = bsl_r(v508, splat(if ((v540 == 810440018u32)) { u32::MAX } else { 0 }), v493);
																									v543 = v542;
																									v544 = and_r(v508, v543);
																									v545 = bic_r(v508, v543);
																									v547 = (((base_on(&v544, (v538.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																									v549 = bsl_r(v545, splat(0u32 as u32), bsl_r(v544, splat(v547 as u32), v494));
																									(v552, v553) = (v508, splat(16u32 as u32));
																									'l202: loop {
																										'b215: {
																											v554 = any(&v552);
																											if v554 {
																												v566 = clt_r(v553, mul_r(splat(2u32 as u32), v549));
																												v567 = and_r(v552, v566);
																												v568 = any(&v567);
																												if v568 {
																													v572 = bsl_r(v567, mul_r(v553, splat(2u32 as u32)), v553);
																													v573 = bic_r(v567, v246);
																													(v552, v553) = (v573, v572);
																													continue 'l202;
																												} else {
																													break 'b215;
																												}
																											} else {
																												break 'b215;
																											}
																										}
																										v556 = bic_r(v508, v246);
																										v558 = bsl_r(v556, add_r(v495, splat(1u32 as u32)), v495);
																										v562 = bsl_r(v556, add_r(v496, mul_r(splat(4u32 as u32), add_r(v553, v549))), v496);
																										(v524, v525, v526, v527) = (v542, v549, v558, v562);
																										break 'b187;
																									}
																								} else {
																									(v524, v525, v526, v527) = (v493, v494, v495, v496);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v528 = bic_r(v508, v246);
																					v529 = any(&v528);
																					if v529 {
																						v577 = bsl_r(v528, add_r(v492, splat(1u32 as u32)), v492);
																						(v491, v492, v493, v494, v495, v496) = (v528, v577, v524, v525, v526, v527);
																						continue 'l145;
																					} else {
																						(v499, v500, v501, v502) = (v524, v525, v526, v527);
																						break 'b164;
																					}
																				} else {
																					(v499, v500, v501, v502) = (v493, v494, v495, v496);
																					break 'b164;
																				}
																			} else {
																				(v499, v500, v501, v502) = (v493, v494, v495, v496);
																				break 'b164;
																			}
																		}
																		v503 = bic_r(v465, v246);
																		v504 = any(&v503);
																		if v504 {
																			v581 = bsl_r(v503, add_r(v450, splat(1u32 as u32)), v450);
																			(v449, v450, v451, v452, v453, v454, v455, v456) = (v503, v581, v476, v484, v499, v500, v501, v502);
																			continue 'l119;
																		} else {
																			(v459, v460) = (v501, v502);
																			break 'b139;
																		}
																	}
																} else {
																	(v459, v460) = (v455, v456);
																	break 'b139;
																}
															} else {
																(v459, v460) = (v455, v456);
																break 'b139;
															}
														}
														v461 = any(&v429);
														if v461 {
															'b165: {
																v585 = cgt_r(v459, splat(8u32 as u32));
																v586 = and_r(v429, v585);
																v587 = any(&v586);
																if v587 {
																	{ let a = [(v251.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v586); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v592 = v112.wrapping_add(360u64);
																	(((v592 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v595 = orr_r(v246, v586);
																	v598 = v595;
																	break 'b165;
																} else {
																	v598 = v246;
																	break 'b165;
																}
															}
															v599 = bic_r(v429, v598);
															v600 = any(&v599);
															if v600 {
																v603 = (l64(cat_w(v460, R([vdupq_n_u32(0); 1])))[first(&v599) & 7] as u64);
																v604 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v599, v112, 15u32, v603);
																v606 = splat(if ((!v604)) { u32::MAX } else { 0 });
																v607 = and_r(v599, v606);
																v608 = orr_r(v598, v607);
																v609 = bic_r(v599, v608);
																v610 = any(&v609);
																if v610 {
																	v613 = (((v181 as u64)) as *const u32).read_unaligned();
																	v614 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v609, v87, v613);
																	(v617, v618) = (v609, splat(0u32 as u32));
																	'l200: loop {
																		'b211: {
																			v619 = any(&v617);
																			if v619 {
																				v628 = clt_r(v618, v426);
																				v629 = and_r(v617, v628);
																				v630 = any(&v629);
																				if v630 {
																					v634 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v618));
																					{ let i = words1(v634); stj_u32(v629, splat(0u32 as u32), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v638 = bic_r(v629, v608);
																					v639 = any(&v638);
																					if v639 {
																						v643 = bsl_r(v638, add_r(v618, splat(1u32 as u32)), v618);
																						(v617, v618) = (v638, v643);
																						continue 'l200;
																					} else {
																						break 'b211;
																					}
																				} else {
																					break 'b211;
																				}
																			} else {
																				break 'b211;
																			}
																		}
																		(((v614.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v426)[last(&v609)] as u32));
																		{ let i = words1(v431); stj_u32(v609, v459, |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v646, v647, v648, v649, v650, v651, v652, v653, v654) = (v609, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v433);
																		'l218: loop {
																			'b225: {
																				v655 = any(&v646);
																				if v655 {
																					v659 = clt_r(v647, splat(v435 as u32));
																					v660 = and_r(v646, v659);
																					v661 = any(&v660);
																					if v661 {
																						v665 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v667 = add_r(splat(v665 as u32), mul_r(splat(4u32 as u32), v647));
																						v670 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v660, v667), 1);
																						v671 = bsl_r(v660, v670, v648);
																						v673 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v675 = add_r(splat(v673 as u32), mul_r(splat(4u32 as u32), v671));
																						v678 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v660, v675), 1);
																						v679 = bsl_r(v660, v678, v649);
																						v680 = add_r(v679, splat(24u32 as u32));
																						v683 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v660, v680), 1);
																						(v686, v687, v688, v689, v690, v691, v692) = (v660, splat(1u32 as u32), v650, v651, v652, v653, v654);
																						'l226: loop {
																							'b233: {
																								v693 = any(&v686);
																								if v693 {
																									v704 = clt_r(v687, v683);
																									v705 = and_r(v686, v704);
																									v706 = any(&v705);
																									if v706 {
																										'b238: {
																											v709 = (words1(v647)[first(&v705) & 7] as u32);
																											v710 = (words1(v687)[first(&v705) & 7] as u32);
																											v711 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v705, v156, v165, v174, v709, v710);
																											if ((v711 == 0u32)) {
																												(v721, v722, v723, v724, v725) = (v688, v689, v690, v691, v692);
																												break 'b238;
																											} else {
																												v716 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v705, v156, v165, v174, v709, v710, v711);
																												if ((!v716)) {
																													(v721, v722, v723, v724, v725) = (v688, v689, v690, v691, v692);
																													break 'b238;
																												} else {
																													if v706 {
																														v729 = v711.wrapping_sub(1u32);
																														v730 = (v729 & 255u32);
																														v731 = bsl_r(v705, v431, v688);
																														v732 = add_r(v731, splat(4u32 as u32));
																														v734 = add_r(v732, mul_r(splat(20u32 as u32), v689));
																														v739 = (((v101.wrapping_add((((5u32.wrapping_add(v730) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v740 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v705, v87, v739);
																														v742 = (((v740.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																														v744 = bsl_r(v705, splat(if ((v742 == 810440018u32)) { u32::MAX } else { 0 }), v690);
																														v745 = v744;
																														v746 = and_r(v705, v745);
																														v747 = bic_r(v705, v745);
																														v749 = (((base_on(&v746, (v740.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																														v751 = bsl_r(v747, splat(0u32 as u32), bsl_r(v746, splat(v749 as u32), v691));
																														(v754, v755) = (v705, splat(16u32 as u32));
																														'l245: loop {
																															'b250: {
																																v756 = any(&v754);
																																if v756 {
																																	v785 = clt_r(v755, mul_r(splat(2u32 as u32), v751));
																																	v786 = and_r(v754, v785);
																																	v787 = any(&v786);
																																	if v787 {
																																		v791 = bsl_r(v786, mul_r(v755, splat(2u32 as u32)), v755);
																																		v792 = bic_r(v786, v608);
																																		(v754, v755) = (v792, v791);
																																		continue 'l245;
																																	} else {
																																		break 'b250;
																																	}
																																} else {
																																	break 'b250;
																																}
																															}
																															v758 = bic_r(v705, v608);
																															v759 = add_r(v734, splat(0u32 as u32));
																															{ let i = words1(v759); stj_u32(v758, splat(v730 as u32), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v763 = add_r(v734, splat(4u32 as u32));
																															v765 = add64(splat64(v614 as u64), cat_w(v763, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v763); stj_u32(v758, splat(v729.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v768 = add_r(v734, splat(8u32 as u32));
																															{ let i = words1(v768); stj_u32(v758, v755, |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v772 = add_r(v734, splat(12u32 as u32));
																															{ let i = words1(v772); stj_u32(v758, v692, |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v776 = add_r(v734, splat(16u32 as u32));
																															v778 = add64(splat64(v614 as u64), cat_w(v776, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v776); stj_u32(v758, add_r(v692, mul_r(splat(4u32 as u32), v755)), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v795, v796) = (v758, splat(0u32 as u32));
																															'l251: loop {
																																'b256: {
																																	v797 = any(&v795);
																																	if v797 {
																																		v807 = clt_r(v796, v755);
																																		v808 = and_r(v795, v807);
																																		v809 = any(&v808);
																																		if v809 {
																																			v813 = add_r(v692, mul_r(splat(4u32 as u32), v796));
																																			{ let i = words1(v813); stj_u32(v808, splat(0u32 as u32), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v817 = bic_r(v808, v608);
																																			v818 = any(&v817);
																																			if v818 {
																																				v822 = bsl_r(v817, add_r(v796, splat(1u32 as u32)), v796);
																																				(v795, v796) = (v817, v822);
																																				continue 'l251;
																																			} else {
																																				break 'b256;
																																			}
																																		} else {
																																			break 'b256;
																																		}
																																	} else {
																																		break 'b256;
																																	}
																																}
																																v802 = bsl_r(v758, add_r(v692, mul_r(splat(4u32 as u32), add_r(v755, v751))), v692);
																																v804 = bsl_r(v758, add_r(v689, splat(1u32 as u32)), v689);
																																(v721, v722, v723, v724, v725) = (v731, v804, v744, v751, v802);
																																break 'b238;
																															}
																														}
																													} else {
																														(v721, v722, v723, v724, v725) = (v688, v689, v690, v691, v692);
																														break 'b238;
																													}
																												}
																											}
																										}
																										v726 = bic_r(v705, v608);
																										v727 = any(&v726);
																										if v727 {
																											v826 = bsl_r(v726, add_r(v687, splat(1u32 as u32)), v687);
																											(v686, v687, v688, v689, v690, v691, v692) = (v726, v826, v721, v722, v723, v724, v725);
																											continue 'l226;
																										} else {
																											(v695, v696, v697, v698, v699) = (v721, v722, v723, v724, v725);
																											break 'b233;
																										}
																									} else {
																										(v695, v696, v697, v698, v699) = (v688, v689, v690, v691, v692);
																										break 'b233;
																									}
																								} else {
																									(v695, v696, v697, v698, v699) = (v688, v689, v690, v691, v692);
																									break 'b233;
																								}
																							}
																							v700 = bic_r(v660, v608);
																							v701 = any(&v700);
																							if v701 {
																								v830 = bsl_r(v700, add_r(v647, splat(1u32 as u32)), v647);
																								(v646, v647, v648, v649, v650, v651, v652, v653, v654) = (v700, v830, v671, v679, v695, v696, v697, v698, v699);
																								continue 'l218;
																							} else {
																								break 'b225;
																							}
																						}
																					} else {
																						break 'b225;
																					}
																				} else {
																					break 'b225;
																				}
																			}
																			if v610 {
																				(((v251.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v426)[last(&v609)] as u32));
																				v270 = v608;
																				break 'b35;
																			} else {
																				v270 = v608;
																				break 'b35;
																			}
																		}
																	}
																} else {
																	v270 = v608;
																	break 'b35;
																}
															} else {
																v270 = v598;
																break 'b35;
															}
														} else {
															v270 = v246;
															break 'b35;
														}
													}
												}
											} else {
												v270 = v246;
												break 'b35;
											}
										}
									} else {
										v270 = v246;
										break 'b35;
									}
								}
							} else {
								v270 = v246;
								break 'b35;
							}
						}
						v271 = bic_r(v247, v270);
						v272 = any(&v271);
						if v272 {
							'b50: {
								if v272 {
									(v839, v840, v841) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l49: loop {
										(v847, v848, v849) = (v271, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v850 = any(&v847);
												if v850 {
													v861 = clt_r(v848, splat(v176 as u32));
													v862 = and_r(v847, v861);
													v863 = any(&v862);
													if v863 {
														'b84: {
															v866 = i8ba4f0e733401a90(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v862, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v848, v172, v174);
															v867 = cne_r(v866, splat(4294967295u32 as u32));
															v868 = v867;
															v869 = and_r(v862, v868);
															v870 = any(&v869);
															if v870 {
																v873 = id3cfc516739d658c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v869, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v848, v172);
																v875 = bsl_r(v869, ceq_r(v873, splat(v839 as u32)), v867);
																v878 = v875;
																break 'b84;
															} else {
																v878 = v867;
																break 'b84;
															}
														}
														'b108: {
															v879 = v878;
															v880 = and_r(v862, v879);
															v881 = any(&v880);
															if v881 {
																v883 = (words1(v866)[first(&v880) & 7] as u32);
																v884 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v880, v171, v883);
																v886 = bsl_r(v880, add_r(v849, splat(v884 as u32)), v849);
																v889 = v886;
																break 'b108;
															} else {
																v889 = v849;
																break 'b108;
															}
														}
														v890 = bic_r(v862, v270);
														v891 = any(&v890);
														if v891 {
															v894 = bsl_r(v890, add_r(v848, splat(1u32 as u32)), v848);
															(v847, v848, v849) = (v890, v894, v889);
															continue 'l53;
														} else {
															v852 = v889;
															break 'b68;
														}
													} else {
														v852 = v849;
														break 'b68;
													}
												} else {
													v852 = v849;
													break 'b68;
												}
											}
											'b86: {
												v854 = ceq_r(v852, splat(0u32 as u32));
												v855 = and_r(v271, v854);
												v856 = bic_r(v271, v855);
												v857 = bic_r(v856, v270);
												v858 = any(&v857);
												if v858 {
													v901 = (((v101.wrapping_add((((5u32.wrapping_add(v839) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v902 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v857, v87, v901);
													v903 = (words1(v852)[first(&v857) & 7] as u32);
													v904 = icc74b26d66625ff0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v857, splat64(v902 as u64), v903);
													v906 = ceq_r(v904, splat(4294967295u32 as u32));
													v907 = and_r(v857, v906);
													v908 = bic_r(v857, v906);
													v910 = bsl_r(v908, v904, bsl_r(v907, splat(268435455u32 as u32), v840));
													(v916, v917, v918, v919) = (v857, splat(0u32 as u32), v910, v841);
													'l85: loop {
														v920 = any(&v916);
														if v920 {
															v923 = clt_r(v917, splat(v176 as u32));
															v924 = and_r(v916, v923);
															v925 = any(&v924);
															if v925 {
																'b132: {
																	v928 = i8ba4f0e733401a90(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v924, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v917, v172, v174);
																	v929 = ceq_r(v928, splat(4294967295u32 as u32));
																	v930 = v929;
																	v931 = bic_r(v924, v930);
																	v932 = any(&v931);
																	if v932 {
																		v935 = id3cfc516739d658c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v931, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v917, v172);
																		v937 = bsl_r(v931, cne_r(v935, splat(v839 as u32)), v929);
																		v940 = v937;
																		break 'b132;
																	} else {
																		v940 = v929;
																		break 'b132;
																	}
																}
																'b148: {
																	v941 = v940;
																	v942 = bic_r(v924, v941);
																	v943 = any(&v942);
																	if v943 {
																		v945 = (words1(v928)[first(&v942) & 7] as u32);
																		v946 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v942, v171, v945);
																		v948 = bsl_r(v942, splat(if ((v946 == 0u32)) { u32::MAX } else { 0 }), v940);
																		v951 = v948;
																		break 'b148;
																	} else {
																		v951 = v940;
																		break 'b148;
																	}
																}
																'b168: {
																	v952 = v951;
																	v953 = and_r(v924, v952);
																	v954 = bic_r(v924, v953);
																	v955 = bic_r(v954, v270);
																	v956 = any(&v955);
																	if v956 {
																		v961 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v928), splat(3u32 as u32))));
																		{ let i = words1(v961); stj_u32(v955, v918, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v966 = cne_r(v918, splat(268435455u32 as u32));
																		v967 = and_r(v955, v966);
																		v968 = any(&v967);
																		if v968 {
																			v976 = (words1(v928)[first(&v967) & 7] as u32);
																			v977 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v171, v976);
																			v979 = bsl_r(v967, add_r(v918, splat(v977 as u32)), v918);
																			v980 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v171, v976);
																			v983 = bsl_w(v967, add64(v919, splat64(((v980 as u64)) as u64)), v919);
																			(v971, v972) = (v979, v983);
																			break 'b168;
																		} else {
																			(v971, v972) = (v918, v919);
																			break 'b168;
																		}
																	} else {
																		(v971, v972) = (v918, v919);
																		break 'b168;
																	}
																}
																v973 = bic_r(v924, v270);
																v974 = any(&v973);
																if v974 {
																	v987 = bsl_r(v973, add_r(v917, splat(1u32 as u32)), v917);
																	(v916, v917, v918, v919) = (v973, v987, v971, v972);
																	continue 'l85;
																} else {
																	(v913, v914) = (v910, v972);
																	break 'b86;
																}
															} else {
																(v913, v914) = (v910, v919);
																break 'b86;
															}
														} else {
															(v913, v914) = (v910, v919);
															break 'b86;
														}
													}
												} else {
													(v913, v914) = (v840, v841);
													break 'b86;
												}
											}
											if v272 {
												v990 = v839.wrapping_add(1u32);
												if v272 {
													if ((v990 < 8u32)) {
														(v839, v840, v841) = (v990, v913, v914);
														continue 'l49;
													} else {
														v843 = v914;
														break 'b50;
													}
												} else {
													v843 = v914;
													break 'b50;
												}
											} else {
												v843 = v914;
												break 'b50;
											}
										}
									}
								} else {
									v843 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v272 {
								(v1000, v1001, v1002, v1003, v1004) = (v271, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
								'l62: loop {
									'b81: {
										v1005 = any(&v1000);
										if v1005 {
											v1010 = clt_r(v1001, splat(v176 as u32));
											v1011 = and_r(v1000, v1010);
											v1012 = any(&v1011);
											if v1012 {
												'b101: {
													v1015 = (words1(v1001)[first(&v1011) & 7] as u32);
													v1016 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v156, v165, v168, v1015, v172, v174);
													v1017 = (v1016 == 4294967295u32);
													if v1017 {
														v1025 = splat(if v1017 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v1021 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v156, v165, v168, v1015, v172);
														v1023 = bsl_r(v1011, ceq_r(v1021, R([vdupq_n_u32(0); 1])), splat(if v1017 { u32::MAX } else { 0 }));
														v1025 = v1023;
														break 'b101;
													}
												}
												'b126: {
													v1026 = v1025;
													v1027 = and_r(v1011, v1026);
													v1028 = bic_r(v1011, v1027);
													v1029 = bic_r(v1028, v270);
													v1030 = any(&v1029);
													if v1030 {
														v1033 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1034 = bsl_r(v1029, splat(v1033 as u32), v1002);
														v1039 = bsl_r(v1029, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1034, v1001), splat(3u32 as u32)))), v1003);
														v1041 = add64(splat64(v168 as u64), cat_w(v1039, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1039); stj_u32(v1029, orr_r(splat(1610612736u32 as u32), v1004), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1045 = bsl_r(v1029, add_r(v1004, splat(1u32 as u32)), v1004);
														(v1048, v1049, v1050) = (v1034, v1039, v1045);
														break 'b126;
													} else {
														(v1048, v1049, v1050) = (v1002, v1003, v1004);
														break 'b126;
													}
												}
												v1051 = bic_r(v1011, v270);
												v1052 = any(&v1051);
												if v1052 {
													v1055 = bsl_r(v1051, add_r(v1001, splat(1u32 as u32)), v1001);
													(v1000, v1001, v1002, v1003, v1004) = (v1051, v1055, v1048, v1049, v1050);
													continue 'l62;
												} else {
													v1007 = v1050;
													break 'b81;
												}
											} else {
												v1007 = v1004;
												break 'b81;
											}
										} else {
											v1007 = v1004;
											break 'b81;
										}
									}
									if v272 {
										'b116: {
											(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1007)[last(&v271)] as u32));
											if v272 {
												(v1062, v1063, v1064, v1065, v1066) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v843);
												'l115: loop {
													(v1072, v1073, v1074) = (v271, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1075 = any(&v1072);
															if v1075 {
																v1086 = clt_r(v1073, splat(v176 as u32));
																v1087 = and_r(v1072, v1086);
																v1088 = any(&v1087);
																if v1088 {
																	'b159: {
																		v1091 = (words1(v1073)[first(&v1087) & 7] as u32);
																		v1092 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1087, v156, v165, v168, v1091, v172, v174);
																		v1093 = (v1092 == v1062);
																		if v1093 {
																			v1096 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1087, v156, v165, v168, v1091, v172);
																			v1098 = bsl_r(v1087, ceq_r(v1096, R([vdupq_n_u32(0); 1])), splat(if v1093 { u32::MAX } else { 0 }));
																			v1101 = v1098;
																			break 'b159;
																		} else {
																			v1101 = splat(if v1093 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1102 = v1101;
																	v1103 = and_r(v1087, v1102);
																	v1105 = bsl_r(v1103, add_r(v1074, splat(1u32 as u32)), v1074);
																	v1106 = bic_r(v1087, v270);
																	v1107 = any(&v1106);
																	if v1107 {
																		v1110 = bsl_r(v1106, add_r(v1073, splat(1u32 as u32)), v1073);
																		(v1072, v1073, v1074) = (v1106, v1110, v1105);
																		continue 'l127;
																	} else {
																		v1077 = v1105;
																		break 'b144;
																	}
																} else {
																	v1077 = v1074;
																	break 'b144;
																}
															} else {
																v1077 = v1074;
																break 'b144;
															}
														}
														'b161: {
															v1079 = ceq_r(v1077, splat(0u32 as u32));
															v1080 = and_r(v271, v1079);
															v1081 = bic_r(v271, v1080);
															v1082 = bic_r(v1081, v270);
															v1083 = any(&v1082);
															if v1083 {
																v1117 = (((v101.wrapping_add((((5u32.wrapping_add(v1062) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1082, v87, v1117);
																v1119 = (words1(v1077)[first(&v1082) & 7] as u32);
																v1120 = icc74b26d66625ff0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1082, splat64(v1118 as u64), v1119);
																v1122 = ceq_r(v1120, splat(4294967295u32 as u32));
																v1123 = and_r(v1082, v1122);
																v1124 = bic_r(v1082, v1122);
																v1126 = bsl_r(v1124, v1120, bsl_r(v1123, splat(268435455u32 as u32), v1063));
																(v1134, v1135, v1136, v1137, v1138, v1139) = (v1082, splat(0u32 as u32), v1064, v1065, v1126, v1066);
																'l160: loop {
																	v1140 = any(&v1134);
																	if v1140 {
																		v1143 = clt_r(v1135, splat(v176 as u32));
																		v1144 = and_r(v1134, v1143);
																		v1145 = any(&v1144);
																		if v1145 {
																			'b201: {
																				v1148 = (words1(v1135)[first(&v1144) & 7] as u32);
																				v1149 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1144, v156, v165, v168, v1148, v172, v174);
																				v1150 = (v1149 != v1062);
																				if v1150 {
																					v1157 = splat(if v1150 { u32::MAX } else { 0 });
																					break 'b201;
																				} else {
																					v1154 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1144, v156, v165, v168, v1148, v172);
																					v1155 = bsl_r(v1144, v1154, splat(if v1150 { u32::MAX } else { 0 }));
																					v1157 = v1155;
																					break 'b201;
																				}
																			}
																			'b212: {
																				v1158 = v1157;
																				v1159 = and_r(v1144, v1158);
																				v1160 = bic_r(v1144, v1159);
																				v1161 = bic_r(v1160, v270);
																				v1162 = any(&v1161);
																				if v1162 {
																					v1165 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1166 = bsl_r(v1161, splat(v1165 as u32), v1136);
																					v1171 = bsl_r(v1161, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1166, v1135), splat(3u32 as u32)))), v1137);
																					v1173 = add64(splat64(v168 as u64), cat_w(v1171, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1171); stj_u32(v1161, orr_r(splat(1610612736u32 as u32), v1138), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1177 = cne_r(v1138, splat(268435455u32 as u32));
																					v1178 = and_r(v1161, v1177);
																					v1180 = bsl_r(v1178, add_r(v1138, splat(1u32 as u32)), v1138);
																					v1182 = bsl_w(v1178, add64(v1139, splat64(1u64 as u64)), v1139);
																					(v1185, v1186, v1187, v1188) = (v1166, v1171, v1180, v1182);
																					break 'b212;
																				} else {
																					(v1185, v1186, v1187, v1188) = (v1136, v1137, v1138, v1139);
																					break 'b212;
																				}
																			}
																			v1189 = bic_r(v1144, v270);
																			v1190 = any(&v1189);
																			if v1190 {
																				v1193 = bsl_r(v1189, add_r(v1135, splat(1u32 as u32)), v1135);
																				(v1134, v1135, v1136, v1137, v1138, v1139) = (v1189, v1193, v1185, v1186, v1187, v1188);
																				continue 'l160;
																			} else {
																				(v1129, v1130, v1131, v1132) = (v1126, v1185, v1186, v1188);
																				break 'b161;
																			}
																		} else {
																			(v1129, v1130, v1131, v1132) = (v1126, v1136, v1137, v1139);
																			break 'b161;
																		}
																	} else {
																		(v1129, v1130, v1131, v1132) = (v1126, v1136, v1137, v1139);
																		break 'b161;
																	}
																}
															} else {
																(v1129, v1130, v1131, v1132) = (v1063, v1064, v1065, v1066);
																break 'b161;
															}
														}
														if v272 {
															v1196 = v1062.wrapping_add(1u32);
															if v272 {
																if ((v1196 < 8u32)) {
																	(v1062, v1063, v1064, v1065, v1066) = (v1196, v1129, v1130, v1131, v1132);
																	continue 'l115;
																} else {
																	v1068 = v1132;
																	break 'b116;
																}
															} else {
																v1068 = v1132;
																break 'b116;
															}
														} else {
															v1068 = v1132;
															break 'b116;
														}
													}
												}
											} else {
												v1068 = v843;
												break 'b116;
											}
										}
										if v272 {
											v1204 = v251.wrapping_add(344u64);
											v1205 = (((v1204 as u64)) as *const u64).read_unaligned();
											(((v1204 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1205 as u64), v1068))[last(&v271)] as u64));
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
		} else {
			return ;
		}
	}
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if64b0cb3d1b21c6f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v189: R<1>;
	let mut v194: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v211: u64;
	let mut v212: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v247: R<1>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v299: bool;
	let mut v262: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v326: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v276: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v335: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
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
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = i88bfc9619ca7e0e3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = clt_r(v137, splat(v133 as u32));
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								v156 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v137));
								v157 = add_r(v156, splat(4u32 as u32));
								v160 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v157), 1);
								v161 = add_r(v156, splat(8u32 as u32));
								v164 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v161), 1);
								v166 = bsl_r(v151, add_r(v138, v160), v138);
								v169 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v156), 1);
								v172 = bsl_r(v151, add_r(v139, mul_r(v160, v169)), v139);
								v173 = cgt_r(v160, splat(0u32 as u32));
								v174 = and_r(v164, splat(65535u32 as u32));
								v177 = and_r(v173, cgt_r(v174, v140));
								v178 = and_r(v151, v177);
								v179 = bsl_r(v178, v174, v140);
								v183 = bsl_r(v151, add_r(v141, mul_r(v160, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v141);
								v184 = bic_r(v151, v125);
								v185 = any(&v184);
								if v185 {
									v189 = bsl_r(v184, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137, v138, v139, v140, v141) = (v184, v189, v166, v172, v179, v183);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v183, v166, v172, v179);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v192, v193) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b26: {
							v194 = any(&v192);
							if v194 {
								v222 = clt_r(v193, mul_r(splat(2u32 as u32), v144));
								v223 = and_r(v192, v222);
								v224 = any(&v223);
								if v224 {
									v228 = bsl_r(v223, mul_r(v193, splat(2u32 as u32)), v193);
									v229 = bic_r(v223, v125);
									(v192, v193) = (v229, v228);
									continue 'l21;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v198 = 1200u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v199 = (!7u32);
						v200 = (v198 & v199);
						v202 = add_r(splat(v200 as u32), mul_r(splat(8u32 as u32), v193));
						v203 = mul_r(splat(4u32 as u32), v145);
						v204 = add_r(v202, v203);
						v207 = and_r(add_r(add_r(v204, v203), splat(7u32 as u32)), splat(v199 as u32));
						v209 = add_r(v207, mul_r(splat(4u32 as u32), v146));
						v211 = (l64(cat_w(v209, R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
						v212 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 10u32, v211);
						v214 = splat(if ((!v212)) { u32::MAX } else { 0 });
						v215 = and_r(v126, v214);
						v216 = orr_r(v125, v215);
						v217 = bic_r(v126, v216);
						v218 = any(&v217);
						if v218 {
							(v234, v235, v236, v237) = (v217, splat(0u32 as u32), splat(0u32 as u32), v207);
							'l29: loop {
								'b34: {
									v238 = any(&v234);
									if v238 {
										v241 = clt_r(v235, splat(v133 as u32));
										v242 = and_r(v234, v241);
										v243 = any(&v242);
										if v243 {
											v247 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v235));
											v249 = add64(splat64(v132 as u64), cat_w(v247, R([vdupq_n_u32(0); 1])));
											v250 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v242, v247), 1);
											v251 = add_r(v247, splat(4u32 as u32));
											v254 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v242, v251), 1);
											{ let i = words1(v247); stj_u32(v242, v236, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(v258, v259, v260, v261) = (v242, splat(0u32 as u32), v236, v237);
											'l35: loop {
												'b45: {
													v262 = any(&v258);
													if v262 {
														v270 = clt_r(v259, v254);
														v271 = and_r(v258, v270);
														v272 = any(&v271);
														if v272 {
															v276 = add_r(v202, mul_r(splat(4u32 as u32), v260));
															{ let i = words1(v276); stj_u32(v271, v261, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v281 = bsl_r(v271, add_r(v260, splat(1u32 as u32)), v260);
															v284 = bsl_r(v271, add_r(v261, mul_r(splat(4u32 as u32), v250)), v261);
															v285 = bic_r(v271, v216);
															v286 = any(&v285);
															if v286 {
																v290 = bsl_r(v285, add_r(v259, splat(1u32 as u32)), v259);
																(v258, v259, v260, v261) = (v285, v290, v281, v284);
																continue 'l35;
															} else {
																(v264, v265) = (v281, v284);
																break 'b45;
															}
														} else {
															(v264, v265) = (v260, v261);
															break 'b45;
														}
													} else {
														(v264, v265) = (v260, v261);
														break 'b45;
													}
												}
												v266 = bic_r(v242, v216);
												v267 = any(&v266);
												if v267 {
													v294 = bsl_r(v266, add_r(v235, splat(1u32 as u32)), v235);
													(v234, v235, v236, v237) = (v266, v294, v264, v265);
													continue 'l29;
												} else {
													(v297, v298) = (v217, splat(0u32 as u32));
													break 'b34;
												}
											}
										} else {
											(v297, v298) = (v217, splat(0u32 as u32));
											break 'b34;
										}
									} else {
										(v297, v298) = (v217, splat(0u32 as u32));
										break 'b34;
									}
								}
								'l34: loop {
									'b42: {
										v299 = any(&v297);
										if v299 {
											v320 = clt_r(v298, mul_r(splat(2u32 as u32), v193));
											v321 = and_r(v297, v320);
											v322 = any(&v321);
											if v322 {
												v326 = add_r(splat(v200 as u32), mul_r(splat(4u32 as u32), v298));
												{ let i = words1(v326); stj_u32(v321, splat(0u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v330 = bic_r(v321, v216);
												v331 = any(&v330);
												if v331 {
													v335 = bsl_r(v330, add_r(v298, splat(1u32 as u32)), v298);
													(v297, v298) = (v330, v335);
													continue 'l34;
												} else {
													break 'b42;
												}
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									}
									(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
									(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v217)] as u32));
									(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v217)] as u32));
									(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v193)[last(&v217)] as u32));
									(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v200);
									(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v202)[last(&v217)] as u32));
									(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v217)] as u32));
									(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v217)] as u32));
									return ;
								}
							}
						} else {
							return ;
						}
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

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if663eaabe2e1f398(cx: Cx) {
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
	i32c6d3f63e6c2fb7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if696ee4be557e6a1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i473bcbace9c9f4c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ia80a560933951d34(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = ia80a560933951d34(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, splat64(v28 as u64), a1);
			v31 = i94465439238c568a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i94465439238c568a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `enc_pick`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6a7c75fd769bf65(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v7: R<1>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: bool;
	let mut v157: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: i64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: i64;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v199: u64;
	v4 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = (cx.fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v14 as u64) as *mut u8, 248);
	v16 = (cx.fp as u64).wrapping_add(88);
	v17 = ((((v16 as u64)) as *const u8).read_unaligned() != 0);
	if v17 {
		v19 = v14.wrapping_add(96u64);
		v20 = (cx.fp as u64).wrapping_add(12800);
		core::ptr::copy((v19 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v23 = (cx.fp as u64).wrapping_add(7936);
			v24 = (cx.fp as u64).wrapping_add(84);
			v25 = (((v24 as u64)) as *const u32).read_unaligned();
			v26 = (((v14 as u64)) as *const i64).read_unaligned();
			v27 = (cx.fp as u64).wrapping_add(15360);
			(((v27 as u64)) as *mut u32).write_unaligned(0u32);
			v29 = (cx.fp as u64).wrapping_add(15364);
			(((v29 as u64)) as *mut u32).write_unaligned(0u32);
			v31 = (cx.fp as u64).wrapping_add(15368);
			(((v31 as u64)) as *mut u32).write_unaligned(0u32);
			v33 = (cx.fp as u64).wrapping_add(15372);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			v35 = (cx.fp as u64).wrapping_add(15376);
			(((v35 as u64)) as *mut u32).write_unaligned(v25);
			v37 = (cx.fp as u64).wrapping_add(15384);
			(((v37 as u64)) as *mut i64).write_unaligned(v26);
			v39 = (cx.fp as u64).wrapping_add(15392);
			(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v41 = (cx.fp as u64).wrapping_add(15400);
			(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v43 = (cx.fp as u64).wrapping_add(15408);
			(((v43 as u64)) as *mut u64).write_unaligned(1u64);
			v45 = (cx.fp as u64).wrapping_add(15416);
			(((v45 as u64)) as *mut u64).write_unaligned(0u64);
			v47 = (cx.fp as u64).wrapping_add(17408);
			core::ptr::copy((v27 as u64) as *const u8, (v47 as u64) as *mut u8, 64);
			v49 = (cx.fp as u64).wrapping_add(9984);
			core::ptr::copy((v47 as u64) as *const u8, (v49 as u64) as *mut u8, 64);
			core::ptr::copy((v49 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
			v52 = (cx.fp as u64).wrapping_add(200);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64).wrapping_add(208);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v56 = v53.wrapping_add(v55);
			v57 = (cx.fp as u64).wrapping_add(216);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			v59 = (cx.fp as u64).wrapping_add(224);
			v60 = (((v59 as u64)) as *const u64).read_unaligned();
			v61 = v58.wrapping_add(v60);
			v62 = (cx.fp as u64).wrapping_add(192);
			v63 = (((v62 as u64)) as *const u64).read_unaligned();
			if ((v56 < v63)) {
				v68 = v56;
				break 'b5;
			} else {
				v68 = v63;
				break 'b5;
			}
		}
		'b8: {
			v69 = (cx.fp as u64).wrapping_add(232);
			v70 = (((v69 as u64)) as *const u64).read_unaligned();
			v72 = splat(if ((v70 < v68)) { u32::MAX } else { 0 });
			v73 = and_r(v4, v72);
			v74 = bic_r(v4, v72);
			v75 = (((base_on(&v73, (v69 as u64)) as u64)) as *const u64).read_unaligned();
			v76 = if any(&v74) { v68 } else { v75 };
			v77 = (cx.fp as u64).wrapping_add(240);
			v78 = (((v77 as u64)) as *const u64).read_unaligned();
			v79 = (v78 == v61);
			if v79 {
				v81 = (((v77 as u64)) as *const u64).read_unaligned();
				v82 = (v81 < v76);
				v85 = v82;
				break 'b8;
			} else {
				v85 = v79;
				break 'b8;
			}
		}
		'b11: {
			v86 = splat(if v85 { u32::MAX } else { 0 });
			v87 = and_r(v4, v86);
			v88 = any(&v87);
			if v88 {
				(((v23 as u64)) as *mut u32).write_unaligned(4u32);
				v91 = (cx.fp as u64).wrapping_add(7940);
				v92 = (cx.fp as u64).wrapping_add(168);
				v93 = (((v92 as u64)) as *const u32).read_unaligned();
				(((v91 as u64)) as *mut u32).write_unaligned(v93);
				v95 = (cx.fp as u64).wrapping_add(7944);
				v96 = (cx.fp as u64).wrapping_add(172);
				v97 = (((v96 as u64)) as *const u32).read_unaligned();
				(((v95 as u64)) as *mut u32).write_unaligned(v97);
				v99 = (cx.fp as u64).wrapping_add(7948);
				v100 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v99 as u64)) as *mut u32).write_unaligned(v100.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
				v105 = (cx.fp as u64).wrapping_add(7984);
				v106 = (((v57 as u64)) as *const u64).read_unaligned();
				(((v105 as u64)) as *mut u64).write_unaligned(v106);
				v108 = (cx.fp as u64).wrapping_add(7992);
				v109 = (((v59 as u64)) as *const u64).read_unaligned();
				(((v108 as u64)) as *mut u64).write_unaligned(v109);
				v111 = (cx.fp as u64).wrapping_add(12800);
				core::ptr::copy((v23 as u64) as *const u8, (v111 as u64) as *mut u8, 64);
				v115 = v87;
				break 'b11;
			} else {
				v115 = v7;
				break 'b11;
			}
		}
		v116 = bic_r(v4, v115);
		v117 = any(&v116);
		if v117 {
			v119 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v119 == v56)) {
				(((v23 as u64)) as *mut u32).write_unaligned(2u32);
				v124 = (cx.fp as u64).wrapping_add(7940);
				v125 = (cx.fp as u64).wrapping_add(160);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				(((v124 as u64)) as *mut u32).write_unaligned(v126);
				v128 = (cx.fp as u64).wrapping_add(7944);
				v129 = (cx.fp as u64).wrapping_add(164);
				v130 = (((v129 as u64)) as *const u32).read_unaligned();
				(((v128 as u64)) as *mut u32).write_unaligned(v130);
				v132 = (cx.fp as u64).wrapping_add(7948);
				v133 = (cx.fp as u64).wrapping_add(80);
				v134 = (((v133 as u64)) as *const u32).read_unaligned();
				(((v132 as u64)) as *mut u32).write_unaligned(v134);
				v136 = (cx.fp as u64).wrapping_add(7984);
				v137 = (((v52 as u64)) as *const u64).read_unaligned();
				(((v136 as u64)) as *mut u64).write_unaligned(v137);
				v139 = (cx.fp as u64).wrapping_add(7992);
				v140 = (((v54 as u64)) as *const u64).read_unaligned();
				(((v139 as u64)) as *mut u64).write_unaligned(v140);
				v142 = (cx.fp as u64).wrapping_add(12800);
				core::ptr::copy((v23 as u64) as *const u8, (v142 as u64) as *mut u8, 64);
				return ;
			} else {
				if v117 {
					'b20: {
						v146 = (((v77 as u64)) as *const u64).read_unaligned();
						v147 = (((v69 as u64)) as *const u64).read_unaligned();
						v148 = (v146 == v147);
						if v148 {
							v151 = (((v69 as u64)) as *const u64).read_unaligned();
							v152 = (((v62 as u64)) as *const u64).read_unaligned();
							v154 = if any(&v116) { ((v151 < v152)) } else { v148 };
							v157 = v154;
							break 'b20;
						} else {
							v157 = v148;
							break 'b20;
						}
					}
					'b23: {
						v158 = splat(if v157 { u32::MAX } else { 0 });
						v159 = and_r(v116, v158);
						v160 = any(&v159);
						if v160 {
							(((v23 as u64)) as *mut u32).write_unaligned(3u32);
							v163 = (cx.fp as u64).wrapping_add(7940);
							v164 = (cx.fp as u64).wrapping_add(176);
							v165 = (((v164 as u64)) as *const u32).read_unaligned();
							(((v163 as u64)) as *mut u32).write_unaligned(v165);
							v167 = (cx.fp as u64).wrapping_add(7960);
							v168 = (cx.fp as u64).wrapping_add(24);
							v169 = (((v168 as u64)) as *const i64).read_unaligned();
							(((v167 as u64)) as *mut i64).write_unaligned(v169);
							v171 = (cx.fp as u64).wrapping_add(7968);
							v172 = (cx.fp as u64).wrapping_add(32);
							v173 = (((v172 as u64)) as *const i64).read_unaligned();
							(((v171 as u64)) as *mut i64).write_unaligned(v173);
							v175 = (cx.fp as u64).wrapping_add(7976);
							v176 = (cx.fp as u64).wrapping_add(184);
							v177 = (((v176 as u64)) as *const i64).read_unaligned();
							(((v175 as u64)) as *mut i64).write_unaligned(v177);
							v179 = (cx.fp as u64).wrapping_add(7984);
							v180 = (((v69 as u64)) as *const u64).read_unaligned();
							(((v179 as u64)) as *mut u64).write_unaligned(v180);
							v182 = (cx.fp as u64).wrapping_add(12800);
							core::ptr::copy((v23 as u64) as *const u8, (v182 as u64) as *mut u8, 64);
							v184 = orr_r(v115, v159);
							v187 = v184;
							break 'b23;
						} else {
							v187 = v115;
							break 'b23;
						}
					}
					v188 = bic_r(v116, v187);
					v189 = any(&v188);
					if v189 {
						(((v23 as u64)) as *mut u32).write_unaligned(1u32);
						v192 = (cx.fp as u64).wrapping_add(7940);
						v193 = (cx.fp as u64).wrapping_add(160);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						(((v192 as u64)) as *mut u32).write_unaligned(v194);
						v196 = (cx.fp as u64).wrapping_add(7984);
						v197 = (((v62 as u64)) as *const u64).read_unaligned();
						(((v196 as u64)) as *mut u64).write_unaligned(v197);
						v199 = (cx.fp as u64).wrapping_add(12800);
						core::ptr::copy((v23 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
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
	}
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6b9d06247bf2689(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	'b3: {
		v2 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v11 = fla((cx.fp as u64).wrapping_add(14080), 208);
		ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v13 = fla((cx.fp as u64).wrapping_add(58880), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(58880), &v2, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
		v16 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v22 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(42496), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(42496), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(39424), 64);
		cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v2, 64);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
		v33 = lda_u32(add64(v31, splat64(8u64 as u64)), v2);
		v35 = cne_r(v33, splat(0u32 as u32));
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v39 = fla((cx.fp as u64).wrapping_add(39424), 208);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(7424), &v36, 208);
			v41 = fla((cx.fp as u64).wrapping_add(39608), 208);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(39608)) as *const u8, iota(0), 208);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v36);
			v45 = add_r(v44, splat(8u32 as u32));
			v46 = fla((cx.fp as u64).wrapping_add(25088), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v10);
			v48 = fla((cx.fp as u64).wrapping_add(54784), 216);
			cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(54784), &v36, 216);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 216);
			v51 = fla((cx.fp as u64).wrapping_add(32000), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v10);
			cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(54784), &v36, 216);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v56 = add_r(v50, v55);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v36, 64);
			v58 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
			v60 = lda_u32(add64(v58, splat64(4u64 as u64)), v36);
			v61 = mul_r(v56, v60);
			v63 = cgt_r(v45, v61);
			v64 = bic_r(v36, v63);
			v66 = bsl_r(v36, bsl_r(v64, v61, v45), splat(0u32 as u32));
			v69 = v66;
			break 'b3;
		} else {
			v69 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v69;
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if727016684e71345(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 7] as u32);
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

