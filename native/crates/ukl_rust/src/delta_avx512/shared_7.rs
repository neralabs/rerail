//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b53e280a21ae324(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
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
				v156 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = (cx.fp as u64).wrapping_add(24064);
				i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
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
									v212 = i64faa5fd591bdaea(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v192, v172, v174);
									if ((v212 != 4294967295u32)) {
										v216 = i911e358fe74a9725(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v192, v172);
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
						v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v234 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 15] as u64);
							v235 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v234);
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
							v248 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v244, v87, v247);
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
														v310 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v267, v87, v309);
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
															v409 = ib766982a0d7eac6a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v398, v87, v408);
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
													v434 = (words1(v433)[first(&v431) & 15] as u32);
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
																						v518 = i5f92fb1a03181883(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v514, v156, v165, v174, v453, v498);
																						if ((v518 == 0u32)) {
																							(v528, v529, v530, v531) = (v499, v500, v501, v502);
																							break 'b196;
																						} else {
																							v523 = ied78ab592024a3d0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v514, v156, v165, v174, v453, v498, v518);
																							if ((!v523)) {
																								(v528, v529, v530, v531) = (v499, v500, v501, v502);
																								break 'b196;
																							} else {
																								if v515 {
																									'b223: {
																										v541 = (((v101.wrapping_add((((5u32.wrapping_add(((v518.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v542 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v514, v87, v541);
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
																	{ let a = [(v248.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v590); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
																v607 = (l64(cat_w(v463, R([vdupq_n_u32(0); 1])))[first(&v603) & 15] as u64);
																v608 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v603, v112, 15u32, v607);
																if ((!v608)) {
																	v612 = orr_r(v602, v603);
																	v424 = v612;
																	break 'b85;
																} else {
																	if v604 {
																		v615 = (((v181 as u64)) as *const u32).read_unaligned();
																		v616 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v603, v87, v615);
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
																			v626 = (words1(v433)[first(&v623) & 15] as u32);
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
																												v718 = i5f92fb1a03181883(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v714, v156, v165, v174, v652, v696);
																												if ((v718 == 0u32)) {
																													(v728, v729, v730, v731, v732) = (v697, v698, v699, v700, v701);
																													break 'b259;
																												} else {
																													v723 = ied78ab592024a3d0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v714, v156, v165, v174, v652, v696, v718);
																													if ((!v723)) {
																														(v728, v729, v730, v731, v732) = (v697, v698, v699, v700, v701);
																														break 'b259;
																													} else {
																														if v715 {
																															'b268: {
																																v736 = v718.wrapping_sub(1u32);
																																v737 = (v736 & 255u32);
																																v738 = bsl_r(v714, v433, v697);
																																v739 = (words1(v738)[first(&v714) & 15] as u32);
																																v740 = v739.wrapping_add(4u32);
																																v742 = add_r(splat(v740 as u32), mul_r(splat(20u32 as u32), v698));
																																v747 = (((v101.wrapping_add((((5u32.wrapping_add(v737) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v748 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v714, v87, v747);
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
															v878 = i1674451189f24b5f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v874, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), splat(v859 as u32), v172, v174);
															v879 = cne_r(v878, splat(4294967295u32 as u32));
															v880 = v879;
															v881 = and_r(v874, v880);
															v882 = any(&v881);
															if v882 {
																v885 = ia19ad33abfd13440(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v881, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), splat(v859 as u32), v172);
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
																v895 = (words1(v878)[first(&v892) & 15] as u32);
																v896 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v892, v171, v895);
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
													v913 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v869, v87, v912);
													v914 = (words1(v863)[first(&v869) & 15] as u32);
													v915 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v869, v913, v914);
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
																	v940 = i1674451189f24b5f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v936, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), splat(v929 as u32), v172, v174);
																	v941 = ceq_r(v940, splat(4294967295u32 as u32));
																	v942 = v941;
																	v943 = bic_r(v936, v942);
																	v944 = any(&v943);
																	if v944 {
																		v947 = ia19ad33abfd13440(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v943, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), splat(v929 as u32), v172);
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
																		v957 = (words1(v940)[first(&v954) & 15] as u32);
																		v958 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v954, v171, v957);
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
																			v988 = (words1(v940)[first(&v979) & 15] as u32);
																			v989 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v979, v171, v988);
																			v991 = bsl_r(v979, add_r(v930, splat(v989 as u32)), v930);
																			v992 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v979, v171, v988);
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
													v1028 = i64faa5fd591bdaea(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1024, v156, v165, v168, v1012, v172, v174);
													if ((v1028 == 4294967295u32)) {
														(v1038, v1039, v1040) = (v1013, v1014, v1015);
														break 'b114;
													} else {
														v1033 = i911e358fe74a9725(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1024, v156, v165, v168, v1012, v172);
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
																		v1100 = i64faa5fd591bdaea(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1081, v172, v174);
																		if ((v1100 == v1068)) {
																			v1104 = i911e358fe74a9725(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1081, v172);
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
																v1124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, v87, v1123);
																v1125 = (words1(v1085)[first(&v1091) & 15] as u32);
																v1126 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, v1124, v1125);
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
																				v1155 = i64faa5fd591bdaea(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1151, v156, v165, v168, v1142, v172, v174);
																				if ((v1155 != v1068)) {
																					(v1164, v1165, v1166, v1167) = (v1143, v1144, v1145, v1146);
																					break 'b220;
																				} else {
																					v1160 = i911e358fe74a9725(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1151, v156, v165, v168, v1142, v172);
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

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b5665a39ffce30c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	v1 = k;
	v8 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = i973c2d3833d3f054(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b663b27f754ad17(cx: Cx) {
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
	i6fc0d9e6af945287(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b67c5e430abda89(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<1>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<1>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<1>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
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
					v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			v403 = clt_r(v92, splat(v401 as u32));
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words1(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ic_data`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c4eb43e1fde4bbd(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c74fedb604611d2(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: u32;
	v0 = k;
	v4 = 0u32;
	v10 = false;
	(v12, v13, v14, v15, v16, v17) = (v0, 0u32, splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v12, v22), 1);
				v26 = bsl_r(v12, v25, v14);
				v28 = clt_r(splat(v13 as u32), v26);
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v37 = bsl_r(v29, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v13))) as u32)), v15);
					v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v37), 1);
					v41 = ceq_r(v40, splat(2u32 as u32));
					v43 = orr_r(v41, ceq_r(v40, splat(4u32 as u32)));
					v46 = bsl_r(v29, orr_r(v43, ceq_r(v40, splat(5u32 as u32))), v16);
					v47 = v46;
					v48 = and_r(v29, v47);
					v51 = bsl_r(v48, orr_r(v17, splat(1u32.wrapping_shl(v13 as u32) as u32)), v17);
					if v30 {
						v54 = v13.wrapping_add(1u32);
						(v12, v13, v14, v15, v16, v17) = (v29, v54, v26, v37, v46, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c7ddd1080a45774(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v11: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v69: u32;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u64;
		v14 = (l64(a0)[first(&v5) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, 0u32, splat64(v11 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, splat64(((v39.wrapping_mul(200u32) as u64)) as u64));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v65, v69, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i0c0aa62d9c71d6f9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `enc_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c871c83932c1481(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<1>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v120: R<1>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i7a82f8759dab2108(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, splat(0u32 as u32), 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i7a82f8759dab2108(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, splat(0u32 as u32), 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i7a82f8759dab2108(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v88, v99, v95, 8u32);
				i4692f053c9659bd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						i7a82f8759dab2108(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						i4692f053c9659bd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cb9e34412f77df3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d1ef2cc908d1050(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v26: bool;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v38: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v33: bool;
	let mut v34: bool;
	let mut v63: bool;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v69: u32;
	let mut v74: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(240u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b7: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = v21.wrapping_mul(128u32);
					v23 = v19.wrapping_add(256u32);
					v24 = (v23 < a2);
					if v24 {
						v38 = v23;
						break 'b7;
					} else {
						v38 = a2;
						break 'b7;
					}
				}
				'b11: {
					if ((v22 < v38)) {
						(v30, v31) = (v20, v21);
						'l10: loop {
							'b16: {
								if v30 {
									v63 = v30;
									break 'b16;
								} else {
									v44 = (cx.fp as u64).wrapping_add(13312);
									core::ptr::copy((v15 as u64) as *const u8, (v44 as u64) as *mut u8, 104);
									v46 = (cx.fp as u64).wrapping_add(13348);
									v47 = (((v46 as u64)) as *const u32).read_unaligned();
									v48 = (cx.fp as u64).wrapping_add(13400);
									v49 = (((v48 as u64)) as *const u32).read_unaligned();
									v59 = (((v16.wrapping_add(((v47.wrapping_add(a1.wrapping_mul(v49).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v61 = (v59.wrapping_shr(16u32 as u32) != 0u32);
									v63 = v61;
									break 'b16;
								}
							}
							v64 = any(&v2);
							if v64 {
								v66 = v31.wrapping_add(1u32);
								if v64 {
									'b27: {
										v69 = v66.wrapping_mul(128u32);
										if v24 {
											v74 = v23;
											break 'b27;
										} else {
											v74 = a2;
											break 'b27;
										}
									}
									if ((v69 < v74)) {
										(v30, v31) = (v63, v66);
										continue 'l10;
									} else {
										v33 = v63;
										break 'b11;
									}
								} else {
									v33 = v63;
									break 'b11;
								}
							} else {
								v33 = v63;
								break 'b11;
							}
						}
					} else {
						v33 = v20;
						break 'b11;
					}
				}
				v34 = any(&v2);
				if v34 {
					v79 = v19.wrapping_add(2048u32);
					if v34 {
						if ((v79 < a2)) {
							(v19, v20) = (v79, v33);
							continue 'l3;
						} else {
							v26 = v33;
							break 'b4;
						}
					} else {
						v26 = v33;
						break 'b4;
					}
				} else {
					v26 = v33;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d507cada9415cb6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v23: i64;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v66: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: u64;
	let mut v95: i64;
	let mut v96: R<2>;
	let mut v97: i64;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v92: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v117: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v144: bool;
	let mut v151: R<2>;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v186: u64;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v216: u32;
	v7 = k;
	v14 = 0u32;
	v23 = 0i64;
	v24 = 0u64;
	v25 = i2b9bde1ca668e064(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, a1);
	(v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37) = (v7, 0u32, splat64(v23 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat64(v24 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
	'l1: loop {
		v38 = any(&v27);
		if v38 {
			v41 = clt_r(splat(v28 as u32), v25);
			v42 = and_r(v27, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v46 = add_r(splat(v28 as u32), a3);
					v48 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v49 = (v48 as u32);
					v51 = clt_r(v46, v25);
					v52 = and_r(v42, v51);
					v53 = bic_r(v42, v51);
					v54 = any(&v52);
					if v54 {
						v57 = i8f63fb8a53ae90d6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v52, a1, v46, a2);
						v58 = bsl_w(v52, v57, v29);
						v61 = v58;
						break 'b8;
					} else {
						v61 = v29;
						break 'b8;
					}
				}
				'b11: {
					v62 = bsl_w(v53, splat64((0i64 as i64) as u64), v61);
					v63 = (v49 == 3u32);
					if v63 {
						(v68, v69, v70) = (splat(if v63 { u32::MAX } else { 0 }), v30, v31);
						break 'b11;
					} else {
						'b18: {
							v66 = (v49 == 1u32);
							if v66 {
								'b20: {
									v83 = cge_r(v46, v25);
									v84 = v83;
									v85 = bic_r(v42, v84);
									v86 = any(&v85);
									if v86 {
										v94 = a0.wrapping_add(24u64);
										v95 = (((v94 as u64)) as *const i64).read_unaligned();
										v96 = sub64(v62, splat64(v95 as u64));
										v97 = (((v94 as u64)) as *const i64).read_unaligned();
										v98 = ge64s(v62, splat64(v97 as u64));
										v100 = and_r(v98, ge64s(v96, splat64((0i64 as i64) as u64)));
										v103 = and_r(v100, lt64s(v96, splat64((4096i64 as i64) as u64)));
										v104 = and_r(v85, v103);
										v105 = bic_r(v85, v103);
										v108 = bsl_r(v105, splat(4294967295u32 as u32), bsl_r(v104, (lo::<1, 2>(v96)), v30));
										v109 = bsl_r(v85, v108, v31);
										v111 = bsl_r(v85, cne_r(v109, splat(4294967295u32 as u32)), v83);
										(v114, v115, v116) = (v111, v108, v109);
										break 'b20;
									} else {
										(v114, v115, v116) = (v83, v30, v31);
										break 'b20;
									}
								}
								v117 = bsl_r(v42, v114, splat(if v66 { u32::MAX } else { 0 }));
								(v89, v90, v91) = (v117, v115, v116);
								break 'b18;
							} else {
								(v89, v90, v91) = (splat(if v66 { u32::MAX } else { 0 }), v30, v31);
								break 'b18;
							}
						}
						v92 = bsl_r(v42, v89, splat(if v63 { u32::MAX } else { 0 }));
						(v68, v69, v70) = (v92, v90, v91);
						break 'b11;
					}
				}
				'b19: {
					v71 = v68;
					v72 = and_r(v42, v71);
					v73 = bic_r(v42, v71);
					v75 = bsl_r(v73, splat(0u32 as u32), bsl_r(v72, splat(1u32 as u32), v32));
					v76 = i12e423f13418d94d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v42, v75, a3, a4, a5);
					v77 = (a5 as i64);
					v79 = ceq_r(a3, splat(0u32 as u32));
					v80 = and_r(v42, v79);
					v81 = any(&v80);
					if v81 {
						((((((v77 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v76);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b25: {
					v127 = ((((((v77 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
					v129 = bsl_r(v42, splat(v127 as u32), v33);
					v131 = cne_r(v129, splat(0u32 as u32));
					v132 = and_r(v42, v131);
					v133 = bic_r(v42, v131);
					v134 = any(&v132);
					if v134 {
						'b26: {
							v136 = and_r(v132, v51);
							v137 = bic_r(v132, v51);
							v138 = any(&v136);
							if v138 {
								v146 = i01bf8c6ceb0bec90(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v136, a0, v62);
								v147 = bsl_w(v136, v146, v34);
								v150 = v147;
								break 'b26;
							} else {
								v150 = v34;
								break 'b26;
							}
						}
						v151 = bsl_w(v137, splat64(0u64 as u64), v150);
						v154 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v132, (lo::<1, 2>(and_r(v151, splat64(65535u64 as u64)))), a3, a4, a5);
						v157 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v132, (lo::<1, 2>(shr64(v151, (16u64 as u32) % 64))), a3, a4, a5);
						v159 = eq64(v151, splat64(1u64 as u64));
						v160 = and_r(v132, v159);
						v161 = bic_r(v132, v159);
						v163 = bsl_r(v161, splat(0u32 as u32), bsl_r(v160, splat(1u32 as u32), v35));
						v164 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v132, v163, a3, a4, a5);
						v165 = and_r(v132, v79);
						v166 = any(&v165);
						if v166 {
							v168 = sub_r(v25, splat(v28 as u32));
							v170 = clt_r(v168, splat(a4 as u32));
							v171 = and_r(v165, v170);
							v172 = bic_r(v165, v170);
							v174 = bsl_r(v172, splat(a4 as u32), bsl_r(v171, v168, v36));
							v175 = cat_w(v174, R([vdupq_n_u32(0); 1]));
							v176 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v176 as u64), v175))[last(&v165)] as u64));
							if ((v49 == 1u32)) {
								v182 = a0.wrapping_add(40u64);
								v183 = (v154 as u64);
								v186 = v183.wrapping_add((((v157 as u64)).wrapping_shl(16u64 as u32)));
								v187 = (((v182 as u64)) as *const u64).read_unaligned();
								(((v182 as u64)) as *mut u64).write_unaligned(v187.wrapping_add(v186));
								v190 = a0.wrapping_add(32u64);
								v191 = (v164 as u64);
								v192 = (((v190 as u64)) as *const u64).read_unaligned();
								(((v190 as u64)) as *mut u64).write_unaligned(v192.wrapping_add(v191));
								(v141, v142, v143) = (v151, v163, v174);
								break 'b25;
							} else {
								(v141, v142, v143) = (v151, v163, v174);
								break 'b25;
							}
						} else {
							(v141, v142, v143) = (v151, v163, v36);
							break 'b25;
						}
					} else {
						(v141, v142, v143) = (v34, v35, v36);
						break 'b25;
					}
				}
				'b33: {
					v144 = any(&v133);
					if v144 {
						v197 = and_r(v133, v79);
						v198 = any(&v197);
						if v198 {
							v206 = clt_r(sub_r(v25, splat(v28 as u32)), splat(a4 as u32));
							v207 = and_r(v197, v206);
							v208 = bic_r(v197, v206);
							v209 = bsl_r(v207, v25, v37);
							v211 = bsl_r(v208, splat(v28.wrapping_add(a4) as u32), v209);
							v212 = (words1(v211)[first(&v197) & 15] as u32);
							i1b2c0e50c760171e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v197, a0, a1, a2, v28, v212);
							v201 = v211;
							break 'b33;
						} else {
							v201 = v37;
							break 'b33;
						}
					} else {
						v201 = v37;
						break 'b33;
					}
				}
				if v43 {
					v216 = v28.wrapping_add(a4);
					(v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37) = (v42, v216, v62, v69, v70, v75, v129, v141, v142, v143, v201);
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

/// `intern_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d60c9900b6fd8f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
	v10 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v9);
	v11 = (cx.fp as u64).wrapping_add(7440);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v16 = (((v10.wrapping_add(((v12 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v16;
}

