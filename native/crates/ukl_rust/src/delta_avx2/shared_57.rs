//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_sketch_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcf2e25c05a8a153(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(56320);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v122 = fla((cx.fp as u64).wrapping_add(27648), 208);
			i7ed4fbee080c084e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v52, v66, v69, true);
			v124 = fla((cx.fp as u64).wrapping_add(58880), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(58880), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(27648).wrapping_add(204u64)) as *const u8, iota(0), 208);
			v129 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v52, v131);
			v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v132, v128);
			v135 = fla((cx.fp as u64).wrapping_add(42496), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(42496), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v52, v138);
			v141 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v52, v141);
			i4866de52cb2010a2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v121, v139, v142, v78, a30, a31, a27, a28, v77);
			return ;
		}
	}
}

/// `state_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd0edf4b498ecf27(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = i5c86cdd4c996905a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i492bb3c01a461f2e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd24c5395aa33571(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v191: R<1>;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v196: R<1>;
	let mut v212: u32;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v216: bool;
	let mut v223: R<1>;
	let mut v234: u64;
	let mut v235: bool;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v220: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v227: u32;
	let mut v247: u32;
	let mut v248: u64;
	let mut v250: u32;
	let mut v251: bool;
	let mut v255: u32;
	let mut v256: bool;
	let mut v259: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v265: bool;
	let mut v274: u32;
	let mut v276: u32;
	let mut v282: u32;
	let mut v283: bool;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v302: bool;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v847: R<1>;
	let mut v848: u32;
	let mut v849: R<1>;
	let mut v850: R<2>;
	let mut v852: R<2>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v304: R<1>;
	let mut v309: u32;
	let mut v310: u64;
	let mut v312: u32;
	let mut v313: bool;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v341: bool;
	let mut v858: R<1>;
	let mut v859: u32;
	let mut v860: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v324: u32;
	let mut v319: u32;
	let mut v321: R<1>;
	let mut v350: u32;
	let mut v351: R<1>;
	let mut v352: u32;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v343: R<1>;
	let mut v861: bool;
	let mut v1011: R<1>;
	let mut v1012: u32;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v359: u32;
	let mut v365: u32;
	let mut v366: R<1>;
	let mut v367: u32;
	let mut v368: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: bool;
	let mut v863: R<1>;
	let mut v1016: bool;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v424: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v864: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: bool;
	let mut v1018: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v429: bool;
	let mut v425: R<1>;
	let mut v885: R<1>;
	let mut v887: R<1>;
	let mut v890: R<1>;
	let mut v912: u32;
	let mut v913: u64;
	let mut v914: u32;
	let mut v915: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v928: R<1>;
	let mut v929: u32;
	let mut v930: R<1>;
	let mut v931: R<2>;
	let mut v924: R<1>;
	let mut v925: R<2>;
	let mut v1028: u32;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: bool;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v932: bool;
	let mut v926: bool;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1033: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: u32;
	let mut v436: u32;
	let mut v438: u32;
	let mut v452: R<1>;
	let mut v453: u32;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v895: u32;
	let mut v896: u32;
	let mut v898: R<1>;
	let mut v901: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: bool;
	let mut v1001: u32;
	let mut v1041: R<1>;
	let mut v1042: bool;
	let mut v1067: R<1>;
	let mut v1068: u32;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<2>;
	let mut v1074: R<2>;
	let mut v406: u32;
	let mut v407: R<1>;
	let mut v408: u32;
	let mut v409: u32;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v460: bool;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v1060: u32;
	let mut v1045: u32;
	let mut v1046: R<1>;
	let mut v1051: R<1>;
	let mut v1053: R<2>;
	let mut v1057: R<1>;
	let mut v1080: R<1>;
	let mut v1081: u32;
	let mut v1082: R<1>;
	let mut v1075: R<1>;
	let mut v1076: bool;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v905: u32;
	let mut v947: R<1>;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v1083: bool;
	let mut v1203: u64;
	let mut v1204: u64;
	let mut v419: u32;
	let mut v474: u32;
	let mut v479: u32;
	let mut v480: R<1>;
	let mut v481: u32;
	let mut v483: u32;
	let mut v488: u32;
	let mut v489: R<1>;
	let mut v490: u32;
	let mut v494: u32;
	let mut v497: R<1>;
	let mut v498: u32;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: bool;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v1085: R<1>;
	let mut v503: bool;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v957: u32;
	let mut v958: u32;
	let mut v960: R<1>;
	let mut v963: R<1>;
	let mut v1100: u32;
	let mut v1086: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: bool;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v595: R<1>;
	let mut v596: u64;
	let mut v599: R<1>;
	let mut v602: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v1104: bool;
	let mut v1112: R<1>;
	let mut v1123: u32;
	let mut v1124: u64;
	let mut v1125: u32;
	let mut v1126: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1132: R<1>;
	let mut v1141: R<1>;
	let mut v1142: u32;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<2>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<2>;
	let mut v518: u32;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v973: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v983: R<1>;
	let mut v984: R<2>;
	let mut v1109: R<1>;
	let mut v1113: R<1>;
	let mut v1114: bool;
	let mut v1147: bool;
	let mut v1139: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v523: bool;
	let mut v585: u32;
	let mut v607: u64;
	let mut v608: bool;
	let mut v988: u32;
	let mut v989: u32;
	let mut v991: R<1>;
	let mut v992: u32;
	let mut v995: R<2>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v1116: u32;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: bool;
	let mut v1195: u32;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v612: R<1>;
	let mut v998: u32;
	let mut v1155: u32;
	let mut v582: u32;
	let mut v541: u32;
	let mut v542: u64;
	let mut v544: u32;
	let mut v545: bool;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: R<1>;
	let mut v620: u32;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<2>;
	let mut v1160: bool;
	let mut v551: u32;
	let mut v552: R<1>;
	let mut v556: R<1>;
	let mut v554: R<1>;
	let mut v621: bool;
	let mut v1168: R<1>;
	let mut v1169: bool;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v1192: u32;
	let mut v1172: u32;
	let mut v1173: R<1>;
	let mut v1178: R<1>;
	let mut v1180: R<2>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1187: R<1>;
	let mut v1189: R<2>;
	let mut v560: bool;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v623: R<1>;
	let mut v626: u32;
	let mut v631: u32;
	let mut v651: R<1>;
	let mut v652: u32;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v648: u32;
	let mut v660: bool;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v568: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v672: u32;
	let mut v677: u32;
	let mut v678: R<1>;
	let mut v679: u32;
	let mut v681: u32;
	let mut v686: u32;
	let mut v687: R<1>;
	let mut v688: u32;
	let mut v692: u32;
	let mut v695: R<1>;
	let mut v696: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v702: bool;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v718: u32;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v723: bool;
	let mut v838: u32;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v835: u32;
	let mut v736: u32;
	let mut v737: u32;
	let mut v738: R<1>;
	let mut v739: u32;
	let mut v740: u32;
	let mut v742: R<1>;
	let mut v747: u32;
	let mut v748: u64;
	let mut v750: u32;
	let mut v751: bool;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v757: u32;
	let mut v758: R<1>;
	let mut v762: R<1>;
	let mut v760: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v775: R<2>;
	let mut v778: R<1>;
	let mut v782: R<1>;
	let mut v786: R<1>;
	let mut v788: R<2>;
	let mut v805: R<1>;
	let mut v806: u32;
	let mut v807: bool;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v823: u32;
	let mut v824: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v809: R<1>;
	let mut v813: R<1>;
	let mut v815: R<1>;
	let mut v832: u32;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = (cx.fp as u64).wrapping_add(24064);
				i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
				v186 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
				core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
				(v191, v192, v193) = (v150, 0u32, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v194 = any(&v191);
						if v194 {
							v207 = splat(if ((v192 < v176)) { u32::MAX } else { 0 });
							v208 = and_r(v191, v207);
							v209 = any(&v208);
							if v209 {
								'b25: {
									v212 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v192, v172, v174);
									if ((v212 != 4294967295u32)) {
										v216 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v192, v172);
										if v216 {
											v220 = bsl_r(v208, add_r(v193, splat(1u32 as u32)), v193);
											v223 = v220;
											break 'b25;
										} else {
											v223 = v193;
											break 'b25;
										}
									} else {
										v223 = v193;
										break 'b25;
									}
								}
								v224 = bic_r(v208, v149);
								v225 = any(&v224);
								if v225 {
									v227 = v192.wrapping_add(1u32);
									(v191, v192, v193) = (v224, v227, v223);
									continue 'l13;
								} else {
									v196 = v223;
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
					'b26: {
						v197 = (((v178 as u64)) as *const u32).read_unaligned();
						v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v234 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 7] as u64);
							v235 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v234);
							v237 = bsl_r(v203, splat(if ((!v235)) { u32::MAX } else { 0 }), v201);
							v240 = v237;
							break 'b26;
						} else {
							v240 = v201;
							break 'b26;
						}
					}
					v241 = v240;
					v242 = and_r(v150, v241);
					v243 = orr_r(v149, v242);
					v244 = bic_r(v150, v243);
					v245 = any(&v244);
					if v245 {
						'b33: {
							v247 = (((v178 as u64)) as *const u32).read_unaligned();
							v248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v244, v87, v247);
							v250 = (((v248.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v251 = (v250 != 0u32);
							if v251 {
								v255 = (((v248.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v256 = (v255 == 0u32);
								v259 = v256;
								break 'b33;
							} else {
								v259 = v251;
								break 'b33;
							}
						}
						'b38: {
							if v259 {
								'b40: {
									if v245 {
										(v267, v268, v269, v270, v271, v272) = (v244, 0u32, splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l39: loop {
											'b49: {
												v274 = v174.wrapping_mul(8u32).wrapping_add(v268);
												v276 = (((base_on(&v267, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v282 = (((base_on(&v267, (v165.wrapping_add(((v276.wrapping_add(128u32.wrapping_mul(v274)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v283 = (v282 != 0u32);
												v284 = bsl_r(v267, splat(if v283 { u32::MAX } else { 0 }), v269);
												v285 = v283;
												if ((!v285)) {
													(v295, v296, v297) = (v270, v271, v272);
													break 'b49;
												} else {
													v302 = any(&v267);
													if v302 {
														v304 = bsl_r(v267, splat(if true { u32::MAX } else { 0 }), v270);
														v309 = (((v101.wrapping_add((((5u32.wrapping_add(v268) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v310 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v267, v87, v309);
														v312 = (((v310.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v313 = (v312 == 810440018u32);
														v314 = bsl_r(v267, splat(if v313 { u32::MAX } else { 0 }), v271);
														v315 = v313;
														if v315 {
															v319 = (((v310.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v321 = bsl_r(v267, add_r(v272, splat(v319 as u32)), v272);
															(v295, v296, v297) = (v304, v314, v321);
															break 'b49;
														} else {
															(v295, v296, v297) = (v304, v314, v272);
															break 'b49;
														}
													} else {
														(v295, v296, v297) = (v270, v271, v272);
														break 'b49;
													}
												}
											}
											v298 = bic_r(v267, v243);
											v299 = any(&v298);
											if v299 {
												v324 = v268.wrapping_add(1u32);
												if v299 {
													if ((v324 < 8u32)) {
														(v267, v268, v269, v270, v271, v272) = (v298, v324, v284, v295, v296, v297);
														continue 'l39;
													} else {
														(v288, v289) = (v297, v295);
														break 'b40;
													}
												} else {
													(v288, v289) = (v297, v295);
													break 'b40;
												}
											} else {
												(v288, v289) = (v297, v295);
												break 'b40;
											}
										}
									} else {
										(v288, v289) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b40;
									}
								}
								v290 = bic_r(v244, v243);
								v291 = any(&v290);
								if v291 {
									(v334, v335, v336, v337, v338, v339, v340) = (v290, 0u32, splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v288);
									'l52: loop {
										'b68: {
											v341 = any(&v334);
											if v341 {
												v350 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v351 = bsl_r(v334, splat(v350 as u32), v336);
												v352 = v350;
												v354 = splat(if ((v335 < v352)) { u32::MAX } else { 0 });
												v355 = and_r(v334, v354);
												v356 = any(&v355);
												if v356 {
													'b83: {
														v359 = 8u32.wrapping_mul(v335);
														v365 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v359.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v366 = bsl_r(v355, splat(v365 as u32), v337);
														v367 = v365;
														v368 = (v367 != 4294967295u32);
														if v368 {
															v373 = bsl_r(v355, splat(if ((v367.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v368 { u32::MAX } else { 0 }));
															v376 = v373;
															break 'b83;
														} else {
															v376 = splat(if v368 { u32::MAX } else { 0 });
															break 'b83;
														}
													}
													'b104: {
														v377 = v376;
														v378 = and_r(v355, v377);
														v379 = any(&v378);
														if v379 {
															v382 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v388 = (((v165.wrapping_add(((v382.wrapping_add(128u32.wrapping_mul(v367)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v389 = (v388 != 0u32);
															v390 = bsl_r(v378, splat(if v389 { u32::MAX } else { 0 }), v338);
															v391 = v389;
															v392 = bsl_r(v378, splat(if v391 { u32::MAX } else { 0 }), v376);
															(v395, v396) = (v392, v390);
															break 'b104;
														} else {
															(v395, v396) = (v376, v338);
															break 'b104;
														}
													}
													'b133: {
														v397 = v395;
														v398 = and_r(v355, v397);
														v399 = any(&v398);
														if v399 {
															v406 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v359.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v407 = bsl_r(v398, splat(v406 as u32), v339);
															v408 = v406;
															v409 = id110e1a5906b0abf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v398, v87, v408);
															v411 = bsl_r(v398, add_r(v340, splat(v409 as u32)), v340);
															(v414, v415) = (v407, v411);
															break 'b133;
														} else {
															(v414, v415) = (v339, v340);
															break 'b133;
														}
													}
													v416 = bic_r(v355, v243);
													v417 = any(&v416);
													if v417 {
														v419 = v335.wrapping_add(1u32);
														(v334, v335, v336, v337, v338, v339, v340) = (v416, v419, v351, v366, v396, v414, v415);
														continue 'l52;
													} else {
														v343 = v415;
														break 'b68;
													}
												} else {
													v343 = v340;
													break 'b68;
												}
											} else {
												v343 = v340;
												break 'b68;
											}
										}
										'b85: {
											v344 = bic_r(v290, v243);
											v345 = v289;
											v346 = and_r(v344, v345);
											v347 = any(&v346);
											if v347 {
												(v427, v428) = (v346, splat(16u32 as u32));
												'l84: loop {
													'b107: {
														v429 = any(&v427);
														if v429 {
															v442 = clt_r(v428, mul_r(splat(2u32 as u32), v343));
															v443 = and_r(v427, v442);
															v444 = any(&v443);
															if v444 {
																v448 = bsl_r(v443, mul_r(v428, splat(2u32 as u32)), v428);
																v449 = bic_r(v443, v243);
																(v427, v428) = (v449, v448);
																continue 'l84;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v431 = bic_r(v346, v243);
													v433 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v428));
													v434 = (words1(v433)[first(&v431) & 7] as u32);
													v436 = v434.wrapping_add(4u32).wrapping_add(160u32);
													v438 = (((base_on(&v431, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v452, v453, v454, v455, v456, v457, v458, v459) = (v431, 0u32, splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v436 as u32));
													'l121: loop {
														'b149: {
															v460 = any(&v452);
															if v460 {
																v468 = splat(if ((v453 < v438)) { u32::MAX } else { 0 });
																v469 = and_r(v452, v468);
																v470 = any(&v469);
																if v470 {
																	v474 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v479 = (((v156.wrapping_add(((v474.wrapping_add(4u32.wrapping_mul(v453)) as u64))) as u64)) as *const u32).read_unaligned();
																	v480 = bsl_r(v469, splat(v479 as u32), v454);
																	v481 = v479;
																	v483 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v488 = (((v156.wrapping_add(((v483.wrapping_add(4u32.wrapping_mul(v481)) as u64))) as u64)) as *const u32).read_unaligned();
																	v489 = bsl_r(v469, splat(v488 as u32), v455);
																	v490 = v488;
																	v494 = (((v156.wrapping_add(((v490.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v497, v498, v499, v500, v501, v502) = (v469, 1u32, v456, v457, v458, v459);
																	'l153: loop {
																		'b172: {
																			v503 = any(&v497);
																			if v503 {
																				v513 = splat(if ((v498 < v494)) { u32::MAX } else { 0 });
																				v514 = and_r(v497, v513);
																				v515 = any(&v514);
																				if v515 {
																					'b196: {
																						v518 = i6be7be692617f40e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v514, v156, v165, v174, v453, v498);
																						if ((v518 == 0u32)) {
																							(v528, v529, v530, v531) = (v499, v500, v501, v502);
																							break 'b196;
																						} else {
																							v523 = i1a524cb08654e7ad(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v514, v156, v165, v174, v453, v498, v518);
																							if ((!v523)) {
																								(v528, v529, v530, v531) = (v499, v500, v501, v502);
																								break 'b196;
																							} else {
																								if v515 {
																									'b223: {
																										v541 = (((v101.wrapping_add((((5u32.wrapping_add(((v518.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v542 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v514, v87, v541);
																										v544 = (((v542.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										v545 = (v544 == 810440018u32);
																										v546 = bsl_r(v514, splat(if v545 { u32::MAX } else { 0 }), v499);
																										v547 = v545;
																										if v547 {
																											v551 = (((v542.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v552 = bsl_r(v514, splat(v551 as u32), v500);
																											v556 = v552;
																											break 'b223;
																										} else {
																											v554 = bsl_r(v514, splat(0u32 as u32), v500);
																											v556 = v554;
																											break 'b223;
																										}
																									}
																									(v558, v559) = (v514, splat(16u32 as u32));
																									'l230: loop {
																										'b241: {
																											v560 = any(&v558);
																											if v560 {
																												v572 = clt_r(v559, mul_r(splat(2u32 as u32), v556));
																												v573 = and_r(v558, v572);
																												v574 = any(&v573);
																												if v574 {
																													v578 = bsl_r(v573, mul_r(v559, splat(2u32 as u32)), v559);
																													v579 = bic_r(v573, v243);
																													(v558, v559) = (v579, v578);
																													continue 'l230;
																												} else {
																													break 'b241;
																												}
																											} else {
																												break 'b241;
																											}
																										}
																										v562 = bic_r(v514, v243);
																										v564 = bsl_r(v562, add_r(v501, splat(1u32 as u32)), v501);
																										v568 = bsl_r(v562, add_r(v502, mul_r(splat(4u32 as u32), add_r(v559, v556))), v502);
																										(v528, v529, v530, v531) = (v546, v556, v564, v568);
																										break 'b196;
																									}
																								} else {
																									(v528, v529, v530, v531) = (v499, v500, v501, v502);
																									break 'b196;
																								}
																							}
																						}
																					}
																					v532 = bic_r(v514, v243);
																					v533 = any(&v532);
																					if v533 {
																						v582 = v498.wrapping_add(1u32);
																						(v497, v498, v499, v500, v501, v502) = (v532, v582, v528, v529, v530, v531);
																						continue 'l153;
																					} else {
																						(v505, v506, v507, v508) = (v528, v529, v530, v531);
																						break 'b172;
																					}
																				} else {
																					(v505, v506, v507, v508) = (v499, v500, v501, v502);
																					break 'b172;
																				}
																			} else {
																				(v505, v506, v507, v508) = (v499, v500, v501, v502);
																				break 'b172;
																			}
																		}
																		v509 = bic_r(v469, v243);
																		v510 = any(&v509);
																		if v510 {
																			v585 = v453.wrapping_add(1u32);
																			(v452, v453, v454, v455, v456, v457, v458, v459) = (v509, v585, v480, v489, v505, v506, v507, v508);
																			continue 'l121;
																		} else {
																			(v462, v463) = (v507, v508);
																			break 'b149;
																		}
																	}
																} else {
																	(v462, v463) = (v458, v459);
																	break 'b149;
																}
															} else {
																(v462, v463) = (v458, v459);
																break 'b149;
															}
														}
														v464 = bic_r(v431, v243);
														v465 = any(&v464);
														if v465 {
															'b173: {
																v589 = cgt_r(v462, splat(8u32 as u32));
																v590 = and_r(v464, v589);
																v591 = any(&v590);
																if v591 {
																	{ let a = [(v248.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v590); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v596 = v112.wrapping_add(360u64);
																	(((v596 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v599 = orr_r(v243, v590);
																	v602 = v599;
																	break 'b173;
																} else {
																	v602 = v243;
																	break 'b173;
																}
															}
															v603 = bic_r(v464, v602);
															v604 = any(&v603);
															if v604 {
																v607 = (l64(cat_w(v463, R([vdupq_n_u32(0); 1])))[first(&v603) & 7] as u64);
																v608 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v603, v112, 15u32, v607);
																if ((!v608)) {
																	v612 = orr_r(v602, v603);
																	v424 = v612;
																	break 'b85;
																} else {
																	if v604 {
																		v615 = (((v181 as u64)) as *const u32).read_unaligned();
																		v616 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v603, v87, v615);
																		(v619, v620) = (v603, 0u32);
																		'l219: loop {
																			'b233: {
																				v621 = any(&v619);
																				if v621 {
																					v634 = clt_r(splat(v620 as u32), v428);
																					v635 = and_r(v619, v634);
																					v636 = any(&v635);
																					if v636 {
																						(((v616.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v620)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						v644 = bic_r(v635, v602);
																						v645 = any(&v644);
																						if v645 {
																							v648 = v620.wrapping_add(1u32);
																							(v619, v620) = (v644, v648);
																							continue 'l219;
																						} else {
																							break 'b233;
																						}
																					} else {
																						break 'b233;
																					}
																				} else {
																					break 'b233;
																				}
																			}
																			v623 = bic_r(v603, v602);
																			if any(&v623) { (((v616.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v428)[last(&v623)] as u32)); }
																			v626 = (words1(v433)[first(&v623) & 7] as u32);
																			if any(&v623) { (((v616.wrapping_add(((v626 as u64))) as u64)) as *mut u32).write_unaligned((words1(v462)[last(&v623)] as u32)); }
																			v631 = v626.wrapping_add(4u32).wrapping_add(160u32);
																			(v651, v652, v653, v654, v655, v656, v657, v658, v659) = (v623, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v631 as u32));
																			'l238: loop {
																				'b246: {
																					v660 = any(&v651);
																					if v660 {
																						v666 = splat(if ((v652 < v438)) { u32::MAX } else { 0 });
																						v667 = and_r(v651, v666);
																						v668 = any(&v667);
																						if v668 {
																							v672 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																							v677 = (((v156.wrapping_add(((v672.wrapping_add(4u32.wrapping_mul(v652)) as u64))) as u64)) as *const u32).read_unaligned();
																							v678 = bsl_r(v667, splat(v677 as u32), v653);
																							v679 = v677;
																							v681 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v686 = (((v156.wrapping_add(((v681.wrapping_add(4u32.wrapping_mul(v679)) as u64))) as u64)) as *const u32).read_unaligned();
																							v687 = bsl_r(v667, splat(v686 as u32), v654);
																							v688 = v686;
																							v692 = (((v156.wrapping_add(((v688.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v695, v696, v697, v698, v699, v700, v701) = (v667, 1u32, v655, v656, v657, v658, v659);
																							'l247: loop {
																								'b254: {
																									v702 = any(&v695);
																									if v702 {
																										v713 = splat(if ((v696 < v692)) { u32::MAX } else { 0 });
																										v714 = and_r(v695, v713);
																										v715 = any(&v714);
																										if v715 {
																											'b259: {
																												v718 = i6be7be692617f40e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v714, v156, v165, v174, v652, v696);
																												if ((v718 == 0u32)) {
																													(v728, v729, v730, v731, v732) = (v697, v698, v699, v700, v701);
																													break 'b259;
																												} else {
																													v723 = i1a524cb08654e7ad(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v714, v156, v165, v174, v652, v696, v718);
																													if ((!v723)) {
																														(v728, v729, v730, v731, v732) = (v697, v698, v699, v700, v701);
																														break 'b259;
																													} else {
																														if v715 {
																															'b268: {
																																v736 = v718.wrapping_sub(1u32);
																																v737 = (v736 & 255u32);
																																v738 = bsl_r(v714, v433, v697);
																																v739 = (words1(v738)[first(&v714) & 7] as u32);
																																v740 = v739.wrapping_add(4u32);
																																v742 = add_r(splat(v740 as u32), mul_r(splat(20u32 as u32), v698));
																																v747 = (((v101.wrapping_add((((5u32.wrapping_add(v737) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v748 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v714, v87, v747);
																																v750 = (((v748.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																v751 = (v750 == 810440018u32);
																																v752 = bsl_r(v714, splat(if v751 { u32::MAX } else { 0 }), v699);
																																v753 = v751;
																																if v753 {
																																	v757 = (((v748.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v758 = bsl_r(v714, splat(v757 as u32), v700);
																																	v762 = v758;
																																	break 'b268;
																																} else {
																																	v760 = bsl_r(v714, splat(0u32 as u32), v700);
																																	v762 = v760;
																																	break 'b268;
																																}
																															}
																															(v764, v765) = (v714, splat(16u32 as u32));
																															'l269: loop {
																																'b274: {
																																	v766 = any(&v764);
																																	if v766 {
																																		v795 = clt_r(v765, mul_r(splat(2u32 as u32), v762));
																																		v796 = and_r(v764, v795);
																																		v797 = any(&v796);
																																		if v797 {
																																			v801 = bsl_r(v796, mul_r(v765, splat(2u32 as u32)), v765);
																																			v802 = bic_r(v796, v602);
																																			(v764, v765) = (v802, v801);
																																			continue 'l269;
																																		} else {
																																			break 'b274;
																																		}
																																	} else {
																																		break 'b274;
																																	}
																																}
																																v768 = bic_r(v714, v602);
																																v769 = add_r(v742, splat(0u32 as u32));
																																{ let i = words1(v769); stj_u32(v768, splat(v737 as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v773 = add_r(v742, splat(4u32 as u32));
																																v775 = add64(splat64(v616 as u64), cat_w(v773, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v773); stj_u32(v768, splat(v736.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v778 = add_r(v742, splat(8u32 as u32));
																																{ let i = words1(v778); stj_u32(v768, v765, |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v782 = add_r(v742, splat(12u32 as u32));
																																{ let i = words1(v782); stj_u32(v768, v701, |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v786 = add_r(v742, splat(16u32 as u32));
																																v788 = add64(splat64(v616 as u64), cat_w(v786, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v786); stj_u32(v768, add_r(v701, mul_r(splat(4u32 as u32), v765)), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v805, v806) = (v768, 0u32);
																																'l275: loop {
																																	'b280: {
																																		v807 = any(&v805);
																																		if v807 {
																																			v818 = clt_r(splat(v806 as u32), v765);
																																			v819 = and_r(v805, v818);
																																			v820 = any(&v819);
																																			if v820 {
																																				v823 = 4u32.wrapping_mul(v806);
																																				v824 = add_r(v701, splat(v823 as u32));
																																				{ let i = words1(v824); stj_u32(v819, splat(0u32 as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v828 = bic_r(v819, v602);
																																				v829 = any(&v828);
																																				if v829 {
																																					v832 = v806.wrapping_add(1u32);
																																					(v805, v806) = (v828, v832);
																																					continue 'l275;
																																				} else {
																																					break 'b280;
																																				}
																																			} else {
																																				break 'b280;
																																			}
																																		} else {
																																			break 'b280;
																																		}
																																	}
																																	v809 = bic_r(v768, v602);
																																	v813 = bsl_r(v809, add_r(v701, mul_r(splat(4u32 as u32), add_r(v765, v762))), v701);
																																	v815 = bsl_r(v809, add_r(v698, splat(1u32 as u32)), v698);
																																	(v728, v729, v730, v731, v732) = (v738, v815, v752, v762, v813);
																																	break 'b259;
																																}
																															}
																														} else {
																															(v728, v729, v730, v731, v732) = (v697, v698, v699, v700, v701);
																															break 'b259;
																														}
																													}
																												}
																											}
																											v733 = bic_r(v714, v602);
																											v734 = any(&v733);
																											if v734 {
																												v835 = v696.wrapping_add(1u32);
																												(v695, v696, v697, v698, v699, v700, v701) = (v733, v835, v728, v729, v730, v731, v732);
																												continue 'l247;
																											} else {
																												(v704, v705, v706, v707, v708) = (v728, v729, v730, v731, v732);
																												break 'b254;
																											}
																										} else {
																											(v704, v705, v706, v707, v708) = (v697, v698, v699, v700, v701);
																											break 'b254;
																										}
																									} else {
																										(v704, v705, v706, v707, v708) = (v697, v698, v699, v700, v701);
																										break 'b254;
																									}
																								}
																								v709 = bic_r(v667, v602);
																								v710 = any(&v709);
																								if v710 {
																									v838 = v652.wrapping_add(1u32);
																									(v651, v652, v653, v654, v655, v656, v657, v658, v659) = (v709, v838, v678, v687, v704, v705, v706, v707, v708);
																									continue 'l238;
																								} else {
																									break 'b246;
																								}
																							}
																						} else {
																							break 'b246;
																						}
																					} else {
																						break 'b246;
																					}
																				}
																				v662 = bic_r(v623, v602);
																				v663 = any(&v662);
																				if v663 {
																					(((v248.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v428)[last(&v662)] as u32));
																					v424 = v602;
																					break 'b85;
																				} else {
																					v424 = v602;
																					break 'b85;
																				}
																			}
																		}
																	} else {
																		v424 = v602;
																		break 'b85;
																	}
																}
															} else {
																v424 = v602;
																break 'b85;
															}
														} else {
															v424 = v243;
															break 'b85;
														}
													}
												}
											} else {
												v424 = v243;
												break 'b85;
											}
										}
										v425 = bic_r(v344, v424);
										(v263, v264) = (v425, v424);
										break 'b38;
									}
								} else {
									(v263, v264) = (v290, v243);
									break 'b38;
								}
							} else {
								(v263, v264) = (v244, v243);
								break 'b38;
							}
						}
						v265 = any(&v263);
						if v265 {
							'b54: {
								if v265 {
									(v847, v848, v849, v850) = (v263, 0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l53: loop {
										(v858, v859, v860) = (v847, 0u32, splat(0u32 as u32));
										'l61: loop {
											'b80: {
												v861 = any(&v858);
												if v861 {
													v873 = splat(if ((v859 < v176)) { u32::MAX } else { 0 });
													v874 = and_r(v858, v873);
													v875 = any(&v874);
													if v875 {
														'b97: {
															v878 = i46d6dc15e027cbb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v874, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), splat(v859 as u32), v172, v174);
															v879 = cne_r(v878, splat(4294967295u32 as u32));
															v880 = v879;
															v881 = and_r(v874, v880);
															v882 = any(&v881);
															if v882 {
																v885 = ib2545d0a86981a48(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v881, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), splat(v859 as u32), v172);
																v887 = bsl_r(v881, ceq_r(v885, splat(v848 as u32)), v879);
																v890 = v887;
																break 'b97;
															} else {
																v890 = v879;
																break 'b97;
															}
														}
														'b122: {
															v891 = v890;
															v892 = and_r(v874, v891);
															v893 = any(&v892);
															if v893 {
																v895 = (words1(v878)[first(&v892) & 7] as u32);
																v896 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v892, v171, v895);
																v898 = bsl_r(v892, add_r(v860, splat(v896 as u32)), v860);
																v901 = v898;
																break 'b122;
															} else {
																v901 = v860;
																break 'b122;
															}
														}
														v902 = bic_r(v874, v264);
														v903 = any(&v902);
														if v903 {
															v905 = v859.wrapping_add(1u32);
															(v858, v859, v860) = (v902, v905, v901);
															continue 'l61;
														} else {
															v863 = v901;
															break 'b80;
														}
													} else {
														v863 = v860;
														break 'b80;
													}
												} else {
													v863 = v860;
													break 'b80;
												}
											}
											'b99: {
												v864 = bic_r(v847, v264);
												v866 = ceq_r(v863, splat(0u32 as u32));
												v867 = and_r(v864, v866);
												v868 = bic_r(v864, v867);
												v869 = bic_r(v868, v264);
												v870 = any(&v869);
												if v870 {
													v912 = (((v101.wrapping_add((((5u32.wrapping_add(v848) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v913 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v869, v87, v912);
													v914 = (words1(v863)[first(&v869) & 7] as u32);
													v915 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v869, v913, v914);
													v917 = ceq_r(v915, splat(4294967295u32 as u32));
													v918 = and_r(v869, v917);
													v919 = bic_r(v869, v917);
													v921 = bsl_r(v919, v915, bsl_r(v918, splat(268435455u32 as u32), v849));
													(v928, v929, v930, v931) = (v869, 0u32, v921, v850);
													'l98: loop {
														v932 = any(&v928);
														if v932 {
															v935 = splat(if ((v929 < v176)) { u32::MAX } else { 0 });
															v936 = and_r(v928, v935);
															v937 = any(&v936);
															if v937 {
																'b150: {
																	v940 = i46d6dc15e027cbb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v936, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), splat(v929 as u32), v172, v174);
																	v941 = ceq_r(v940, splat(4294967295u32 as u32));
																	v942 = v941;
																	v943 = bic_r(v936, v942);
																	v944 = any(&v943);
																	if v944 {
																		v947 = ib2545d0a86981a48(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v943, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), splat(v929 as u32), v172);
																		v949 = bsl_r(v943, cne_r(v947, splat(v848 as u32)), v941);
																		v952 = v949;
																		break 'b150;
																	} else {
																		v952 = v941;
																		break 'b150;
																	}
																}
																'b165: {
																	v953 = v952;
																	v954 = bic_r(v936, v953);
																	v955 = any(&v954);
																	if v955 {
																		v957 = (words1(v940)[first(&v954) & 7] as u32);
																		v958 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v954, v171, v957);
																		v960 = bsl_r(v954, splat(if ((v958 == 0u32)) { u32::MAX } else { 0 }), v952);
																		v963 = v960;
																		break 'b165;
																	} else {
																		v963 = v952;
																		break 'b165;
																	}
																}
																'b189: {
																	v964 = v963;
																	v965 = and_r(v936, v964);
																	v966 = bic_r(v936, v965);
																	v967 = bic_r(v966, v264);
																	v968 = any(&v967);
																	if v968 {
																		v973 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v940), splat(3u32 as u32))));
																		{ let i = words1(v973); stj_u32(v967, v930, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v978 = cne_r(v930, splat(268435455u32 as u32));
																		v979 = and_r(v967, v978);
																		v980 = any(&v979);
																		if v980 {
																			v988 = (words1(v940)[first(&v979) & 7] as u32);
																			v989 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v979, v171, v988);
																			v991 = bsl_r(v979, add_r(v930, splat(v989 as u32)), v930);
																			v992 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v979, v171, v988);
																			v995 = bsl_w(v979, add64(v931, splat64(((v992 as u64)) as u64)), v931);
																			(v983, v984) = (v991, v995);
																			break 'b189;
																		} else {
																			(v983, v984) = (v930, v931);
																			break 'b189;
																		}
																	} else {
																		(v983, v984) = (v930, v931);
																		break 'b189;
																	}
																}
																v985 = bic_r(v936, v264);
																v986 = any(&v985);
																if v986 {
																	v998 = v929.wrapping_add(1u32);
																	(v928, v929, v930, v931) = (v985, v998, v983, v984);
																	continue 'l98;
																} else {
																	(v924, v925) = (v921, v984);
																	break 'b99;
																}
															} else {
																(v924, v925) = (v921, v931);
																break 'b99;
															}
														} else {
															(v924, v925) = (v921, v931);
															break 'b99;
														}
													}
												} else {
													(v924, v925) = (v849, v850);
													break 'b99;
												}
											}
											v926 = any(&v864);
											if v926 {
												v1001 = v848.wrapping_add(1u32);
												if v926 {
													if ((v1001 < 8u32)) {
														(v847, v848, v849, v850) = (v864, v1001, v924, v925);
														continue 'l53;
													} else {
														v852 = v925;
														break 'b54;
													}
												} else {
													v852 = v925;
													break 'b54;
												}
											} else {
												v852 = v925;
												break 'b54;
											}
										}
									}
								} else {
									v852 = splat64(0u64 as u64);
									break 'b54;
								}
							}
							v853 = bic_r(v263, v264);
							v854 = any(&v853);
							if v854 {
								(v1011, v1012, v1013, v1014, v1015) = (v853, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
								'l71: loop {
									'b92: {
										v1016 = any(&v1011);
										if v1016 {
											v1023 = splat(if ((v1012 < v176)) { u32::MAX } else { 0 });
											v1024 = and_r(v1011, v1023);
											v1025 = any(&v1024);
											if v1025 {
												'b114: {
													v1028 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1024, v156, v165, v168, v1012, v172, v174);
													if ((v1028 == 4294967295u32)) {
														(v1038, v1039, v1040) = (v1013, v1014, v1015);
														break 'b114;
													} else {
														v1033 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1024, v156, v165, v168, v1012, v172);
														if ((!v1033)) {
															(v1038, v1039, v1040) = (v1013, v1014, v1015);
															break 'b114;
														} else {
															if v1025 {
																v1045 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v1046 = bsl_r(v1024, splat(v1045 as u32), v1013);
																v1051 = bsl_r(v1024, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1046, splat(v1012 as u32)), splat(3u32 as u32)))), v1014);
																v1053 = add64(splat64(v168 as u64), cat_w(v1051, R([vdupq_n_u32(0); 1])));
																{ let i = words1(v1051); stj_u32(v1024, orr_r(splat(1610612736u32 as u32), v1015), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v1057 = bsl_r(v1024, add_r(v1015, splat(1u32 as u32)), v1015);
																(v1038, v1039, v1040) = (v1046, v1051, v1057);
																break 'b114;
															} else {
																(v1038, v1039, v1040) = (v1013, v1014, v1015);
																break 'b114;
															}
														}
													}
												}
												v1041 = bic_r(v1024, v264);
												v1042 = any(&v1041);
												if v1042 {
													v1060 = v1012.wrapping_add(1u32);
													(v1011, v1012, v1013, v1014, v1015) = (v1041, v1060, v1038, v1039, v1040);
													continue 'l71;
												} else {
													v1018 = v1040;
													break 'b92;
												}
											} else {
												v1018 = v1015;
												break 'b92;
											}
										} else {
											v1018 = v1015;
											break 'b92;
										}
									}
									v1019 = bic_r(v853, v264);
									v1020 = any(&v1019);
									if v1020 {
										'b132: {
											(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1018)[last(&v1019)] as u32));
											if v1020 {
												(v1067, v1068, v1069, v1070, v1071, v1072) = (v1019, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v852);
												'l131: loop {
													(v1080, v1081, v1082) = (v1067, 0u32, splat(0u32 as u32));
													'l142: loop {
														'b160: {
															v1083 = any(&v1080);
															if v1083 {
																v1095 = splat(if ((v1081 < v176)) { u32::MAX } else { 0 });
																v1096 = and_r(v1080, v1095);
																v1097 = any(&v1096);
																if v1097 {
																	'b178: {
																		v1100 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1081, v172, v174);
																		if ((v1100 == v1068)) {
																			v1104 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1081, v172);
																			if ((!v1104)) {
																				v1109 = bsl_r(v1096, add_r(v1082, splat(1u32 as u32)), v1082);
																				v1112 = v1109;
																				break 'b178;
																			} else {
																				v1112 = v1082;
																				break 'b178;
																			}
																		} else {
																			v1112 = v1082;
																			break 'b178;
																		}
																	}
																	v1113 = bic_r(v1096, v264);
																	v1114 = any(&v1113);
																	if v1114 {
																		v1116 = v1081.wrapping_add(1u32);
																		(v1080, v1081, v1082) = (v1113, v1116, v1112);
																		continue 'l142;
																	} else {
																		v1085 = v1112;
																		break 'b160;
																	}
																} else {
																	v1085 = v1082;
																	break 'b160;
																}
															} else {
																v1085 = v1082;
																break 'b160;
															}
														}
														'b180: {
															v1086 = bic_r(v1067, v264);
															v1088 = ceq_r(v1085, splat(0u32 as u32));
															v1089 = and_r(v1086, v1088);
															v1090 = bic_r(v1086, v1089);
															v1091 = bic_r(v1090, v264);
															v1092 = any(&v1091);
															if v1092 {
																v1123 = (((v101.wrapping_add((((5u32.wrapping_add(v1068) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, v87, v1123);
																v1125 = (words1(v1085)[first(&v1091) & 7] as u32);
																v1126 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, v1124, v1125);
																v1128 = ceq_r(v1126, splat(4294967295u32 as u32));
																v1129 = and_r(v1091, v1128);
																v1130 = bic_r(v1091, v1128);
																v1132 = bsl_r(v1130, v1126, bsl_r(v1129, splat(268435455u32 as u32), v1069));
																(v1141, v1142, v1143, v1144, v1145, v1146) = (v1091, 0u32, v1070, v1071, v1132, v1072);
																'l179: loop {
																	v1147 = any(&v1141);
																	if v1147 {
																		v1150 = splat(if ((v1142 < v176)) { u32::MAX } else { 0 });
																		v1151 = and_r(v1141, v1150);
																		v1152 = any(&v1151);
																		if v1152 {
																			'b220: {
																				v1155 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1151, v156, v165, v168, v1142, v172, v174);
																				if ((v1155 != v1068)) {
																					(v1164, v1165, v1166, v1167) = (v1143, v1144, v1145, v1146);
																					break 'b220;
																				} else {
																					v1160 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1151, v156, v165, v168, v1142, v172);
																					if v1160 {
																						(v1164, v1165, v1166, v1167) = (v1143, v1144, v1145, v1146);
																						break 'b220;
																					} else {
																						if v1152 {
																							v1172 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							v1173 = bsl_r(v1151, splat(v1172 as u32), v1143);
																							v1178 = bsl_r(v1151, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1173, splat(v1142 as u32)), splat(3u32 as u32)))), v1144);
																							v1180 = add64(splat64(v168 as u64), cat_w(v1178, R([vdupq_n_u32(0); 1])));
																							{ let i = words1(v1178); stj_u32(v1151, orr_r(splat(1610612736u32 as u32), v1145), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v1184 = cne_r(v1145, splat(268435455u32 as u32));
																							v1185 = and_r(v1151, v1184);
																							v1187 = bsl_r(v1185, add_r(v1145, splat(1u32 as u32)), v1145);
																							v1189 = bsl_w(v1185, add64(v1146, splat64(1u64 as u64)), v1146);
																							(v1164, v1165, v1166, v1167) = (v1173, v1178, v1187, v1189);
																							break 'b220;
																						} else {
																							(v1164, v1165, v1166, v1167) = (v1143, v1144, v1145, v1146);
																							break 'b220;
																						}
																					}
																				}
																			}
																			v1168 = bic_r(v1151, v264);
																			v1169 = any(&v1168);
																			if v1169 {
																				v1192 = v1142.wrapping_add(1u32);
																				(v1141, v1142, v1143, v1144, v1145, v1146) = (v1168, v1192, v1164, v1165, v1166, v1167);
																				continue 'l179;
																			} else {
																				(v1135, v1136, v1137, v1138) = (v1132, v1164, v1165, v1167);
																				break 'b180;
																			}
																		} else {
																			(v1135, v1136, v1137, v1138) = (v1132, v1143, v1144, v1146);
																			break 'b180;
																		}
																	} else {
																		(v1135, v1136, v1137, v1138) = (v1132, v1143, v1144, v1146);
																		break 'b180;
																	}
																}
															} else {
																(v1135, v1136, v1137, v1138) = (v1069, v1070, v1071, v1072);
																break 'b180;
															}
														}
														v1139 = any(&v1086);
														if v1139 {
															v1195 = v1068.wrapping_add(1u32);
															if v1139 {
																if ((v1195 < 8u32)) {
																	(v1067, v1068, v1069, v1070, v1071, v1072) = (v1086, v1195, v1135, v1136, v1137, v1138);
																	continue 'l131;
																} else {
																	v1074 = v1138;
																	break 'b132;
																}
															} else {
																v1074 = v1138;
																break 'b132;
															}
														} else {
															v1074 = v1138;
															break 'b132;
														}
													}
												}
											} else {
												v1074 = v852;
												break 'b132;
											}
										}
										v1075 = bic_r(v1019, v264);
										v1076 = any(&v1075);
										if v1076 {
											v1203 = v248.wrapping_add(344u64);
											v1204 = (((v1203 as u64)) as *const u64).read_unaligned();
											(((v1203 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1204 as u64), v1074))[last(&v1075)] as u64));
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

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd57abcf92016461(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = icd6ecb6b4d7be6d4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd71d5e8d5dcb26a(cx: Cx) {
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
	i98bac0926a50c16b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `intern_hash_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd9442a78e50a76b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v9: u32;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	v1 = k;
	v6 = (cx.fp as u64).wrapping_add(7424);
	core::ptr::copy((a2 as u64) as *const u8, (v6 as u64) as *mut u8, 32);
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v9);
	v11 = (cx.fp as u64).wrapping_add(7440);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v16 = (((v10.wrapping_add(((v12 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v16;
}

/// `state_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd9b72fb8f983f59(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = ifa5b26647c6ab7fd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i54afd32fcea5a12d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i8ac6d2851d8001fa(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdb118156619a81e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) {
	let mut v7: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v152: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	v7 = k;
	v51 = fla((cx.fp as u64).wrapping_add(17408), 216);
	i4977d39d6a90cef3(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v7, a1);
	v53 = fla((cx.fp as u64).wrapping_add(44544), 216);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(44544), &v7, 216);
	v56 = ld_u32(((cx.fp as u64).wrapping_add(17408).wrapping_add(0u64)) as *const u8, iota(0), 216);
	v58 = ld_u32(((cx.fp as u64).wrapping_add(17408).wrapping_add(8u64)) as *const u8, iota(0), 216);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(17408).wrapping_add(12u64)) as *const u8, iota(0), 216);
	v62 = lda_u32(add64(a1, splat64(204u64 as u64)), v7);
	v64 = mul_r(add_r(v56, v58), a2);
	v65 = (!63u32);
	v67 = ((383u32 & v65)).wrapping_add(4194304u32);
	v70 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v62, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v74 = and_r(add_r(add_r(splat(v67 as u32), mul_r(splat(8u32 as u32), v62)), splat(63u32 as u32)), splat(v65 as u32));
	v79 = and_r(add_r(add_r(v74, mul_r(splat(8u32 as u32), add_r(v70, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v65 as u32));
	v86 = and_r(add_r(add_r(v79, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v65 as u32));
	v90 = and_r(add_r(add_r(v86, mul_r(splat(8u32 as u32), v64)), splat(63u32 as u32)), splat(v65 as u32));
	v91 = mul_r(splat(4u32 as u32), v64);
	v94 = and_r(add_r(add_r(v90, v91), splat(63u32 as u32)), splat(v65 as u32));
	v97 = and_r(add_r(add_r(v94, v91), splat(63u32 as u32)), splat(v65 as u32));
	v98 = add64(a1, splat64(184u64 as u64));
	v99 = lda_u64(v98, v7);
	v101 = lda_u32(add64(v99, splat64(0u64 as u64)), v7);
	v102 = lda_u64(v98, v7);
	v104 = lda_u32(add64(v102, splat64(12u64 as u64)), v7);
	v105 = add_r(a2, splat(128u32 as u32));
	v107 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v105, splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	v108 = R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32(-7))));
	v110 = ceq_r(v104, splat(2u32 as u32));
	v111 = bic_r(v7, v110);
	v115 = bsl_r(v111, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
	v117 = ceq_r(v104, splat(0u32 as u32));
	v118 = bic_r(v7, v117);
	v121 = bsl_r(v118, add_r(v101, mul_r(splat(2u32 as u32), v58)), splat(0u32 as u32));
	v123 = mul_r(mul_r(splat(2u32 as u32), v101), v115);
	v124 = mul_r(splat(4u32 as u32), v101);
	v127 = bsl_r(v111, add_r(v124, mul_r(splat(6u32 as u32), v60)), v123);
	v132 = and_r(add_r(add_r(v97, mul_r(mul_r(splat(384u32 as u32), v121), v107)), splat(63u32 as u32)), splat(v65 as u32));
	v137 = and_r(add_r(add_r(v132, mul_r(mul_r(splat(768u32 as u32), v121), v115)), splat(63u32 as u32)), splat(v65 as u32));
	v142 = and_r(add_r(add_r(v137, mul_r(mul_r(splat(128u32 as u32), v60), v108)), splat(63u32 as u32)), splat(v65 as u32));
	v146 = and_r(add_r(add_r(v142, mul_r(splat(256u32 as u32), v60)), splat(63u32 as u32)), splat(v65 as u32));
	v147 = mul_r(splat(4u32 as u32), v58);
	v152 = and_r(add_r(add_r(v146, mul_r(v147, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v65 as u32));
	v157 = and_r(add_r(add_r(v152, mul_r(mul_r(splat(8u32 as u32), v58), a2)), splat(63u32 as u32)), splat(v65 as u32));
	v158 = add_r(v157, splat(64u32 as u32));
	v162 = and_r(add_r(add_r(v158, mul_r(splat(32u32 as u32), v127)), splat(63u32 as u32)), splat(v65 as u32));
	v163 = fla((cx.fp as u64).wrapping_add(25600), 104);
	{ let i = words1(iota(0)); stj_u64(v7, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, splat(v67 as u32), |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v74, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v79, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v86, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v90, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v94, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v162, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v97, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v132, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v137, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v142, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v146, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v152, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v157, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, a2, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v101, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(68u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v104, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v60, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(76u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v58, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(80u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v56, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(84u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v107, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(88u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v108, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(92u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v115, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(96u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v121, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(100u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	return ;
}

/// `gone_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdb40453e5d28764(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: R<1>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = i1e2a17e5fcd97834(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = ia9d9361fbef1fd12(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdc36471bb94589e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v16 = 0u32;
		v18 = R([vdupq_n_u32(0); 1]);
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i79f7f6e25fe64d9d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v16 as u32), v18, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = ifa61ce516224475b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v18, splat(v16 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife1f43cf1784de7f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `sk_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife6c623e706fd671(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	v4 = k;
	v14 = lo::<1, 2>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words1(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

/// `k0_free_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifec69eacf7d8a035(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u32;
	let mut v54: bool;
	let mut v57: bool;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v10 = (v9 as u32);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (0u32 < a1);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b6: {
		if v23 {
			v28 = (((a0.wrapping_add(((v10.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 == 8u32);
			v32 = v29;
			break 'b6;
		} else {
			v32 = v23;
			break 'b6;
		}
	}
	'b10: {
		if v32 {
			(v13, v14) = (0u32, v10);
			'l9: loop {
				v15 = v13.wrapping_add(1u32);
				v16 = any(&v1);
				if v16 {
					v39 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v16 {
						'b17: {
							v42 = (v39 != 0u32);
							if v42 {
								v45 = (v15 < a1);
								v48 = v45;
								break 'b17;
							} else {
								v48 = v42;
								break 'b17;
							}
						}
						'b20: {
							if v48 {
								v53 = (((a0.wrapping_add(((v39.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v54 = (v53 == 8u32);
								v57 = v54;
								break 'b20;
							} else {
								v57 = v48;
								break 'b20;
							}
						}
						if v57 {
							(v13, v14) = (v15, v39);
							continue 'l9;
						} else {
							v18 = v15;
							break 'b10;
						}
					} else {
						v18 = v15;
						break 'b10;
					}
				} else {
					v18 = v15;
					break 'b10;
				}
			}
		} else {
			v18 = 0u32;
			break 'b10;
		}
	}
	return v18;
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff045e865c06f23c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

