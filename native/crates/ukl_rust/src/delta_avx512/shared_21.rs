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
pub(super) unsafe fn i570ab4563ecdb4f1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				i94b3c83de56f43d4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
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
															v409 = if969266e142d9e14(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v398, v87, v408);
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
															v878 = i6d9a1c72c63783b5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v874, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), splat(v859 as u32), v172, v174);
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
																	v940 = i6d9a1c72c63783b5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v936, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), splat(v929 as u32), v172, v174);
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

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i570f05e496b968e7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v68: u32;
	'b5: {
		v1 = k;
		v6 = 0u32;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(0u32 as u32));
			v19 = and_r(v1, v18);
			v20 = bic_r(v1, v19);
			v21 = any(&v20);
			if v21 {
				(v29, v30, v31, v32, v33, v34) = (v20, 0u32, splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v19);
				'l6: loop {
					'b11: {
						v35 = any(&v29);
						if v35 {
							v43 = lda_u32(add64(a0, splat64(320u64 as u64)), v29);
							v44 = bsl_r(v29, v43, v31);
							v46 = clt_r(splat(v30 as u32), v44);
							v47 = and_r(v29, v46);
							v48 = any(&v47);
							if v48 {
								v57 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v30).wrapping_add(0u32))) as u64)) as u64)), v47);
								v58 = bsl_r(v47, v57, v32);
								v60 = ceq_r(v58, a1);
								v61 = and_r(v47, v60);
								v62 = bsl_r(v61, splat(v30 as u32), v33);
								v63 = orr_r(v34, v61);
								v64 = bic_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = v30.wrapping_add(1u32);
									(v29, v30, v31, v32, v33, v34) = (v64, v68, v44, v58, v62, v63);
									continue 'l6;
								} else {
									(v37, v38) = (v63, v62);
									break 'b11;
								}
							} else {
								(v37, v38) = (v34, v33);
								break 'b11;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b11;
						}
					}
					v39 = bic_r(v20, v37);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v38);
					v25 = v40;
					break 'b5;
				}
			} else {
				v25 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v23 = i8d21605318a47632(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i574250e7bf90fd41(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i0ded4b60e7b5f3d5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5792f3822e2336e5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v60: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v89: u32;
	let mut v101: u32;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v94: R<1>;
	let mut v108: u32;
	let mut v137: u32;
	let mut v120: u64;
	let mut v125: u32;
	let mut v129: u32;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (((a0 as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v30 = cne_r(a3, splat(0u32 as u32));
	v31 = and_r(v7, v30);
	v32 = bic_r(v7, v31);
	v33 = any(&v32);
	if v33 {
		if v33 {
			if ((0u32 < v22)) {
				(v37, v38, v39, v40) = (0u32, splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
				'l7: loop {
					'b10: {
						v47 = a1.wrapping_add((((v37.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v48 = v47.wrapping_add(360u64);
						v49 = (((v48 as u64)) as *const u32).read_unaligned();
						v50 = (v49 != 0u32);
						if v50 {
							v64 = splat(if v50 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v60 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v62 = bsl_r(v32, splat(if ((v60 != 0u32)) { u32::MAX } else { 0 }), splat(if v50 { u32::MAX } else { 0 }));
							v64 = v62;
							break 'b10;
						}
					}
					'b15: {
						v65 = bsl_r(v32, v64, v38);
						v66 = (words1(v65)[first(&v32) & 15] != 0);
						if v66 {
							v68 = a2.wrapping_add(0u64);
							v69 = (((v68 as u64)) as *const u32).read_unaligned();
							if ((v69 == 0u32)) {
								'b20: {
									v73 = a2.wrapping_add(4u64);
									v74 = v24.wrapping_shl(2u32 as u32);
									v75 = (((v48 as u64)) as *const u32).read_unaligned();
									if ((v75 != 0u32)) {
										v82 = bsl_r(v32, splat(1u32 as u32), v39);
										v86 = v82;
										break 'b20;
									} else {
										v84 = bsl_r(v32, splat(0u32 as u32), v39);
										v86 = v84;
										break 'b20;
									}
								}
								'b29: {
									v87 = orr_r(splat(v74 as u32), v86);
									v89 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
									if ((v89 != 0u32)) {
										v92 = bsl_r(v32, splat(2u32 as u32), v40);
										v96 = v92;
										break 'b29;
									} else {
										v94 = bsl_r(v32, splat(0u32 as u32), v40);
										v96 = v94;
										break 'b29;
									}
								}
								(((v73 as u64)) as *mut u32).write_unaligned((words1(orr_r(v87, v96))[last(&v32)] as u32));
								(((v68 as u64)) as *mut u32).write_unaligned(1u32);
								(v79, v80) = (v86, v96);
								break 'b15;
							} else {
								(v79, v80) = (v39, v40);
								break 'b15;
							}
						} else {
							(v79, v80) = (v39, v40);
							break 'b15;
						}
					}
					'b23: {
						if v33 {
							if ((0u32 < v26)) {
								v101 = 0u32;
								'l26: loop {
									'b34: {
										v108 = (((a2.wrapping_add((((v28.wrapping_add(v37.wrapping_mul(v26)).wrapping_add(v101) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v108 != 4294967295u32)) {
											v120 = a2.wrapping_add((((72u32.wrapping_add(v108) as u64)).wrapping_mul(4u64)));
											v125 = (((v47.wrapping_add((((60u32.wrapping_add(v101) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v120 as u64)) as *mut u32).write_unaligned(v125);
											break 'b34;
										} else {
											break 'b34;
										}
									}
									if v33 {
										v129 = v101.wrapping_add(1u32);
										if v33 {
											if ((v129 < v26)) {
												v101 = v129;
												continue 'l26;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v33 {
						v137 = v37.wrapping_add(1u32);
						if v33 {
							if ((v137 < v22)) {
								(v37, v38, v39, v40) = (v137, v65, v79, v80);
								continue 'l7;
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
	} else {
		return ;
	}
}

/// `consolidate_xpasses_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57be18d8a201b0d1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ifa094f2f50f419b4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57df5efb432ad82e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v16 = add64(a0, splat64(184u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32(add64(v17, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(v16, v27);
			v36 = lda_u32(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v27);
			(v39, v40) = (v27, v36);
			break 'b3;
		} else {
			(v39, v40) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = add64(a0, splat64(208u64 as u64));
				v45 = fla((cx.fp as u64).wrapping_add(9728), 48);
				cpy(at((cx.fp as u64).wrapping_add(9728), iota(0), 48), l64(v44), &v41, 48);
				v47 = fla((cx.fp as u64).wrapping_add(9760), 48);
				v48 = ld_u32(((cx.fp as u64).wrapping_add(9760)) as *const u8, iota(0), 48);
				v49 = cle_r(v48, splat(1u32 as u32));
				v50 = v49;
				v51 = bic_r(v41, v50);
				v52 = fla((cx.fp as u64).wrapping_add(9764), 48);
				v53 = ld_u32(((cx.fp as u64).wrapping_add(9764)) as *const u8, iota(0), 48);
				v57 = ceq_r(orr_r(v49, ceq_r(v53, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
				v58 = and_r(v41, v57);
				v59 = any(&v58);
				if v59 {
					v64 = lda_u64(v16, v58);
					v70 = lda_u32(add64(v64, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
					v71 = bsl_r(v58, v70, v40);
					v72 = orr_r(v39, v58);
					(v75, v76) = (v72, v71);
					break 'b9;
				} else {
					(v75, v76) = (v39, v40);
					break 'b9;
				}
			}
			v77 = bic_r(v41, v75);
			v78 = any(&v77);
			if v78 {
				v80 = lda_u64(v16, v77);
				v81 = icf4b386c694f1739(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v77, v80, a1, a2, a3);
				v82 = bsl_r(v77, v81, v76);
				v62 = v82;
				break 'b8;
			} else {
				v62 = v76;
				break 'b8;
			}
		} else {
			v62 = v40;
			break 'b8;
		}
	}
	return v62;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57eeec747cff0ca6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>) {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: u32;
	v1 = k;
	v17 = fla((cx.fp as u64).wrapping_add(13312), 24);
	ia4c2ba3198a8e53d(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
	v19 = fla((cx.fp as u64).wrapping_add(19456), 24);
	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
	v22 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v24 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(4u64)) as *const u8, iota(0), 24);
	v26 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(8u64)) as *const u8, iota(0), 24);
	v28 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(12u64)) as *const u8, iota(0), 24);
	v30 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v32 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v33 = fla((cx.fp as u64).wrapping_add(14080), 48);
	zrob((cx.fp as u64).wrapping_add(14080), &v1, 48);
	v35 = i01d09cd0e76f57f3(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v22);
	{ let i = words1(iota(0)); stj_u64(v1, v35, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(14088), 48);
	v38 = i8117134b3bce97b0(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v24);
	v39 = i8117134b3bce97b0(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v22);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v38, v39), |j| (((cx.fp as u64).wrapping_add(14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(14096), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v28, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(14104), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v30, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(14112), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v26, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(14120), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v32, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v56 = 0u32;
	'l1: loop {
		v58 = (((a3.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v59 = (v58 as u32);
		v61 = ((v56 as u64)).wrapping_mul(8u64);
		v63 = ld_u64(((cx.fp as u64).wrapping_add(14080).wrapping_add((v61 as u64))) as *const u8, iota(0), 48);
		v64 = v59.wrapping_add(40u32);
		v66 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a3, v64, a4, v56, v63);
		v67 = any(&v1);
		if v67 {
			v69 = v56.wrapping_add(1u32);
			if v67 {
				if ((v69 < 6u32)) {
					v56 = v69;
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

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5824414d318c74ff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i584051c64dc6a1c0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = i89298b486663546e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5871177591468aa4(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i5a3e2fb03181dc5d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i587d812feee64ea5(cx: Cx, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words1(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

