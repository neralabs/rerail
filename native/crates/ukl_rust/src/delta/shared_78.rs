//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn ic089527e43b393f8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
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
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v144: R<2>;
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
	let mut v169: R<4>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v188: R<4>;
	let mut v192: u64;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v202: R<2>;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: bool;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v236: R<2>;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v259: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v273: R<2>;
	let mut v283: bool;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v297: R<2>;
	let mut v299: u32;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v840: u32;
	let mut v841: R<2>;
	let mut v842: R<4>;
	let mut v844: R<4>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v321: R<2>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v353: bool;
	let mut v851: bool;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v342: R<2>;
	let mut v361: u32;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v355: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v853: R<2>;
	let mut v1006: bool;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: bool;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: bool;
	let mut v1008: R<2>;
	let mut v389: u32;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v874: R<2>;
	let mut v876: R<2>;
	let mut v879: R<2>;
	let mut v902: u32;
	let mut v903: u64;
	let mut v904: u32;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v911: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: R<4>;
	let mut v914: R<2>;
	let mut v915: R<4>;
	let mut v1016: u32;
	let mut v1017: u32;
	let mut v1018: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v430: bool;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v921: bool;
	let mut v1026: R<2>;
	let mut v1022: R<2>;
	let mut v1024: R<2>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v884: u32;
	let mut v885: u32;
	let mut v887: R<2>;
	let mut v890: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v991: u32;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: bool;
	let mut v1063: u32;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v1067: R<4>;
	let mut v1069: R<4>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v438: u32;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: bool;
	let mut v1034: u32;
	let mut v1035: R<2>;
	let mut v1040: R<2>;
	let mut v1042: R<4>;
	let mut v1046: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v423: R<2>;
	let mut v460: bool;
	let mut v895: R<2>;
	let mut v936: R<2>;
	let mut v938: R<2>;
	let mut v941: R<2>;
	let mut v1052: R<2>;
	let mut v1053: bool;
	let mut v1076: bool;
	let mut v1205: u64;
	let mut v1206: u64;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: bool;
	let mut v1056: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: bool;
	let mut v1078: R<2>;
	let mut v473: u32;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v481: u32;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v464: bool;
	let mut v946: u32;
	let mut v947: u32;
	let mut v949: R<2>;
	let mut v952: R<2>;
	let mut v1092: u32;
	let mut v1093: u32;
	let mut v1094: bool;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: bool;
	let mut v500: bool;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: bool;
	let mut v1097: R<2>;
	let mut v1099: R<2>;
	let mut v1102: R<2>;
	let mut v1118: u32;
	let mut v1119: u64;
	let mut v1120: u32;
	let mut v1121: R<2>;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v1127: R<2>;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<4>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: R<4>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v594: R<2>;
	let mut v595: u64;
	let mut v598: R<2>;
	let mut v601: R<2>;
	let mut v962: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: bool;
	let mut v972: R<2>;
	let mut v973: R<4>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1108: bool;
	let mut v1141: bool;
	let mut v515: u32;
	let mut v516: u32;
	let mut v517: u32;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v602: R<2>;
	let mut v603: bool;
	let mut v977: u32;
	let mut v978: u32;
	let mut v980: R<2>;
	let mut v981: u32;
	let mut v984: R<4>;
	let mut v974: R<2>;
	let mut v975: bool;
	let mut v1111: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: bool;
	let mut v1197: u32;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v522: bool;
	let mut v584: R<2>;
	let mut v606: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v988: R<2>;
	let mut v1149: u32;
	let mut v1150: u32;
	let mut v1151: bool;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v1158: R<2>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v580: R<2>;
	let mut v540: u32;
	let mut v541: u64;
	let mut v543: u32;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v550: u32;
	let mut v552: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v621: bool;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1162: R<2>;
	let mut v1163: bool;
	let mut v557: bool;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v1166: u32;
	let mut v1167: R<2>;
	let mut v1172: R<2>;
	let mut v1174: R<4>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1181: R<2>;
	let mut v1183: R<4>;
	let mut v1186: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: R<4>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v636: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v1190: R<2>;
	let mut v1191: bool;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v565: R<2>;
	let mut v645: R<2>;
	let mut v657: bool;
	let mut v1194: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v667: u32;
	let mut v669: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v675: u32;
	let mut v677: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v685: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: bool;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v711: u32;
	let mut v712: u32;
	let mut v713: u32;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v718: bool;
	let mut v832: R<2>;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v828: R<2>;
	let mut v731: u32;
	let mut v732: u32;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v741: u32;
	let mut v742: u64;
	let mut v744: u32;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v751: u32;
	let mut v753: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: bool;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: bool;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v765: R<2>;
	let mut v767: R<4>;
	let mut v770: R<2>;
	let mut v774: R<2>;
	let mut v778: R<2>;
	let mut v780: R<4>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: bool;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v815: R<2>;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v804: R<2>;
	let mut v806: R<2>;
	let mut v824: R<2>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64 + 7936);
	v88 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64 + 48640);
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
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
				v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v147);
				v150 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v150);
				v153 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v154 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v153);
				v156 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v156);
				v159 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v159);
				v162 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v163 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v162);
				v164 = (((v104 as u64)) as *const u32).read_unaligned();
				v166 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v168 = (((v160.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v169 = fla(cx.fp as u64 + 22528, 48);
				v170 = v101.wrapping_add(56u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				v172 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v171);
				v173 = v101.wrapping_add(60u64);
				v174 = (((v173 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v174);
				v176 = fla(cx.fp as u64 + 24064, 48);
				v178 = splat(if ((v172 == v172)) { u32::MAX } else { 0 });
				v179 = bic_r(v134, v178);
				v181 = splat(if ((v175 == v175)) { u32::MAX } else { 0 });
				v182 = bic_r(v134, v181);
				v183 = orr_r(v179, v182);
				v184 = any(&v183);
				if v184 {
					i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v101, splat64(v172 as u64), splat64(v175 as u64), 5u32, v166, 2u32);
					v188 = fla(cx.fp as u64 + 34816, 48);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v134, 48);
					break 'b13;
				} else {
					i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v101, v172, v175, 5u32, v166, 2u32);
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
								v218 = (words2(v198)[first(&v214)] as u32);
								v219 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v214, v148, v157, v160, v218, v164, v166);
								v220 = (v219 != 4294967295u32);
								if v220 {
									v223 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v214, v148, v157, v160, v218, v164);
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
					v204 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = cgt_r(v202, splat(0u32 as u32));
					v208 = v207;
					v209 = and_r(v134, v208);
					v210 = any(&v209);
					if v210 {
						v243 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v209, v112, 14u32, cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v206 as u32), v202))), R([vdupq_n_u32(0); 2])));
						v245 = bsl_r(v209, ceq_r(v243, R([vdupq_n_u32(0); 2])), v207);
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
						v256 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v252, v87, v255);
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
												v309 = ceq_r(v307, R([vdupq_n_u32(0); 2]));
												v310 = and_r(v292, v309);
												v311 = bic_r(v292, v310);
												v312 = bic_r(v311, v251);
												v313 = any(&v312);
												if v313 {
													v316 = bsl_r(v312, splat(if true { u32::MAX } else { 0 }), v280);
													v317 = add_r(splat(5u32 as u32), v278);
													v321 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v312, v317), 4);
													v322 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v312, v87, v321);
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
															v412 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v402, v87, v411);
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
														v442 = clt_r(v429, mul_r(splat(2u32 as u32), v355));
														v443 = and_r(v428, v442);
														v444 = any(&v443);
														if v444 {
															v448 = bsl_r(v443, mul_r(v429, splat(2u32 as u32)), v429);
															v449 = bic_r(v443, v251);
															(v428, v429) = (v449, v448);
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
												(v452, v453, v454, v455, v456, v457, v458, v459) = (v432, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v436);
												'l117: loop {
													'b137: {
														v460 = any(&v452);
														if v460 {
															v467 = clt_r(v453, splat(v438 as u32));
															v468 = and_r(v452, v467);
															v469 = any(&v468);
															if v469 {
																v473 = (((v148.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																v475 = add_r(splat(v473 as u32), mul_r(splat(4u32 as u32), v453));
																v478 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v468, v475), 1);
																v479 = bsl_r(v468, v478, v454);
																v481 = (((v148.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v483 = add_r(splat(v481 as u32), mul_r(splat(4u32 as u32), v479));
																v486 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v468, v483), 1);
																v487 = bsl_r(v468, v486, v455);
																v488 = add_r(v487, splat(24u32 as u32));
																v491 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v468, v488), 1);
																(v494, v495, v496, v497, v498, v499) = (v468, splat(1u32 as u32), v456, v457, v458, v459);
																'l143: loop {
																	'b162: {
																		v500 = any(&v494);
																		if v500 {
																			v510 = clt_r(v495, v491);
																			v511 = and_r(v494, v510);
																			v512 = any(&v511);
																			if v512 {
																				'b185: {
																					v515 = (words2(v453)[first(&v511)] as u32);
																					v516 = (words2(v495)[first(&v511)] as u32);
																					v517 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v511, v148, v157, v166, v515, v516);
																					if ((v517 == 0u32)) {
																						(v527, v528, v529, v530) = (v496, v497, v498, v499);
																						break 'b185;
																					} else {
																						v522 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v511, v148, v157, v166, v515, v516, v517);
																						if ((!v522)) {
																							(v527, v528, v529, v530) = (v496, v497, v498, v499);
																							break 'b185;
																						} else {
																							if v512 {
																								v540 = (((v101.wrapping_add((((5u32.wrapping_add(((v517.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																								v541 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v511, v87, v540);
																								v543 = (((v541.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																								v545 = bsl_r(v511, splat(if ((v543 == 810440018u32)) { u32::MAX } else { 0 }), v496);
																								v546 = v545;
																								v547 = and_r(v511, v546);
																								v548 = bic_r(v511, v546);
																								v550 = (((base_on(&v547, (v541.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																								v552 = bsl_r(v548, splat(0u32 as u32), bsl_r(v547, splat(v550 as u32), v497));
																								(v555, v556) = (v511, splat(16u32 as u32));
																								'l200: loop {
																									'b213: {
																										v557 = any(&v555);
																										if v557 {
																											v569 = clt_r(v556, mul_r(splat(2u32 as u32), v552));
																											v570 = and_r(v555, v569);
																											v571 = any(&v570);
																											if v571 {
																												v575 = bsl_r(v570, mul_r(v556, splat(2u32 as u32)), v556);
																												v576 = bic_r(v570, v251);
																												(v555, v556) = (v576, v575);
																												continue 'l200;
																											} else {
																												break 'b213;
																											}
																										} else {
																											break 'b213;
																										}
																									}
																									v559 = bic_r(v511, v251);
																									v561 = bsl_r(v559, add_r(v498, splat(1u32 as u32)), v498);
																									v565 = bsl_r(v559, add_r(v499, mul_r(splat(4u32 as u32), add_r(v556, v552))), v499);
																									(v527, v528, v529, v530) = (v545, v552, v561, v565);
																									break 'b185;
																								}
																							} else {
																								(v527, v528, v529, v530) = (v496, v497, v498, v499);
																								break 'b185;
																							}
																						}
																					}
																				}
																				v531 = bic_r(v511, v251);
																				v532 = any(&v531);
																				if v532 {
																					v580 = bsl_r(v531, add_r(v495, splat(1u32 as u32)), v495);
																					(v494, v495, v496, v497, v498, v499) = (v531, v580, v527, v528, v529, v530);
																					continue 'l143;
																				} else {
																					(v502, v503, v504, v505) = (v527, v528, v529, v530);
																					break 'b162;
																				}
																			} else {
																				(v502, v503, v504, v505) = (v496, v497, v498, v499);
																				break 'b162;
																			}
																		} else {
																			(v502, v503, v504, v505) = (v496, v497, v498, v499);
																			break 'b162;
																		}
																	}
																	v506 = bic_r(v468, v251);
																	v507 = any(&v506);
																	if v507 {
																		v584 = bsl_r(v506, add_r(v453, splat(1u32 as u32)), v453);
																		(v452, v453, v454, v455, v456, v457, v458, v459) = (v506, v584, v479, v487, v502, v503, v504, v505);
																		continue 'l117;
																	} else {
																		(v462, v463) = (v504, v505);
																		break 'b137;
																	}
																}
															} else {
																(v462, v463) = (v458, v459);
																break 'b137;
															}
														} else {
															(v462, v463) = (v458, v459);
															break 'b137;
														}
													}
													v464 = any(&v432);
													if v464 {
														'b163: {
															v588 = cgt_r(v462, splat(8u32 as u32));
															v589 = and_r(v432, v588);
															v590 = any(&v589);
															if v590 {
																{ let a = [(v256.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v589); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																v595 = v112.wrapping_add(360u64);
																(((v595 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v598 = orr_r(v251, v589);
																v601 = v598;
																break 'b163;
															} else {
																v601 = v251;
																break 'b163;
															}
														}
														v602 = bic_r(v432, v601);
														v603 = any(&v602);
														if v603 {
															v606 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v602, v112, 15u32, cat_w(v463, R([vdupq_n_u32(0); 2])));
															v608 = ceq_r(v606, R([vdupq_n_u32(0); 2]));
															v609 = and_r(v602, v608);
															v610 = orr_r(v601, v609);
															v611 = bic_r(v602, v610);
															v612 = any(&v611);
															if v612 {
																v615 = (((v173 as u64)) as *const u32).read_unaligned();
																v616 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v611, v87, v615);
																(v619, v620) = (v611, splat(0u32 as u32));
																'l198: loop {
																	'b209: {
																		v621 = any(&v619);
																		if v621 {
																			v630 = clt_r(v620, v429);
																			v631 = and_r(v619, v630);
																			v632 = any(&v631);
																			if v632 {
																				v636 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v620));
																				{ let i = words2(v636); stj_u32(v631, splat(0u32 as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v640 = bic_r(v631, v610);
																				v641 = any(&v640);
																				if v641 {
																					v645 = bsl_r(v640, add_r(v620, splat(1u32 as u32)), v620);
																					(v619, v620) = (v640, v645);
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
																	(((v616.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v429)[last(&v611)] as u32));
																	{ let i = words2(v434); stj_u32(v611, v462, |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v611, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v436);
																	'l216: loop {
																		'b223: {
																			v657 = any(&v648);
																			if v657 {
																				v661 = clt_r(v649, splat(v438 as u32));
																				v662 = and_r(v648, v661);
																				v663 = any(&v662);
																				if v663 {
																					v667 = (((v148.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																					v669 = add_r(splat(v667 as u32), mul_r(splat(4u32 as u32), v649));
																					v672 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v662, v669), 1);
																					v673 = bsl_r(v662, v672, v650);
																					v675 = (((v148.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																					v677 = add_r(splat(v675 as u32), mul_r(splat(4u32 as u32), v673));
																					v680 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v662, v677), 1);
																					v681 = bsl_r(v662, v680, v651);
																					v682 = add_r(v681, splat(24u32 as u32));
																					v685 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v662, v682), 1);
																					(v688, v689, v690, v691, v692, v693, v694) = (v662, splat(1u32 as u32), v652, v653, v654, v655, v656);
																					'l224: loop {
																						'b231: {
																							v695 = any(&v688);
																							if v695 {
																								v706 = clt_r(v689, v685);
																								v707 = and_r(v688, v706);
																								v708 = any(&v707);
																								if v708 {
																									'b236: {
																										v711 = (words2(v649)[first(&v707)] as u32);
																										v712 = (words2(v689)[first(&v707)] as u32);
																										v713 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v707, v148, v157, v166, v711, v712);
																										if ((v713 == 0u32)) {
																											(v723, v724, v725, v726, v727) = (v690, v691, v692, v693, v694);
																											break 'b236;
																										} else {
																											v718 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v707, v148, v157, v166, v711, v712, v713);
																											if ((!v718)) {
																												(v723, v724, v725, v726, v727) = (v690, v691, v692, v693, v694);
																												break 'b236;
																											} else {
																												if v708 {
																													v731 = v713.wrapping_sub(1u32);
																													v732 = (v731 & 255u32);
																													v733 = bsl_r(v707, v434, v690);
																													v734 = add_r(v733, splat(4u32 as u32));
																													v736 = add_r(v734, mul_r(splat(20u32 as u32), v691));
																													v741 = (((v101.wrapping_add((((5u32.wrapping_add(v732) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																													v742 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v707, v87, v741);
																													v744 = (((v742.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																													v746 = bsl_r(v707, splat(if ((v744 == 810440018u32)) { u32::MAX } else { 0 }), v692);
																													v747 = v746;
																													v748 = and_r(v707, v747);
																													v749 = bic_r(v707, v747);
																													v751 = (((base_on(&v748, (v742.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																													v753 = bsl_r(v749, splat(0u32 as u32), bsl_r(v748, splat(v751 as u32), v693));
																													(v756, v757) = (v707, splat(16u32 as u32));
																													'l243: loop {
																														'b248: {
																															v758 = any(&v756);
																															if v758 {
																																v787 = clt_r(v757, mul_r(splat(2u32 as u32), v753));
																																v788 = and_r(v756, v787);
																																v789 = any(&v788);
																																if v789 {
																																	v793 = bsl_r(v788, mul_r(v757, splat(2u32 as u32)), v757);
																																	v794 = bic_r(v788, v610);
																																	(v756, v757) = (v794, v793);
																																	continue 'l243;
																																} else {
																																	break 'b248;
																																}
																															} else {
																																break 'b248;
																															}
																														}
																														v760 = bic_r(v707, v610);
																														v761 = add_r(v736, splat(0u32 as u32));
																														{ let i = words2(v761); stj_u32(v760, splat(v732 as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v765 = add_r(v736, splat(4u32 as u32));
																														v767 = add64(splat64(v616 as u64), cat_w(v765, R([vdupq_n_u32(0); 2])));
																														{ let i = words2(v765); stj_u32(v760, splat(v731.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v770 = add_r(v736, splat(8u32 as u32));
																														{ let i = words2(v770); stj_u32(v760, v757, |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v774 = add_r(v736, splat(12u32 as u32));
																														{ let i = words2(v774); stj_u32(v760, v694, |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v778 = add_r(v736, splat(16u32 as u32));
																														v780 = add64(splat64(v616 as u64), cat_w(v778, R([vdupq_n_u32(0); 2])));
																														{ let i = words2(v778); stj_u32(v760, add_r(v694, mul_r(splat(4u32 as u32), v757)), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														(v797, v798) = (v760, splat(0u32 as u32));
																														'l249: loop {
																															'b254: {
																																v799 = any(&v797);
																																if v799 {
																																	v809 = clt_r(v798, v757);
																																	v810 = and_r(v797, v809);
																																	v811 = any(&v810);
																																	if v811 {
																																		v815 = add_r(v694, mul_r(splat(4u32 as u32), v798));
																																		{ let i = words2(v815); stj_u32(v810, splat(0u32 as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																		v819 = bic_r(v810, v610);
																																		v820 = any(&v819);
																																		if v820 {
																																			v824 = bsl_r(v819, add_r(v798, splat(1u32 as u32)), v798);
																																			(v797, v798) = (v819, v824);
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
																															v804 = bsl_r(v760, add_r(v694, mul_r(splat(4u32 as u32), add_r(v757, v753))), v694);
																															v806 = bsl_r(v760, add_r(v691, splat(1u32 as u32)), v691);
																															(v723, v724, v725, v726, v727) = (v733, v806, v746, v753, v804);
																															break 'b236;
																														}
																													}
																												} else {
																													(v723, v724, v725, v726, v727) = (v690, v691, v692, v693, v694);
																													break 'b236;
																												}
																											}
																										}
																									}
																									v728 = bic_r(v707, v610);
																									v729 = any(&v728);
																									if v729 {
																										v828 = bsl_r(v728, add_r(v689, splat(1u32 as u32)), v689);
																										(v688, v689, v690, v691, v692, v693, v694) = (v728, v828, v723, v724, v725, v726, v727);
																										continue 'l224;
																									} else {
																										(v697, v698, v699, v700, v701) = (v723, v724, v725, v726, v727);
																										break 'b231;
																									}
																								} else {
																									(v697, v698, v699, v700, v701) = (v690, v691, v692, v693, v694);
																									break 'b231;
																								}
																							} else {
																								(v697, v698, v699, v700, v701) = (v690, v691, v692, v693, v694);
																								break 'b231;
																							}
																						}
																						v702 = bic_r(v662, v610);
																						v703 = any(&v702);
																						if v703 {
																							v832 = bsl_r(v702, add_r(v649, splat(1u32 as u32)), v649);
																							(v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v702, v832, v673, v681, v697, v698, v699, v700, v701);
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
																		if v612 {
																			(((v262 as u64)) as *mut u32).write_unaligned((words2(v429)[last(&v611)] as u32));
																			v273 = v610;
																			break 'b33;
																		} else {
																			v273 = v610;
																			break 'b33;
																		}
																	}
																}
															} else {
																v273 = v610;
																break 'b33;
															}
														} else {
															v273 = v601;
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
								(v840, v841, v842) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
								'l47: loop {
									(v848, v849, v850) = (v274, splat(0u32 as u32), splat(0u32 as u32));
									'l51: loop {
										'b66: {
											v851 = any(&v848);
											if v851 {
												v862 = clt_r(v849, splat(v168 as u32));
												v863 = and_r(v848, v862);
												v864 = any(&v863);
												if v864 {
													'b82: {
														v867 = i734b03411fc23de9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v863, splat64(v87 as u64), splat64(v148 as u64), splat64(v151 as u64), splat64(v154 as u64), splat64(v157 as u64), v169, splat64(v160 as u64), splat64(v163 as u64), v849, v164, v166);
														v868 = cne_r(v867, splat(4294967295u32 as u32));
														v869 = v868;
														v870 = and_r(v863, v869);
														v871 = any(&v870);
														if v871 {
															v874 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v870, splat64(v148 as u64), splat64(v157 as u64), splat64(v160 as u64), v849, v164);
															v876 = bsl_r(v870, ceq_r(v874, splat(v840 as u32)), v868);
															v879 = v876;
															break 'b82;
														} else {
															v879 = v868;
															break 'b82;
														}
													}
													'b106: {
														v880 = v879;
														v881 = and_r(v863, v880);
														v882 = any(&v881);
														if v882 {
															v884 = (words2(v867)[first(&v881)] as u32);
															v885 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v881, v163, v884);
															v887 = bsl_r(v881, add_r(v850, splat(v885 as u32)), v850);
															v890 = v887;
															break 'b106;
														} else {
															v890 = v850;
															break 'b106;
														}
													}
													v891 = bic_r(v863, v273);
													v892 = any(&v891);
													if v892 {
														v895 = bsl_r(v891, add_r(v849, splat(1u32 as u32)), v849);
														(v848, v849, v850) = (v891, v895, v890);
														continue 'l51;
													} else {
														v853 = v890;
														break 'b66;
													}
												} else {
													v853 = v850;
													break 'b66;
												}
											} else {
												v853 = v850;
												break 'b66;
											}
										}
										'b84: {
											v855 = ceq_r(v853, splat(0u32 as u32));
											v856 = and_r(v274, v855);
											v857 = bic_r(v274, v856);
											v858 = bic_r(v857, v273);
											v859 = any(&v858);
											if v859 {
												v902 = (((v101.wrapping_add((((5u32.wrapping_add(v840) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v903 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v858, v87, v902);
												v904 = (words2(v853)[first(&v858)] as u32);
												v905 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v858, splat64(v903 as u64), v904);
												v907 = ceq_r(v905, splat(4294967295u32 as u32));
												v908 = and_r(v858, v907);
												v909 = bic_r(v858, v907);
												v911 = bsl_r(v909, v905, bsl_r(v908, splat(268435455u32 as u32), v841));
												(v917, v918, v919, v920) = (v858, splat(0u32 as u32), v911, v842);
												'l83: loop {
													v921 = any(&v917);
													if v921 {
														v924 = clt_r(v918, splat(v168 as u32));
														v925 = and_r(v917, v924);
														v926 = any(&v925);
														if v926 {
															'b130: {
																v929 = i734b03411fc23de9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v925, splat64(v87 as u64), splat64(v148 as u64), splat64(v151 as u64), splat64(v154 as u64), splat64(v157 as u64), v169, splat64(v160 as u64), splat64(v163 as u64), v918, v164, v166);
																v930 = ceq_r(v929, splat(4294967295u32 as u32));
																v931 = v930;
																v932 = bic_r(v925, v931);
																v933 = any(&v932);
																if v933 {
																	v936 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v932, splat64(v148 as u64), splat64(v157 as u64), splat64(v160 as u64), v918, v164);
																	v938 = bsl_r(v932, cne_r(v936, splat(v840 as u32)), v930);
																	v941 = v938;
																	break 'b130;
																} else {
																	v941 = v930;
																	break 'b130;
																}
															}
															'b146: {
																v942 = v941;
																v943 = bic_r(v925, v942);
																v944 = any(&v943);
																if v944 {
																	v946 = (words2(v929)[first(&v943)] as u32);
																	v947 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v943, v163, v946);
																	v949 = bsl_r(v943, splat(if ((v947 == 0u32)) { u32::MAX } else { 0 }), v941);
																	v952 = v949;
																	break 'b146;
																} else {
																	v952 = v941;
																	break 'b146;
																}
															}
															'b166: {
																v953 = v952;
																v954 = and_r(v925, v953);
																v955 = bic_r(v925, v954);
																v956 = bic_r(v955, v273);
																v957 = any(&v956);
																if v957 {
																	v962 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v929), splat(3u32 as u32))));
																	{ let i = words2(v962); stj_u32(v956, v919, |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v967 = cne_r(v919, splat(268435455u32 as u32));
																	v968 = and_r(v956, v967);
																	v969 = any(&v968);
																	if v969 {
																		v977 = (words2(v929)[first(&v968)] as u32);
																		v978 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v968, v163, v977);
																		v980 = bsl_r(v968, add_r(v919, splat(v978 as u32)), v919);
																		v981 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v968, v163, v977);
																		v984 = bsl_w(v968, add64(v920, splat64(((v981 as u64)) as u64)), v920);
																		(v972, v973) = (v980, v984);
																		break 'b166;
																	} else {
																		(v972, v973) = (v919, v920);
																		break 'b166;
																	}
																} else {
																	(v972, v973) = (v919, v920);
																	break 'b166;
																}
															}
															v974 = bic_r(v925, v273);
															v975 = any(&v974);
															if v975 {
																v988 = bsl_r(v974, add_r(v918, splat(1u32 as u32)), v918);
																(v917, v918, v919, v920) = (v974, v988, v972, v973);
																continue 'l83;
															} else {
																(v914, v915) = (v911, v973);
																break 'b84;
															}
														} else {
															(v914, v915) = (v911, v920);
															break 'b84;
														}
													} else {
														(v914, v915) = (v911, v920);
														break 'b84;
													}
												}
											} else {
												(v914, v915) = (v841, v842);
												break 'b84;
											}
										}
										if v275 {
											v991 = v840.wrapping_add(1u32);
											if v275 {
												if ((v991 < 8u32)) {
													(v840, v841, v842) = (v991, v914, v915);
													continue 'l47;
												} else {
													v844 = v915;
													break 'b48;
												}
											} else {
												v844 = v915;
												break 'b48;
											}
										} else {
											v844 = v915;
											break 'b48;
										}
									}
								}
							} else {
								v844 = splat64(0u64 as u64);
								break 'b48;
							}
						}
						if v275 {
							(v1001, v1002, v1003, v1004, v1005) = (v274, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v206 as u32));
							'l60: loop {
								'b79: {
									v1006 = any(&v1001);
									if v1006 {
										v1011 = clt_r(v1002, splat(v168 as u32));
										v1012 = and_r(v1001, v1011);
										v1013 = any(&v1012);
										if v1013 {
											'b99: {
												v1016 = (words2(v1002)[first(&v1012)] as u32);
												v1017 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1012, v148, v157, v160, v1016, v164, v166);
												v1018 = (v1017 == 4294967295u32);
												if v1018 {
													v1026 = splat(if v1018 { u32::MAX } else { 0 });
													break 'b99;
												} else {
													v1022 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1012, v148, v157, v160, v1016, v164);
													v1024 = bsl_r(v1012, ceq_r(v1022, R([vdupq_n_u32(0); 2])), splat(if v1018 { u32::MAX } else { 0 }));
													v1026 = v1024;
													break 'b99;
												}
											}
											'b124: {
												v1027 = v1026;
												v1028 = and_r(v1012, v1027);
												v1029 = bic_r(v1012, v1028);
												v1030 = bic_r(v1029, v273);
												v1031 = any(&v1030);
												if v1031 {
													v1034 = (((v160.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v1035 = bsl_r(v1030, splat(v1034 as u32), v1003);
													v1040 = bsl_r(v1030, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1035, v1002), splat(3u32 as u32)))), v1004);
													v1042 = add64(splat64(v160 as u64), cat_w(v1040, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v1040); stj_u32(v1030, orr_r(splat(1610612736u32 as u32), v1005), |j| ((0u64.wrapping_add((v160 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v1046 = bsl_r(v1030, add_r(v1005, splat(1u32 as u32)), v1005);
													(v1049, v1050, v1051) = (v1035, v1040, v1046);
													break 'b124;
												} else {
													(v1049, v1050, v1051) = (v1003, v1004, v1005);
													break 'b124;
												}
											}
											v1052 = bic_r(v1012, v273);
											v1053 = any(&v1052);
											if v1053 {
												v1056 = bsl_r(v1052, add_r(v1002, splat(1u32 as u32)), v1002);
												(v1001, v1002, v1003, v1004, v1005) = (v1052, v1056, v1049, v1050, v1051);
												continue 'l60;
											} else {
												v1008 = v1051;
												break 'b79;
											}
										} else {
											v1008 = v1005;
											break 'b79;
										}
									} else {
										v1008 = v1005;
										break 'b79;
									}
								}
								if v275 {
									'b114: {
										(((v256.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v1008)[last(&v274)] as u32));
										if v275 {
											(v1063, v1064, v1065, v1066, v1067) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v844);
											'l113: loop {
												(v1073, v1074, v1075) = (v274, splat(0u32 as u32), splat(0u32 as u32));
												'l125: loop {
													'b142: {
														v1076 = any(&v1073);
														if v1076 {
															v1087 = clt_r(v1074, splat(v168 as u32));
															v1088 = and_r(v1073, v1087);
															v1089 = any(&v1088);
															if v1089 {
																'b157: {
																	v1092 = (words2(v1074)[first(&v1088)] as u32);
																	v1093 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1088, v148, v157, v160, v1092, v164, v166);
																	v1094 = (v1093 == v1063);
																	if v1094 {
																		v1097 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1088, v148, v157, v160, v1092, v164);
																		v1099 = bsl_r(v1088, ceq_r(v1097, R([vdupq_n_u32(0); 2])), splat(if v1094 { u32::MAX } else { 0 }));
																		v1102 = v1099;
																		break 'b157;
																	} else {
																		v1102 = splat(if v1094 { u32::MAX } else { 0 });
																		break 'b157;
																	}
																}
																v1103 = v1102;
																v1104 = and_r(v1088, v1103);
																v1106 = bsl_r(v1104, add_r(v1075, splat(1u32 as u32)), v1075);
																v1107 = bic_r(v1088, v273);
																v1108 = any(&v1107);
																if v1108 {
																	v1111 = bsl_r(v1107, add_r(v1074, splat(1u32 as u32)), v1074);
																	(v1073, v1074, v1075) = (v1107, v1111, v1106);
																	continue 'l125;
																} else {
																	v1078 = v1106;
																	break 'b142;
																}
															} else {
																v1078 = v1075;
																break 'b142;
															}
														} else {
															v1078 = v1075;
															break 'b142;
														}
													}
													'b159: {
														v1080 = ceq_r(v1078, splat(0u32 as u32));
														v1081 = and_r(v274, v1080);
														v1082 = bic_r(v274, v1081);
														v1083 = bic_r(v1082, v273);
														v1084 = any(&v1083);
														if v1084 {
															v1118 = (((v101.wrapping_add((((5u32.wrapping_add(v1063) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v1119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, v87, v1118);
															v1120 = (words2(v1078)[first(&v1083)] as u32);
															v1121 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, splat64(v1119 as u64), v1120);
															v1123 = ceq_r(v1121, splat(4294967295u32 as u32));
															v1124 = and_r(v1083, v1123);
															v1125 = bic_r(v1083, v1123);
															v1127 = bsl_r(v1125, v1121, bsl_r(v1124, splat(268435455u32 as u32), v1064));
															(v1135, v1136, v1137, v1138, v1139, v1140) = (v1083, splat(0u32 as u32), v1065, v1066, v1127, v1067);
															'l158: loop {
																v1141 = any(&v1135);
																if v1141 {
																	v1144 = clt_r(v1136, splat(v168 as u32));
																	v1145 = and_r(v1135, v1144);
																	v1146 = any(&v1145);
																	if v1146 {
																		'b199: {
																			v1149 = (words2(v1136)[first(&v1145)] as u32);
																			v1150 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1145, v148, v157, v160, v1149, v164, v166);
																			v1151 = (v1150 != v1063);
																			if v1151 {
																				v1158 = splat(if v1151 { u32::MAX } else { 0 });
																				break 'b199;
																			} else {
																				v1155 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1145, v148, v157, v160, v1149, v164);
																				v1156 = bsl_r(v1145, v1155, splat(if v1151 { u32::MAX } else { 0 }));
																				v1158 = v1156;
																				break 'b199;
																			}
																		}
																		'b210: {
																			v1159 = v1158;
																			v1160 = and_r(v1145, v1159);
																			v1161 = bic_r(v1145, v1160);
																			v1162 = bic_r(v1161, v273);
																			v1163 = any(&v1162);
																			if v1163 {
																				v1166 = (((v160.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1167 = bsl_r(v1162, splat(v1166 as u32), v1137);
																				v1172 = bsl_r(v1162, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1167, v1136), splat(3u32 as u32)))), v1138);
																				v1174 = add64(splat64(v160 as u64), cat_w(v1172, R([vdupq_n_u32(0); 2])));
																				{ let i = words2(v1172); stj_u32(v1162, orr_r(splat(1610612736u32 as u32), v1139), |j| ((0u64.wrapping_add((v160 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1178 = cne_r(v1139, splat(268435455u32 as u32));
																				v1179 = and_r(v1162, v1178);
																				v1181 = bsl_r(v1179, add_r(v1139, splat(1u32 as u32)), v1139);
																				v1183 = bsl_w(v1179, add64(v1140, splat64(1u64 as u64)), v1140);
																				(v1186, v1187, v1188, v1189) = (v1167, v1172, v1181, v1183);
																				break 'b210;
																			} else {
																				(v1186, v1187, v1188, v1189) = (v1137, v1138, v1139, v1140);
																				break 'b210;
																			}
																		}
																		v1190 = bic_r(v1145, v273);
																		v1191 = any(&v1190);
																		if v1191 {
																			v1194 = bsl_r(v1190, add_r(v1136, splat(1u32 as u32)), v1136);
																			(v1135, v1136, v1137, v1138, v1139, v1140) = (v1190, v1194, v1186, v1187, v1188, v1189);
																			continue 'l158;
																		} else {
																			(v1130, v1131, v1132, v1133) = (v1127, v1186, v1187, v1189);
																			break 'b159;
																		}
																	} else {
																		(v1130, v1131, v1132, v1133) = (v1127, v1137, v1138, v1140);
																		break 'b159;
																	}
																} else {
																	(v1130, v1131, v1132, v1133) = (v1127, v1137, v1138, v1140);
																	break 'b159;
																}
															}
														} else {
															(v1130, v1131, v1132, v1133) = (v1064, v1065, v1066, v1067);
															break 'b159;
														}
													}
													if v275 {
														v1197 = v1063.wrapping_add(1u32);
														if v275 {
															if ((v1197 < 8u32)) {
																(v1063, v1064, v1065, v1066, v1067) = (v1197, v1130, v1131, v1132, v1133);
																continue 'l113;
															} else {
																v1069 = v1133;
																break 'b114;
															}
														} else {
															v1069 = v1133;
															break 'b114;
														}
													} else {
														v1069 = v1133;
														break 'b114;
													}
												}
											}
										} else {
											v1069 = v844;
											break 'b114;
										}
									}
									if v275 {
										v1205 = v256.wrapping_add(344u64);
										v1206 = (((v1205 as u64)) as *const u64).read_unaligned();
										(((v1205 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1206 as u64), v1069))[last(&v274)] as u64));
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

/// `k0_pass_docs_items_inner`, called.
pub(super) unsafe fn ic08b0acbf37b0950(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v145: u32;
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
								v145 = i44fec3dbcf7f9029(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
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

/// `wv_holds`, called.
pub(super) unsafe fn ic0c7d57b7b5fbf5f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	'b5: {
		v2 = k;
		v16 = (l64(a0)[first(&v2)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v2)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			v33 = i127e7f28ea9ded6d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
			v35 = i127e7f28ea9ded6d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
			v39 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v40 = and_r(v39, splat(255u32 as u32));
			v42 = ceq_r(v40, splat(0u32 as u32));
			v43 = and_r(v2, v42);
			v44 = eq64(v33, v35);
			v45 = bic_r(v2, v43);
			v46 = any(&v45);
			if v46 {
				v53 = ceq_r(v40, splat(1u32 as u32));
				v54 = and_r(v45, v53);
				v56 = bsl_r(v54, ne64(v33, v35), v44);
				v57 = orr_r(v43, v54);
				v58 = bic_r(v45, v57);
				v59 = any(&v58);
				if v59 {
					v63 = ceq_r(v40, splat(2u32 as u32));
					v64 = and_r(v58, v63);
					v66 = bsl_r(v64, lt64s(v33, v35), v56);
					v67 = orr_r(v57, v64);
					v68 = bic_r(v58, v67);
					v70 = ceq_r(v40, splat(3u32 as u32));
					v71 = and_r(v68, v70);
					v73 = bsl_r(v71, ge64s(v35, v33), v66);
					v74 = orr_r(v67, v71);
					v75 = bic_r(v68, v74);
					v77 = ceq_r(v40, splat(4u32 as u32));
					v78 = and_r(v75, v77);
					v80 = bsl_r(v78, lt64s(v35, v33), v73);
					v81 = orr_r(v74, v78);
					v82 = bic_r(v75, v81);
					v84 = bsl_r(v82, ge64s(v33, v35), v80);
					v50 = v84;
					break 'b5;
				} else {
					v50 = v56;
					break 'b5;
				}
			} else {
				v50 = v44;
				break 'b5;
			}
		} else {
			v48 = ieff8bc8a9fa6db1b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, v20, a2, v25, a4, a5);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `consolidate_xpasses_inner`, called.
pub(super) unsafe fn ic100fe05861357ee(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<4>;
	let mut v166: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: u32;
	let mut v217: bool;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v232: R<4>;
	let mut v236: R<4>;
	let mut v239: R<4>;
	let mut v240: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<4>;
	let mut v257: u64;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: bool;
	let mut v270: R<4>;
	let mut v274: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v281: R<4>;
	let mut v285: R<4>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 100352);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v66, v69, true);
				v114 = fla(cx.fp as u64 + 102912, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v99, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 37632, 104);
				v143 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 83456, 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 40960, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v172 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v99);
				v176 = lda_u32(add64(v170, splat64(24u64 as u64)), v99);
				v178 = clt_r(v176, v174);
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, splat(0u32 as u32), v174);
				v182 = clt_r(v80, v180);
				v183 = and_r(v99, v182);
				v184 = bic_r(v99, v182);
				v185 = any(&v183);
				if v185 {
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v183, 64);
					v188 = fla(cx.fp as u64 + 85504, 16);
					v189 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v183, v189, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v191 = fla(cx.fp as u64 + 85512, 16);
					v192 = fla(cx.fp as u64 + 83480, 64);
					v193 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v183, v193, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v195 = fla(cx.fp as u64 + 85516, 16);
					v196 = fla(cx.fp as u64 + 83500, 64);
					v197 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v183, v197, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v199 = fla(cx.fp as u64 + 86016, 16);
					cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v183, 16);
					v201 = fla(cx.fp as u64 + 44544, 16);
					cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v183, 16);
					v203 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v204 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v205 = fla(cx.fp as u64 + 33296, 64);
					v206 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
					v207 = fla(cx.fp as u64 + 33300, 64);
					v208 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v183, 64);
					v210 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v212 = lda_u32(add64(v210, splat64(0u64 as u64)), v183);
					v213 = (((cx.fp as u64 + 33296).wrapping_add(first(&v183) as u64 * 64)) as *const u32).read_unaligned();
					i2d5bd1a203fa3da2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v183, v201, v203, 24u32, v204, v213, v208, v212, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v217 = any(&v184);
			if v217 {
				'b24: {
					v219 = fla(cx.fp as u64 + 54016, 472);
					v220 = (l64(v111)[first(&v184)] as u64);
					v222 = eq64(v111, splat64(v220 as u64));
					v223 = bic_r(v184, v222);
					v225 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
					v226 = bic_r(v184, v225);
					v227 = orr_r(v223, v226);
					v228 = any(&v227);
					if v228 {
						ib845d93f09488f9d(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v111, splat64(v140 as u64));
						v232 = fla(cx.fp as u64 + 120320, 472);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v184, 472);
						break 'b24;
					} else {
						i893f1b1fb5a7da85(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v220, v140);
						v236 = fla(cx.fp as u64 + 120320, 472);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v184, 472);
						break 'b24;
					}
				}
				'b27: {
					v239 = fla(cx.fp as u64 + 45056, 280);
					v240 = (l64(v141)[first(&v184)] as u64);
					v242 = eq64(v141, splat64(v240 as u64));
					v243 = bic_r(v184, v242);
					v244 = (l64(v219)[first(&v184)] as u64);
					v246 = eq64(v219, splat64(v244 as u64));
					v247 = bic_r(v184, v246);
					v248 = orr_r(v243, v247);
					v249 = orr_r(v248, v226);
					v250 = any(&v249);
					if v250 {
						id50502d03de48862(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v141, v219, splat64(v140 as u64));
						v253 = fla(cx.fp as u64 + 111104, 280);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v184, 280);
						break 'b27;
					} else {
						i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v240, v244, v140);
						v257 = (cx.fp as u64 + 111104);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v257 as u64); 8], &v184, 280);
						break 'b27;
					}
				}
				'b30: {
					v260 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v261 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
					v262 = fla(cx.fp as u64 + 37656, 104);
					v263 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v264 = fla(cx.fp as u64 + 37660, 104);
					v265 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v266 = fla(cx.fp as u64 + 69120, 216);
					v267 = any(&v223);
					if v267 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v111);
						v270 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b30;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v220);
						v274 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b30;
					}
				}
				'b33: {
					v277 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
					v278 = fla(cx.fp as u64 + 76032, 216);
					if v267 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v111);
						v281 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b33;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v220);
						v285 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v184, 216);
						break 'b33;
					}
				}
				v289 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v290 = add_r(v277, v289);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v184, 64);
				v292 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v294 = lda_u32(add64(v292, splat64(4u64 as u64)), v184);
				v295 = mul_r(v290, v294);
				i1a80e4d6cfa26a57(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v184, v239, v260, 32u32, v261, v263, v265, v295, sub_r(v80, v180));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

