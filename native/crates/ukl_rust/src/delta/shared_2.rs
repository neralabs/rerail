//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i04d307a2d9573da2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v196: R<2>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v217: bool;
	let mut v224: R<2>;
	let mut v236: u64;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v229: R<2>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: bool;
	let mut v257: u32;
	let mut v258: bool;
	let mut v261: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v267: bool;
	let mut v276: R<2>;
	let mut v278: u32;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v304: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v867: bool;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v311: R<2>;
	let mut v312: u32;
	let mut v313: u64;
	let mut v315: u32;
	let mut v316: bool;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v346: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v869: R<4>;
	let mut v328: R<2>;
	let mut v322: u32;
	let mut v324: R<2>;
	let mut v355: u32;
	let mut v356: R<2>;
	let mut v357: u32;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v348: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v870: R<2>;
	let mut v871: bool;
	let mut v331: u32;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: u32;
	let mut v373: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v884: bool;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v430: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v886: R<2>;
	let mut v1037: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v435: bool;
	let mut v431: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: bool;
	let mut v887: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: bool;
	let mut v1039: R<2>;
	let mut v387: u32;
	let mut v393: u32;
	let mut v394: bool;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v908: R<2>;
	let mut v910: R<2>;
	let mut v913: R<2>;
	let mut v932: R<2>;
	let mut v936: R<2>;
	let mut v937: R<4>;
	let mut v938: u32;
	let mut v939: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v945: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<4>;
	let mut v948: R<2>;
	let mut v949: R<4>;
	let mut v1049: u32;
	let mut v1050: u32;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v437: R<2>;
	let mut v439: R<2>;
	let mut v440: u32;
	let mut v442: u32;
	let mut v444: u32;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: bool;
	let mut v956: bool;
	let mut v950: bool;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1055: bool;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<4>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v414: u32;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v466: bool;
	let mut v918: u32;
	let mut v919: u32;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v1027: R<2>;
	let mut v1063: R<2>;
	let mut v1064: bool;
	let mut v1096: bool;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: bool;
	let mut v1083: R<2>;
	let mut v1067: u32;
	let mut v1068: R<2>;
	let mut v1073: R<2>;
	let mut v1075: R<4>;
	let mut v1079: R<2>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1105: bool;
	let mut v1098: R<4>;
	let mut v425: R<2>;
	let mut v480: u32;
	let mut v482: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v489: u32;
	let mut v494: u32;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v500: u32;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v929: R<2>;
	let mut v971: R<2>;
	let mut v973: R<2>;
	let mut v976: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1099: R<2>;
	let mut v1100: bool;
	let mut v509: bool;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: bool;
	let mut v1113: bool;
	let mut v1248: u64;
	let mut v1249: u64;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v605: R<2>;
	let mut v606: u64;
	let mut v609: R<2>;
	let mut v612: R<2>;
	let mut v981: u32;
	let mut v982: u32;
	let mut v984: R<2>;
	let mut v987: R<2>;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: bool;
	let mut v1115: R<2>;
	let mut v524: u32;
	let mut v525: u32;
	let mut v526: u32;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v992: bool;
	let mut v1130: u32;
	let mut v1131: u32;
	let mut v1132: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1135: bool;
	let mut v1116: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v531: bool;
	let mut v595: R<2>;
	let mut v617: u64;
	let mut v618: bool;
	let mut v997: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v1007: R<2>;
	let mut v1008: R<4>;
	let mut v1138: u32;
	let mut v1139: bool;
	let mut v1141: R<2>;
	let mut v1144: R<2>;
	let mut v1156: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<4>;
	let mut v1162: u32;
	let mut v1163: R<2>;
	let mut v1165: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1169: R<2>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1183: R<4>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<4>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v622: R<2>;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1015: R<2>;
	let mut v1016: u32;
	let mut v1019: R<4>;
	let mut v1009: R<2>;
	let mut v1010: bool;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1150: bool;
	let mut v1184: bool;
	let mut v1176: bool;
	let mut v591: R<2>;
	let mut v549: u32;
	let mut v550: u64;
	let mut v552: u32;
	let mut v553: bool;
	let mut v554: R<2>;
	let mut v555: bool;
	let mut v625: u32;
	let mut v626: u64;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v1023: R<2>;
	let mut v1153: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: bool;
	let mut v1245: R<2>;
	let mut v559: u32;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v562: R<2>;
	let mut v631: bool;
	let mut v1192: u32;
	let mut v1193: u32;
	let mut v1194: R<2>;
	let mut v1195: R<2>;
	let mut v1196: R<2>;
	let mut v1197: bool;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v1200: u32;
	let mut v1201: bool;
	let mut v1202: R<2>;
	let mut v1205: R<2>;
	let mut v568: bool;
	let mut v650: R<2>;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v633: R<2>;
	let mut v636: u32;
	let mut v641: u32;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v659: R<2>;
	let mut v671: bool;
	let mut v1213: u32;
	let mut v1214: R<2>;
	let mut v1219: R<2>;
	let mut v1221: R<4>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1228: R<2>;
	let mut v1230: R<4>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<4>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v576: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v1237: R<2>;
	let mut v1238: bool;
	let mut v683: u32;
	let mut v685: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: u32;
	let mut v692: u32;
	let mut v697: u32;
	let mut v698: R<2>;
	let mut v699: u32;
	let mut v703: u32;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v1241: R<2>;
	let mut v713: bool;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: bool;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v729: u32;
	let mut v730: u32;
	let mut v731: u32;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v736: bool;
	let mut v854: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v850: R<2>;
	let mut v749: u32;
	let mut v750: u32;
	let mut v751: R<2>;
	let mut v752: u32;
	let mut v753: u32;
	let mut v755: R<2>;
	let mut v760: u32;
	let mut v761: u64;
	let mut v763: u32;
	let mut v764: bool;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v770: u32;
	let mut v771: R<2>;
	let mut v775: R<2>;
	let mut v773: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: bool;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: bool;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v786: R<2>;
	let mut v788: R<4>;
	let mut v791: R<2>;
	let mut v795: R<2>;
	let mut v799: R<2>;
	let mut v801: R<4>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v837: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v822: R<2>;
	let mut v826: R<2>;
	let mut v828: R<2>;
	let mut v846: R<2>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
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
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = (cx.fp as u64).wrapping_add(24064);
				i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
				v186 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
				core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
				(v191, v192, v193) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v194 = any(&v191);
						if v194 {
							v207 = clt_r(v192, splat(v176 as u32));
							v208 = and_r(v191, v207);
							v209 = any(&v208);
							if v209 {
								'b25: {
									v212 = (words2(v192)[first(&v208) & 7] as u32);
									v213 = id225a08757135544(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									if ((v213 != 4294967295u32)) {
										v217 = i1d8d53b7bca02631(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
										if v217 {
											v221 = bsl_r(v208, add_r(v193, splat(1u32 as u32)), v193);
											v224 = v221;
											break 'b25;
										} else {
											v224 = v193;
											break 'b25;
										}
									} else {
										v224 = v193;
										break 'b25;
									}
								}
								v225 = bic_r(v208, v149);
								v226 = any(&v225);
								if v226 {
									v229 = bsl_r(v225, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v225, v229, v224);
									continue 'l13;
								} else {
									v196 = v224;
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
						v198 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v236 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 2])))[first(&v203) & 7] as u64);
							v237 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v236);
							v239 = bsl_r(v203, splat(if ((!v237)) { u32::MAX } else { 0 }), v201);
							v242 = v239;
							break 'b26;
						} else {
							v242 = v201;
							break 'b26;
						}
					}
					v243 = v242;
					v244 = and_r(v150, v243);
					v245 = orr_r(v149, v244);
					v246 = bic_r(v150, v245);
					v247 = any(&v246);
					if v247 {
						'b33: {
							v249 = (((v178 as u64)) as *const u32).read_unaligned();
							v250 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v246, v87, v249);
							v252 = (((v250.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v253 = (v252 != 0u32);
							if v253 {
								v257 = (((v250.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v258 = (v257 == 0u32);
								v261 = v258;
								break 'b33;
							} else {
								v261 = v253;
								break 'b33;
							}
						}
						'b38: {
							if v261 {
								'b40: {
									if v247 {
										(v269, v270, v271, v272, v273, v274) = (v246, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l39: loop {
											'b48: {
												v276 = add_r(splat(v174.wrapping_mul(8u32) as u32), v270);
												v278 = (((base_on(&v269, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v281 = add_r(add_r(splat(v278 as u32), mul_r(splat(128u32 as u32), v276)), splat(8u32 as u32));
												v284 = ld_u32(base_on(&v269, 0u64.wrapping_add((v165 as u64))), ix_on(v269, v281), 1);
												v286 = bsl_r(v269, cne_r(v284, splat(0u32 as u32)), v271);
												v287 = (words2(v286)[first(&v269) & 7] != 0);
												if ((!v287)) {
													(v297, v298, v299) = (v272, v273, v274);
													break 'b48;
												} else {
													v304 = any(&v269);
													if v304 {
														v306 = bsl_r(v269, splat(if true { u32::MAX } else { 0 }), v272);
														v307 = add_r(splat(5u32 as u32), v270);
														v311 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v269, v307), 4);
														v312 = (words2(v311)[first(&v269) & 7] as u32);
														v313 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v269, v87, v312);
														v315 = (((v313.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v316 = (v315 == 810440018u32);
														v317 = bsl_r(v269, splat(if v316 { u32::MAX } else { 0 }), v273);
														v318 = v316;
														if v318 {
															v322 = (((v313.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v324 = bsl_r(v269, add_r(v274, splat(v322 as u32)), v274);
															(v297, v298, v299) = (v306, v317, v324);
															break 'b48;
														} else {
															(v297, v298, v299) = (v306, v317, v274);
															break 'b48;
														}
													} else {
														(v297, v298, v299) = (v272, v273, v274);
														break 'b48;
													}
												}
											}
											v300 = bic_r(v269, v245);
											v301 = any(&v300);
											if v301 {
												v328 = bsl_r(v300, add_r(v270, splat(1u32 as u32)), v270);
												if v301 {
													v331 = (words2(v328)[first(&v300) & 7] as u32);
													if ((v331 < 8u32)) {
														(v269, v270, v271, v272, v273, v274) = (v300, v328, v286, v297, v298, v299);
														continue 'l39;
													} else {
														(v290, v291) = (v299, v297);
														break 'b40;
													}
												} else {
													(v290, v291) = (v299, v297);
													break 'b40;
												}
											} else {
												(v290, v291) = (v299, v297);
												break 'b40;
											}
										}
									} else {
										(v290, v291) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b40;
									}
								}
								v292 = bic_r(v246, v245);
								v293 = any(&v292);
								if v293 {
									(v339, v340, v341, v342, v343, v344, v345) = (v292, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v290);
									'l51: loop {
										'b67: {
											v346 = any(&v339);
											if v346 {
												v355 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v356 = bsl_r(v339, splat(v355 as u32), v341);
												v357 = v355;
												v359 = clt_r(v340, splat(v357 as u32));
												v360 = and_r(v339, v359);
												v361 = any(&v360);
												if v361 {
													'b80: {
														v364 = mul_r(splat(8u32 as u32), v340);
														v367 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v364, splat(4u32 as u32))));
														v370 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v360, v367), 1);
														v371 = bsl_r(v360, v370, v342);
														v372 = (words2(v371)[first(&v360) & 7] as u32);
														v373 = (v372 != 4294967295u32);
														if v373 {
															v378 = bsl_r(v360, splat(if ((v372.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v373 { u32::MAX } else { 0 }));
															v381 = v378;
															break 'b80;
														} else {
															v381 = splat(if v373 { u32::MAX } else { 0 });
															break 'b80;
														}
													}
													'b99: {
														v382 = v381;
														v383 = and_r(v360, v382);
														v384 = any(&v383);
														if v384 {
															v387 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v393 = (((v165.wrapping_add(((v387.wrapping_add(128u32.wrapping_mul(v372)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v394 = (v393 != 0u32);
															v395 = bsl_r(v383, splat(if v394 { u32::MAX } else { 0 }), v343);
															v396 = v394;
															v397 = bsl_r(v383, splat(if v396 { u32::MAX } else { 0 }), v381);
															(v400, v401) = (v397, v395);
															break 'b99;
														} else {
															(v400, v401) = (v381, v343);
															break 'b99;
														}
													}
													'b123: {
														v402 = v400;
														v403 = and_r(v360, v402);
														v404 = any(&v403);
														if v404 {
															v408 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v364, splat(2u32 as u32))));
															v411 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v403, v408), 1);
															v412 = bsl_r(v403, v411, v344);
															v413 = (words2(v412)[first(&v403) & 7] as u32);
															v414 = iaeae111b8cfbfd78(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v403, v87, v413);
															v416 = bsl_r(v403, add_r(v345, splat(v414 as u32)), v345);
															(v419, v420) = (v412, v416);
															break 'b123;
														} else {
															(v419, v420) = (v344, v345);
															break 'b123;
														}
													}
													v421 = bic_r(v360, v245);
													v422 = any(&v421);
													if v422 {
														v425 = bsl_r(v421, add_r(v340, splat(1u32 as u32)), v340);
														(v339, v340, v341, v342, v343, v344, v345) = (v421, v425, v356, v371, v401, v419, v420);
														continue 'l51;
													} else {
														v348 = v420;
														break 'b67;
													}
												} else {
													v348 = v345;
													break 'b67;
												}
											} else {
												v348 = v345;
												break 'b67;
											}
										}
										'b82: {
											v349 = bic_r(v292, v245);
											v350 = v291;
											v351 = and_r(v349, v350);
											v352 = any(&v351);
											if v352 {
												(v433, v434) = (v351, splat(16u32 as u32));
												'l81: loop {
													'b102: {
														v435 = any(&v433);
														if v435 {
															v448 = clt_r(v434, mul_r(splat(2u32 as u32), v348));
															v449 = and_r(v433, v448);
															v450 = any(&v449);
															if v450 {
																v454 = bsl_r(v449, mul_r(v434, splat(2u32 as u32)), v434);
																v455 = bic_r(v449, v245);
																(v433, v434) = (v455, v454);
																continue 'l81;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v437 = bic_r(v351, v245);
													v439 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v434));
													v440 = (words2(v439)[first(&v437) & 7] as u32);
													v442 = v440.wrapping_add(4u32).wrapping_add(160u32);
													v444 = (((base_on(&v437, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v458, v459, v460, v461, v462, v463, v464, v465) = (v437, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v442 as u32));
													'l112: loop {
														'b139: {
															v466 = any(&v458);
															if v466 {
																v474 = clt_r(v459, splat(v444 as u32));
																v475 = and_r(v458, v474);
																v476 = any(&v475);
																if v476 {
																	v480 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v482 = add_r(splat(v480 as u32), mul_r(splat(4u32 as u32), v459));
																	v485 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v475, v482), 1);
																	v486 = bsl_r(v475, v485, v460);
																	v487 = (words2(v486)[first(&v475) & 7] as u32);
																	v489 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v494 = (((v156.wrapping_add(((v489.wrapping_add(4u32.wrapping_mul(v487)) as u64))) as u64)) as *const u32).read_unaligned();
																	v495 = bsl_r(v475, splat(v494 as u32), v461);
																	v496 = v494;
																	v500 = (((v156.wrapping_add(((v496.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v503, v504, v505, v506, v507, v508) = (v475, splat(1u32 as u32), v462, v463, v464, v465);
																	'l147: loop {
																		'b164: {
																			v509 = any(&v503);
																			if v509 {
																				v519 = clt_r(v504, splat(v500 as u32));
																				v520 = and_r(v503, v519);
																				v521 = any(&v520);
																				if v521 {
																					'b182: {
																						v524 = (words2(v459)[first(&v520) & 7] as u32);
																						v525 = (words2(v504)[first(&v520) & 7] as u32);
																						v526 = ied6ae6f1ee149409(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525);
																						if ((v526 == 0u32)) {
																							(v536, v537, v538, v539) = (v505, v506, v507, v508);
																							break 'b182;
																						} else {
																							v531 = i8809b47811128625(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525, v526);
																							if ((!v531)) {
																								(v536, v537, v538, v539) = (v505, v506, v507, v508);
																								break 'b182;
																							} else {
																								if v521 {
																									'b212: {
																										v549 = (((v101.wrapping_add((((5u32.wrapping_add(((v526.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v550 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v87, v549);
																										v552 = (((v550.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										v553 = (v552 == 810440018u32);
																										v554 = bsl_r(v520, splat(if v553 { u32::MAX } else { 0 }), v505);
																										v555 = v553;
																										if v555 {
																											v559 = (((v550.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v560 = bsl_r(v520, splat(v559 as u32), v506);
																											v564 = v560;
																											break 'b212;
																										} else {
																											v562 = bsl_r(v520, splat(0u32 as u32), v506);
																											v564 = v562;
																											break 'b212;
																										}
																									}
																									(v566, v567) = (v520, splat(16u32 as u32));
																									'l217: loop {
																										'b231: {
																											v568 = any(&v566);
																											if v568 {
																												v580 = clt_r(v567, mul_r(splat(2u32 as u32), v564));
																												v581 = and_r(v566, v580);
																												v582 = any(&v581);
																												if v582 {
																													v586 = bsl_r(v581, mul_r(v567, splat(2u32 as u32)), v567);
																													v587 = bic_r(v581, v245);
																													(v566, v567) = (v587, v586);
																													continue 'l217;
																												} else {
																													break 'b231;
																												}
																											} else {
																												break 'b231;
																											}
																										}
																										v570 = bic_r(v520, v245);
																										v572 = bsl_r(v570, add_r(v507, splat(1u32 as u32)), v507);
																										v576 = bsl_r(v570, add_r(v508, mul_r(splat(4u32 as u32), add_r(v567, v564))), v508);
																										(v536, v537, v538, v539) = (v554, v564, v572, v576);
																										break 'b182;
																									}
																								} else {
																									(v536, v537, v538, v539) = (v505, v506, v507, v508);
																									break 'b182;
																								}
																							}
																						}
																					}
																					v540 = bic_r(v520, v245);
																					v541 = any(&v540);
																					if v541 {
																						v591 = bsl_r(v540, add_r(v504, splat(1u32 as u32)), v504);
																						(v503, v504, v505, v506, v507, v508) = (v540, v591, v536, v537, v538, v539);
																						continue 'l147;
																					} else {
																						(v511, v512, v513, v514) = (v536, v537, v538, v539);
																						break 'b164;
																					}
																				} else {
																					(v511, v512, v513, v514) = (v505, v506, v507, v508);
																					break 'b164;
																				}
																			} else {
																				(v511, v512, v513, v514) = (v505, v506, v507, v508);
																				break 'b164;
																			}
																		}
																		v515 = bic_r(v475, v245);
																		v516 = any(&v515);
																		if v516 {
																			v595 = bsl_r(v515, add_r(v459, splat(1u32 as u32)), v459);
																			(v458, v459, v460, v461, v462, v463, v464, v465) = (v515, v595, v486, v495, v511, v512, v513, v514);
																			continue 'l112;
																		} else {
																			(v468, v469) = (v513, v514);
																			break 'b139;
																		}
																	}
																} else {
																	(v468, v469) = (v464, v465);
																	break 'b139;
																}
															} else {
																(v468, v469) = (v464, v465);
																break 'b139;
															}
														}
														v470 = bic_r(v437, v245);
														v471 = any(&v470);
														if v471 {
															'b165: {
																v599 = cgt_r(v468, splat(8u32 as u32));
																v600 = and_r(v470, v599);
																v601 = any(&v600);
																if v601 {
																	{ let a = [(v250.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v600); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	v606 = v112.wrapping_add(360u64);
																	(((v606 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v609 = orr_r(v245, v600);
																	v612 = v609;
																	break 'b165;
																} else {
																	v612 = v245;
																	break 'b165;
																}
															}
															v613 = bic_r(v470, v612);
															v614 = any(&v613);
															if v614 {
																v617 = (l64(cat_w(v469, R([vdupq_n_u32(0); 2])))[first(&v613) & 7] as u64);
																v618 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v112, 15u32, v617);
																if ((!v618)) {
																	v622 = orr_r(v612, v613);
																	v430 = v622;
																	break 'b82;
																} else {
																	if v614 {
																		v625 = (((v181 as u64)) as *const u32).read_unaligned();
																		v626 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v87, v625);
																		(v629, v630) = (v613, splat(0u32 as u32));
																		'l209: loop {
																			'b220: {
																				v631 = any(&v629);
																				if v631 {
																					v644 = clt_r(v630, v434);
																					v645 = and_r(v629, v644);
																					v646 = any(&v645);
																					if v646 {
																						v650 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v630));
																						{ let i = words2(v650); stj_u32(v645, splat(0u32 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v654 = bic_r(v645, v612);
																						v655 = any(&v654);
																						if v655 {
																							v659 = bsl_r(v654, add_r(v630, splat(1u32 as u32)), v630);
																							(v629, v630) = (v654, v659);
																							continue 'l209;
																						} else {
																							break 'b220;
																						}
																					} else {
																						break 'b220;
																					}
																				} else {
																					break 'b220;
																				}
																			}
																			v633 = bic_r(v613, v612);
																			if any(&v633) { (((v626.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v434)[last(&v633)] as u32)); }
																			v636 = (words2(v439)[first(&v633) & 7] as u32);
																			if any(&v633) { (((v626.wrapping_add(((v636 as u64))) as u64)) as *mut u32).write_unaligned((words2(v468)[last(&v633)] as u32)); }
																			v641 = v636.wrapping_add(4u32).wrapping_add(160u32);
																			(v662, v663, v664, v665, v666, v667, v668, v669, v670) = (v633, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v641 as u32));
																			'l226: loop {
																				'b237: {
																					v671 = any(&v662);
																					if v671 {
																						v677 = clt_r(v663, splat(v444 as u32));
																						v678 = and_r(v662, v677);
																						v679 = any(&v678);
																						if v679 {
																							v683 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																							v685 = add_r(splat(v683 as u32), mul_r(splat(4u32 as u32), v663));
																							v688 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v678, v685), 1);
																							v689 = bsl_r(v678, v688, v664);
																							v690 = (words2(v689)[first(&v678) & 7] as u32);
																							v692 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v697 = (((v156.wrapping_add(((v692.wrapping_add(4u32.wrapping_mul(v690)) as u64))) as u64)) as *const u32).read_unaligned();
																							v698 = bsl_r(v678, splat(v697 as u32), v665);
																							v699 = v697;
																							v703 = (((v156.wrapping_add(((v699.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v706, v707, v708, v709, v710, v711, v712) = (v678, splat(1u32 as u32), v666, v667, v668, v669, v670);
																							'l240: loop {
																								'b247: {
																									v713 = any(&v706);
																									if v713 {
																										v724 = clt_r(v707, splat(v703 as u32));
																										v725 = and_r(v706, v724);
																										v726 = any(&v725);
																										if v726 {
																											'b252: {
																												v729 = (words2(v663)[first(&v725) & 7] as u32);
																												v730 = (words2(v707)[first(&v725) & 7] as u32);
																												v731 = ied6ae6f1ee149409(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730);
																												if ((v731 == 0u32)) {
																													(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																													break 'b252;
																												} else {
																													v736 = i8809b47811128625(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730, v731);
																													if ((!v736)) {
																														(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																														break 'b252;
																													} else {
																														if v726 {
																															'b261: {
																																v749 = v731.wrapping_sub(1u32);
																																v750 = (v749 & 255u32);
																																v751 = bsl_r(v725, v439, v708);
																																v752 = (words2(v751)[first(&v725) & 7] as u32);
																																v753 = v752.wrapping_add(4u32);
																																v755 = add_r(splat(v753 as u32), mul_r(splat(20u32 as u32), v709));
																																v760 = (((v101.wrapping_add((((5u32.wrapping_add(v750) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v761 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v87, v760);
																																v763 = (((v761.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																v764 = (v763 == 810440018u32);
																																v765 = bsl_r(v725, splat(if v764 { u32::MAX } else { 0 }), v710);
																																v766 = v764;
																																if v766 {
																																	v770 = (((v761.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v771 = bsl_r(v725, splat(v770 as u32), v711);
																																	v775 = v771;
																																	break 'b261;
																																} else {
																																	v773 = bsl_r(v725, splat(0u32 as u32), v711);
																																	v775 = v773;
																																	break 'b261;
																																}
																															}
																															(v777, v778) = (v725, splat(16u32 as u32));
																															'l262: loop {
																																'b267: {
																																	v779 = any(&v777);
																																	if v779 {
																																		v808 = clt_r(v778, mul_r(splat(2u32 as u32), v775));
																																		v809 = and_r(v777, v808);
																																		v810 = any(&v809);
																																		if v810 {
																																			v814 = bsl_r(v809, mul_r(v778, splat(2u32 as u32)), v778);
																																			v815 = bic_r(v809, v612);
																																			(v777, v778) = (v815, v814);
																																			continue 'l262;
																																		} else {
																																			break 'b267;
																																		}
																																	} else {
																																		break 'b267;
																																	}
																																}
																																v781 = bic_r(v725, v612);
																																v782 = add_r(v755, splat(0u32 as u32));
																																{ let i = words2(v782); stj_u32(v781, splat(v750 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v786 = add_r(v755, splat(4u32 as u32));
																																v788 = add64(splat64(v626 as u64), cat_w(v786, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v786); stj_u32(v781, splat(v749.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v791 = add_r(v755, splat(8u32 as u32));
																																{ let i = words2(v791); stj_u32(v781, v778, |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v795 = add_r(v755, splat(12u32 as u32));
																																{ let i = words2(v795); stj_u32(v781, v712, |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v799 = add_r(v755, splat(16u32 as u32));
																																v801 = add64(splat64(v626 as u64), cat_w(v799, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v799); stj_u32(v781, add_r(v712, mul_r(splat(4u32 as u32), v778)), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v818, v819) = (v781, splat(0u32 as u32));
																																'l268: loop {
																																	'b273: {
																																		v820 = any(&v818);
																																		if v820 {
																																			v831 = clt_r(v819, v778);
																																			v832 = and_r(v818, v831);
																																			v833 = any(&v832);
																																			if v833 {
																																				v837 = add_r(v712, mul_r(splat(4u32 as u32), v819));
																																				{ let i = words2(v837); stj_u32(v832, splat(0u32 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v841 = bic_r(v832, v612);
																																				v842 = any(&v841);
																																				if v842 {
																																					v846 = bsl_r(v841, add_r(v819, splat(1u32 as u32)), v819);
																																					(v818, v819) = (v841, v846);
																																					continue 'l268;
																																				} else {
																																					break 'b273;
																																				}
																																			} else {
																																				break 'b273;
																																			}
																																		} else {
																																			break 'b273;
																																		}
																																	}
																																	v822 = bic_r(v781, v612);
																																	v826 = bsl_r(v822, add_r(v712, mul_r(splat(4u32 as u32), add_r(v778, v775))), v712);
																																	v828 = bsl_r(v822, add_r(v709, splat(1u32 as u32)), v709);
																																	(v741, v742, v743, v744, v745) = (v751, v828, v765, v775, v826);
																																	break 'b252;
																																}
																															}
																														} else {
																															(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																															break 'b252;
																														}
																													}
																												}
																											}
																											v746 = bic_r(v725, v612);
																											v747 = any(&v746);
																											if v747 {
																												v850 = bsl_r(v746, add_r(v707, splat(1u32 as u32)), v707);
																												(v706, v707, v708, v709, v710, v711, v712) = (v746, v850, v741, v742, v743, v744, v745);
																												continue 'l240;
																											} else {
																												(v715, v716, v717, v718, v719) = (v741, v742, v743, v744, v745);
																												break 'b247;
																											}
																										} else {
																											(v715, v716, v717, v718, v719) = (v708, v709, v710, v711, v712);
																											break 'b247;
																										}
																									} else {
																										(v715, v716, v717, v718, v719) = (v708, v709, v710, v711, v712);
																										break 'b247;
																									}
																								}
																								v720 = bic_r(v678, v612);
																								v721 = any(&v720);
																								if v721 {
																									v854 = bsl_r(v720, add_r(v663, splat(1u32 as u32)), v663);
																									(v662, v663, v664, v665, v666, v667, v668, v669, v670) = (v720, v854, v689, v698, v715, v716, v717, v718, v719);
																									continue 'l226;
																								} else {
																									break 'b237;
																								}
																							}
																						} else {
																							break 'b237;
																						}
																					} else {
																						break 'b237;
																					}
																				}
																				v673 = bic_r(v633, v612);
																				v674 = any(&v673);
																				if v674 {
																					(((v250.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v434)[last(&v673)] as u32));
																					v430 = v612;
																					break 'b82;
																				} else {
																					v430 = v612;
																					break 'b82;
																				}
																			}
																		}
																	} else {
																		v430 = v612;
																		break 'b82;
																	}
																}
															} else {
																v430 = v612;
																break 'b82;
															}
														} else {
															v430 = v245;
															break 'b82;
														}
													}
												}
											} else {
												v430 = v245;
												break 'b82;
											}
										}
										v431 = bic_r(v349, v430);
										(v265, v266) = (v431, v430);
										break 'b38;
									}
								} else {
									(v265, v266) = (v292, v245);
									break 'b38;
								}
							} else {
								(v265, v266) = (v246, v245);
								break 'b38;
							}
						}
						v267 = any(&v265);
						if v267 {
							(v863, v864, v865, v866) = (v265, splat(0u32 as u32), splat(v54 as u32), splat64(0u64 as u64));
							'l47: loop {
								'b62: {
									v867 = any(&v863);
									if v867 {
										v874 = clt_r(v864, splat(8u32 as u32));
										v875 = and_r(v863, v874);
										v876 = any(&v875);
										if v876 {
											(v881, v882, v883) = (v875, splat(0u32 as u32), splat(0u32 as u32));
											'l68: loop {
												'b85: {
													v884 = any(&v881);
													if v884 {
														v896 = clt_r(v882, splat(v176 as u32));
														v897 = and_r(v881, v896);
														v898 = any(&v897);
														if v898 {
															'b103: {
																v901 = i6a6594724c1371c3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v897, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v882, v172, v174);
																v902 = cne_r(v901, splat(4294967295u32 as u32));
																v903 = v902;
																v904 = and_r(v897, v903);
																v905 = any(&v904);
																if v905 {
																	v908 = ic1989a4431e6d7df(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v904, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v882, v172);
																	v910 = bsl_r(v904, ceq_r(v908, v864), v902);
																	v913 = v910;
																	break 'b103;
																} else {
																	v913 = v902;
																	break 'b103;
																}
															}
															'b126: {
																v914 = v913;
																v915 = and_r(v897, v914);
																v916 = any(&v915);
																if v916 {
																	v918 = (words2(v901)[first(&v915) & 7] as u32);
																	v919 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v915, v171, v918);
																	v921 = bsl_r(v915, add_r(v883, splat(v919 as u32)), v883);
																	v924 = v921;
																	break 'b126;
																} else {
																	v924 = v883;
																	break 'b126;
																}
															}
															v925 = bic_r(v897, v266);
															v926 = any(&v925);
															if v926 {
																v929 = bsl_r(v925, add_r(v882, splat(1u32 as u32)), v882);
																(v881, v882, v883) = (v925, v929, v924);
																continue 'l68;
															} else {
																v886 = v924;
																break 'b85;
															}
														} else {
															v886 = v883;
															break 'b85;
														}
													} else {
														v886 = v883;
														break 'b85;
													}
												}
												'b105: {
													v887 = bic_r(v875, v266);
													v889 = ceq_r(v886, splat(0u32 as u32));
													v890 = and_r(v887, v889);
													v891 = bic_r(v887, v890);
													v892 = bic_r(v891, v266);
													v893 = any(&v892);
													if v893 {
														v932 = add_r(splat(5u32 as u32), v864);
														v936 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v892, v932), 4);
														v937 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v892, v87, v936);
														v938 = (words2(v886)[first(&v892) & 7] as u32);
														v939 = i4dc65c94c56a6d10(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v892, v937, v938);
														v941 = ceq_r(v939, splat(4294967295u32 as u32));
														v942 = and_r(v892, v941);
														v943 = bic_r(v892, v941);
														v945 = bsl_r(v943, v939, bsl_r(v942, splat(268435455u32 as u32), v865));
														(v952, v953, v954, v955) = (v892, splat(0u32 as u32), v945, v866);
														'l104: loop {
															v956 = any(&v952);
															if v956 {
																v959 = clt_r(v953, splat(v176 as u32));
																v960 = and_r(v952, v959);
																v961 = any(&v960);
																if v961 {
																	'b150: {
																		v964 = i6a6594724c1371c3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v960, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v953, v172, v174);
																		v965 = ceq_r(v964, splat(4294967295u32 as u32));
																		v966 = v965;
																		v967 = bic_r(v960, v966);
																		v968 = any(&v967);
																		if v968 {
																			v971 = ic1989a4431e6d7df(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v953, v172);
																			v973 = bsl_r(v967, cne_r(v971, v864), v965);
																			v976 = v973;
																			break 'b150;
																		} else {
																			v976 = v965;
																			break 'b150;
																		}
																	}
																	'b166: {
																		v977 = v976;
																		v978 = bic_r(v960, v977);
																		v979 = any(&v978);
																		if v979 {
																			v981 = (words2(v964)[first(&v978) & 7] as u32);
																			v982 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v978, v171, v981);
																			v984 = bsl_r(v978, splat(if ((v982 == 0u32)) { u32::MAX } else { 0 }), v976);
																			v987 = v984;
																			break 'b166;
																		} else {
																			v987 = v976;
																			break 'b166;
																		}
																	}
																	'b189: {
																		v988 = v987;
																		v989 = and_r(v960, v988);
																		v990 = bic_r(v960, v989);
																		v991 = bic_r(v990, v266);
																		v992 = any(&v991);
																		if v992 {
																			v997 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v964), splat(3u32 as u32))));
																			{ let i = words2(v997); stj_u32(v991, v954, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1002 = cne_r(v954, splat(268435455u32 as u32));
																			v1003 = and_r(v991, v1002);
																			v1004 = any(&v1003);
																			if v1004 {
																				v1012 = (words2(v964)[first(&v1003) & 7] as u32);
																				v1013 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1003, v171, v1012);
																				v1015 = bsl_r(v1003, add_r(v954, splat(v1013 as u32)), v954);
																				v1016 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1003, v171, v1012);
																				v1019 = bsl_w(v1003, add64(v955, splat64(((v1016 as u64)) as u64)), v955);
																				(v1007, v1008) = (v1015, v1019);
																				break 'b189;
																			} else {
																				(v1007, v1008) = (v954, v955);
																				break 'b189;
																			}
																		} else {
																			(v1007, v1008) = (v954, v955);
																			break 'b189;
																		}
																	}
																	v1009 = bic_r(v960, v266);
																	v1010 = any(&v1009);
																	if v1010 {
																		v1023 = bsl_r(v1009, add_r(v953, splat(1u32 as u32)), v953);
																		(v952, v953, v954, v955) = (v1009, v1023, v1007, v1008);
																		continue 'l104;
																	} else {
																		(v948, v949) = (v945, v1008);
																		break 'b105;
																	}
																} else {
																	(v948, v949) = (v945, v955);
																	break 'b105;
																}
															} else {
																(v948, v949) = (v945, v955);
																break 'b105;
															}
														}
													} else {
														(v948, v949) = (v865, v866);
														break 'b105;
													}
												}
												v950 = any(&v887);
												if v950 {
													v1027 = bsl_r(v887, add_r(v864, splat(1u32 as u32)), v864);
													(v863, v864, v865, v866) = (v887, v1027, v948, v949);
													continue 'l47;
												} else {
													v869 = v949;
													break 'b62;
												}
											}
										} else {
											v869 = v866;
											break 'b62;
										}
									} else {
										v869 = v866;
										break 'b62;
									}
								}
								v870 = bic_r(v265, v266);
								v871 = any(&v870);
								if v871 {
									(v1032, v1033, v1034, v1035, v1036) = (v870, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
									'l79: loop {
										'b98: {
											v1037 = any(&v1032);
											if v1037 {
												v1044 = clt_r(v1033, splat(v176 as u32));
												v1045 = and_r(v1032, v1044);
												v1046 = any(&v1045);
												if v1046 {
													'b119: {
														v1049 = (words2(v1033)[first(&v1045) & 7] as u32);
														v1050 = id225a08757135544(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1045, v156, v165, v168, v1049, v172, v174);
														if ((v1050 == 4294967295u32)) {
															(v1060, v1061, v1062) = (v1034, v1035, v1036);
															break 'b119;
														} else {
															v1055 = i1d8d53b7bca02631(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1045, v156, v165, v168, v1049, v172);
															if ((!v1055)) {
																(v1060, v1061, v1062) = (v1034, v1035, v1036);
																break 'b119;
															} else {
																if v1046 {
																	v1067 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																	v1068 = bsl_r(v1045, splat(v1067 as u32), v1034);
																	v1073 = bsl_r(v1045, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1068, v1033), splat(3u32 as u32)))), v1035);
																	v1075 = add64(splat64(v168 as u64), cat_w(v1073, R([vdupq_n_u32(0); 2])));
																	{ let i = words2(v1073); stj_u32(v1045, orr_r(splat(1610612736u32 as u32), v1036), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1079 = bsl_r(v1045, add_r(v1036, splat(1u32 as u32)), v1036);
																	(v1060, v1061, v1062) = (v1068, v1073, v1079);
																	break 'b119;
																} else {
																	(v1060, v1061, v1062) = (v1034, v1035, v1036);
																	break 'b119;
																}
															}
														}
													}
													v1063 = bic_r(v1045, v266);
													v1064 = any(&v1063);
													if v1064 {
														v1083 = bsl_r(v1063, add_r(v1033, splat(1u32 as u32)), v1033);
														(v1032, v1033, v1034, v1035, v1036) = (v1063, v1083, v1060, v1061, v1062);
														continue 'l79;
													} else {
														v1039 = v1062;
														break 'b98;
													}
												} else {
													v1039 = v1036;
													break 'b98;
												}
											} else {
												v1039 = v1036;
												break 'b98;
											}
										}
										v1040 = bic_r(v870, v266);
										v1041 = any(&v1040);
										if v1041 {
											(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v1039)[last(&v1040)] as u32));
											(v1090, v1091, v1092, v1093, v1094, v1095) = (v1040, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v869);
											'l122: loop {
												'b146: {
													v1096 = any(&v1090);
													if v1096 {
														v1103 = clt_r(v1091, splat(8u32 as u32));
														v1104 = and_r(v1090, v1103);
														v1105 = any(&v1104);
														if v1105 {
															(v1110, v1111, v1112) = (v1104, splat(0u32 as u32), splat(0u32 as u32));
															'l151: loop {
																'b169: {
																	v1113 = any(&v1110);
																	if v1113 {
																		v1125 = clt_r(v1111, splat(v176 as u32));
																		v1126 = and_r(v1110, v1125);
																		v1127 = any(&v1126);
																		if v1127 {
																			'b190: {
																				v1130 = (words2(v1111)[first(&v1126) & 7] as u32);
																				v1131 = id225a08757135544(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1126, v156, v165, v168, v1130, v172, v174);
																				v1132 = ceq_r(splat(v1131 as u32), v1091);
																				v1133 = v1132;
																				v1134 = and_r(v1126, v1133);
																				v1135 = any(&v1134);
																				if v1135 {
																					v1138 = (words2(v1111)[first(&v1134) & 7] as u32);
																					v1139 = i1d8d53b7bca02631(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1134, v156, v165, v168, v1138, v172);
																					v1141 = bsl_r(v1134, splat(if ((!v1139)) { u32::MAX } else { 0 }), v1132);
																					v1144 = v1141;
																					break 'b190;
																				} else {
																					v1144 = v1132;
																					break 'b190;
																				}
																			}
																			v1145 = v1144;
																			v1146 = and_r(v1126, v1145);
																			v1148 = bsl_r(v1146, add_r(v1112, splat(1u32 as u32)), v1112);
																			v1149 = bic_r(v1126, v266);
																			v1150 = any(&v1149);
																			if v1150 {
																				v1153 = bsl_r(v1149, add_r(v1111, splat(1u32 as u32)), v1111);
																				(v1110, v1111, v1112) = (v1149, v1153, v1148);
																				continue 'l151;
																			} else {
																				v1115 = v1148;
																				break 'b169;
																			}
																		} else {
																			v1115 = v1112;
																			break 'b169;
																		}
																	} else {
																		v1115 = v1112;
																		break 'b169;
																	}
																}
																'b192: {
																	v1116 = bic_r(v1104, v266);
																	v1118 = ceq_r(v1115, splat(0u32 as u32));
																	v1119 = and_r(v1116, v1118);
																	v1120 = bic_r(v1116, v1119);
																	v1121 = bic_r(v1120, v266);
																	v1122 = any(&v1121);
																	if v1122 {
																		v1156 = add_r(splat(5u32 as u32), v1091);
																		v1160 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v1121, v1156), 4);
																		v1161 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1121, v87, v1160);
																		v1162 = (words2(v1115)[first(&v1121) & 7] as u32);
																		v1163 = i4dc65c94c56a6d10(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1121, v1161, v1162);
																		v1165 = ceq_r(v1163, splat(4294967295u32 as u32));
																		v1166 = and_r(v1121, v1165);
																		v1167 = bic_r(v1121, v1165);
																		v1169 = bsl_r(v1167, v1163, bsl_r(v1166, splat(268435455u32 as u32), v1092));
																		(v1178, v1179, v1180, v1181, v1182, v1183) = (v1121, splat(0u32 as u32), v1093, v1094, v1169, v1095);
																		'l191: loop {
																			v1184 = any(&v1178);
																			if v1184 {
																				v1187 = clt_r(v1179, splat(v176 as u32));
																				v1188 = and_r(v1178, v1187);
																				v1189 = any(&v1188);
																				if v1189 {
																					'b221: {
																						v1192 = (words2(v1179)[first(&v1188) & 7] as u32);
																						v1193 = id225a08757135544(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1188, v156, v165, v168, v1192, v172, v174);
																						v1194 = cne_r(splat(v1193 as u32), v1091);
																						v1195 = v1194;
																						v1196 = bic_r(v1188, v1195);
																						v1197 = any(&v1196);
																						if v1197 {
																							v1200 = (words2(v1179)[first(&v1196) & 7] as u32);
																							v1201 = i1d8d53b7bca02631(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1196, v156, v165, v168, v1200, v172);
																							v1202 = bsl_r(v1196, splat(if v1201 { u32::MAX } else { 0 }), v1194);
																							v1205 = v1202;
																							break 'b221;
																						} else {
																							v1205 = v1194;
																							break 'b221;
																						}
																					}
																					'b234: {
																						v1206 = v1205;
																						v1207 = and_r(v1188, v1206);
																						v1208 = bic_r(v1188, v1207);
																						v1209 = bic_r(v1208, v266);
																						v1210 = any(&v1209);
																						if v1210 {
																							v1213 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							v1214 = bsl_r(v1209, splat(v1213 as u32), v1180);
																							v1219 = bsl_r(v1209, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1214, v1179), splat(3u32 as u32)))), v1181);
																							v1221 = add64(splat64(v168 as u64), cat_w(v1219, R([vdupq_n_u32(0); 2])));
																							{ let i = words2(v1219); stj_u32(v1209, orr_r(splat(1610612736u32 as u32), v1182), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v1225 = cne_r(v1182, splat(268435455u32 as u32));
																							v1226 = and_r(v1209, v1225);
																							v1228 = bsl_r(v1226, add_r(v1182, splat(1u32 as u32)), v1182);
																							v1230 = bsl_w(v1226, add64(v1183, splat64(1u64 as u64)), v1183);
																							(v1233, v1234, v1235, v1236) = (v1214, v1219, v1228, v1230);
																							break 'b234;
																						} else {
																							(v1233, v1234, v1235, v1236) = (v1180, v1181, v1182, v1183);
																							break 'b234;
																						}
																					}
																					v1237 = bic_r(v1188, v266);
																					v1238 = any(&v1237);
																					if v1238 {
																						v1241 = bsl_r(v1237, add_r(v1179, splat(1u32 as u32)), v1179);
																						(v1178, v1179, v1180, v1181, v1182, v1183) = (v1237, v1241, v1233, v1234, v1235, v1236);
																						continue 'l191;
																					} else {
																						(v1172, v1173, v1174, v1175) = (v1169, v1233, v1234, v1236);
																						break 'b192;
																					}
																				} else {
																					(v1172, v1173, v1174, v1175) = (v1169, v1180, v1181, v1183);
																					break 'b192;
																				}
																			} else {
																				(v1172, v1173, v1174, v1175) = (v1169, v1180, v1181, v1183);
																				break 'b192;
																			}
																		}
																	} else {
																		(v1172, v1173, v1174, v1175) = (v1092, v1093, v1094, v1095);
																		break 'b192;
																	}
																}
																v1176 = any(&v1116);
																if v1176 {
																	v1245 = bsl_r(v1116, add_r(v1091, splat(1u32 as u32)), v1091);
																	(v1090, v1091, v1092, v1093, v1094, v1095) = (v1116, v1245, v1172, v1173, v1174, v1175);
																	continue 'l122;
																} else {
																	v1098 = v1175;
																	break 'b146;
																}
															}
														} else {
															v1098 = v1095;
															break 'b146;
														}
													} else {
														v1098 = v1095;
														break 'b146;
													}
												}
												v1099 = bic_r(v1040, v266);
												v1100 = any(&v1099);
												if v1100 {
													v1248 = v250.wrapping_add(344u64);
													v1249 = (((v1248 as u64)) as *const u64).read_unaligned();
													(((v1248 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1249 as u64), v1098))[last(&v1099)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `same_key`, called.
pub(super) unsafe fn i04f54ce8a6825a4b(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v23: R<2>;
	let mut v49: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32));
					v37 = if5670e900974a233(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = if5670e900974a233(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `replaced_one`, called.
pub(super) unsafe fn i04ff3c0b057c8a74(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v17: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: bool;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v76: R<2>;
	let mut v161: R<2>;
	let mut v203: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v163: u32;
	let mut v168: u64;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v164: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v182: u32;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v111: bool;
	let mut v106: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v232: R<4>;
	let mut v236: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v238: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v113: R<4>;
	let mut v247: bool;
	let mut v325: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u64;
	let mut v118: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v240: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v146: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v342: R<2>;
	let mut v343: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v402: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<4>;
	let mut v349: R<2>;
	let mut v350: R<4>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v279: bool;
	let mut v274: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v404: u32;
	let mut v409: R<2>;
	let mut v411: u64;
	let mut v412: R<2>;
	let mut v357: bool;
	let mut v352: R<2>;
	let mut v396: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v281: R<4>;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v359: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: u64;
	let mut v286: R<2>;
	let mut v425: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: u64;
	let mut v364: R<2>;
	let mut v314: R<2>;
	let mut v392: R<2>;
	'b5: {
		v2 = k;
		v17 = 0i64;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 2]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((cx.fp as u64).wrapping_add(7680), 352);
									v62 = fla((cx.fp as u64).wrapping_add(18944), 352);
									i1017fb8182b182b7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, a0, a1, a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(60928), 352);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(18944), &v40, 352);
									v67 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, v61);
									(v70, v71, v72, v73) = (v40, v67, splat(0u32 as u32), splat64(v17 as u64));
									'l18: loop {
										'b31: {
											v74 = any(&v70);
											if v74 {
												v82 = cne_r(v71, splat(4294967295u32 as u32));
												v83 = and_r(v70, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i56f05ecc167e1b2a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v83, a0, a1, v71, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v108, v109, v110) = (v89, splat(0u32 as u32), v73);
																	'l52: loop {
																		'b68: {
																			v111 = any(&v108);
																			if v111 {
																				v127 = clt_r(v109, splat(a4 as u32));
																				v128 = and_r(v108, v127);
																				v129 = any(&v128);
																				if v129 {
																					v132 = add_r(splat(a7 as u32), v72);
																					v133 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, a1, v71);
																					v134 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, v133);
																					v136 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v128, 80);
																					v138 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, v134, v71, v109);
																					v139 = bsl_w(v128, v138, v110);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v128, a6, v132, v109, v139);
																					v141 = bic_r(v128, v29);
																					v142 = any(&v141);
																					if v142 {
																						v146 = bsl_r(v141, add_r(v109, splat(1u32 as u32)), v109);
																						(v108, v109, v110) = (v141, v146, v139);
																						continue 'l52;
																					} else {
																						v113 = v139;
																						break 'b68;
																					}
																				} else {
																					v113 = v110;
																					break 'b68;
																				}
																			} else {
																				v113 = v110;
																				break 'b68;
																			}
																		}
																		v114 = bic_r(v89, v29);
																		v115 = add_r(splat(a7 as u32), v72);
																		v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v118 = mul_r(splat(4u32 as u32), v115);
																		{ let i = words2(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i0270d32068cbfe3b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v114, a6, v115, splat((-1i64 as i32) as u32));
																		(v103, v104) = (v114, v113);
																		break 'b53;
																	}
																} else {
																	(v103, v104) = (v89, v73);
																	break 'b53;
																}
															}
															v106 = bsl_r(v103, add_r(v72, splat(1u32 as u32)), v72);
															(v96, v97) = (v106, v104);
															break 'b45;
														} else {
															(v96, v97) = (v72, v73);
															break 'b45;
														}
													}
													v98 = bic_r(v83, v29);
													v99 = any(&v98);
													if v99 {
														v149 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v98, v61);
														v150 = bsl_r(v98, v149, v71);
														(v70, v71, v72, v73) = (v98, v150, v96, v97);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v72;
													break 'b31;
												}
											} else {
												v76 = v72;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v163 = 0u32;
										'l39: loop {
											v164 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a2, a3, v163);
											i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a6, a7, v163, v164);
											if v52 {
												v182 = v163.wrapping_add(1u32);
												if v52 {
													if ((v182 < a4)) {
														v163 = v182;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v168 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v168.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((1i64 as i32));
							i0270d32068cbfe3b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, splat(a7 as u32), splat((1i64 as i32) as u32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v161 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v161;
					break 'b5;
				} else {
					if v52 {
						v190 = fla((cx.fp as u64).wrapping_add(7424), 352);
						v191 = fla((cx.fp as u64).wrapping_add(18688), 352);
						i1017fb8182b182b7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a0, a1, a2, a3, a5);
						v193 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(18688), &v51, 352);
						v196 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, v190);
						(v199, v200, v201, v202) = (v51, v196, v50, v49);
						'l28: loop {
							'b42: {
								v203 = any(&v199);
								if v203 {
									v211 = cne_r(v200, splat(4294967295u32 as u32));
									v212 = and_r(v199, v211);
									v213 = any(&v212);
									if v213 {
										v216 = i56f05ecc167e1b2a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v212, a0, a1, v200, a2, a3, a4);
										v217 = v216;
										v218 = and_r(v212, v217);
										v219 = bsl_r(v218, splat(0u32 as u32), v201);
										v220 = orr_r(v202, v218);
										v221 = bic_r(v212, v220);
										v222 = any(&v221);
										if v222 {
											v225 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v221, v190);
											v226 = bsl_r(v221, v225, v200);
											(v199, v200, v201, v202) = (v221, v226, v219, v220);
											continue 'l28;
										} else {
											(v205, v206) = (v220, v219);
											break 'b42;
										}
									} else {
										(v205, v206) = (v202, v201);
										break 'b42;
									}
								} else {
									(v205, v206) = (v202, v201);
									break 'b42;
								}
							}
							v207 = bic_r(v51, v205);
							v208 = any(&v207);
							if v208 {
								'b77: {
									if ((a5 > 0u32)) {
										v232 = fla((cx.fp as u64).wrapping_add(30208), 352);
										i1017fb8182b182b7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(60928), &v207, 352);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(30208), &v207, 352);
										v236 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, v190);
										(v243, v244, v245, v246) = (v207, v236, splat(0u32 as u32), splat64(v17 as u64));
										'l64: loop {
											v247 = any(&v243);
											if v247 {
												v250 = cne_r(v244, splat(4294967295u32 as u32));
												v251 = and_r(v243, v250);
												v252 = any(&v251);
												if v252 {
													'b88: {
														v255 = i56f05ecc167e1b2a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v251, a0, a1, v244, a2, a3, a5);
														v256 = v255;
														v257 = and_r(v251, v256);
														v258 = any(&v257);
														if v258 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v276, v277, v278) = (v257, splat(0u32 as u32), v246);
																	'l95: loop {
																		'b113: {
																			v279 = any(&v276);
																			if v279 {
																				v295 = clt_r(v277, splat(a4 as u32));
																				v296 = and_r(v276, v295);
																				v297 = any(&v296);
																				if v297 {
																					v300 = add_r(splat(a7 as u32), v245);
																					v301 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, a1, v244);
																					v302 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, v301);
																					v304 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v296, 80);
																					v306 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, v302, v244, v277);
																					v307 = bsl_w(v296, v306, v278);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v296, a6, v300, v277, v307);
																					v309 = bic_r(v296, v205);
																					v310 = any(&v309);
																					if v310 {
																						v314 = bsl_r(v309, add_r(v277, splat(1u32 as u32)), v277);
																						(v276, v277, v278) = (v309, v314, v307);
																						continue 'l95;
																					} else {
																						v281 = v307;
																						break 'b113;
																					}
																				} else {
																					v281 = v278;
																					break 'b113;
																				}
																			} else {
																				v281 = v278;
																				break 'b113;
																			}
																		}
																		v282 = bic_r(v257, v205);
																		v283 = add_r(splat(a7 as u32), v245);
																		v285 = (((base_on(&v282, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v286 = mul_r(splat(4u32 as u32), v283);
																		{ let i = words2(v286); stj_u32(v282, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v285 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i0270d32068cbfe3b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v282, a6, v283, splat((-1i64 as i32) as u32));
																		(v271, v272) = (v282, v281);
																		break 'b96;
																	}
																} else {
																	(v271, v272) = (v257, v246);
																	break 'b96;
																}
															}
															v274 = bsl_r(v271, add_r(v245, splat(1u32 as u32)), v245);
															(v264, v265) = (v274, v272);
															break 'b88;
														} else {
															(v264, v265) = (v245, v246);
															break 'b88;
														}
													}
													v266 = bic_r(v251, v205);
													v267 = any(&v266);
													if v267 {
														v317 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v266, v190);
														v318 = bsl_r(v266, v317, v244);
														(v243, v244, v245, v246) = (v266, v318, v264, v265);
														continue 'l64;
													} else {
														v240 = v264;
														break 'b77;
													}
												} else {
													v240 = v245;
													break 'b77;
												}
											} else {
												v240 = v245;
												break 'b77;
											}
										}
									} else {
										v238 = i31a40b9214f30f1d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1);
										(v321, v322, v323, v324) = (v207, splat(0u32 as u32), splat(0u32 as u32), splat64(v17 as u64));
										'l65: loop {
											v325 = any(&v321);
											if v325 {
												v328 = clt_r(v322, v238);
												v329 = and_r(v321, v328);
												v330 = any(&v329);
												if v330 {
													'b94: {
														v333 = i08201e93a4dd3b52(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v329, a0, a1, v322);
														v334 = v333;
														v335 = and_r(v329, v334);
														v336 = any(&v335);
														if v336 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v354, v355, v356) = (v335, splat(0u32 as u32), v324);
																	'l102: loop {
																		'b118: {
																			v357 = any(&v354);
																			if v357 {
																				v373 = clt_r(v355, splat(a4 as u32));
																				v374 = and_r(v354, v373);
																				v375 = any(&v374);
																				if v375 {
																					v378 = add_r(splat(a7 as u32), v323);
																					v379 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, a1, v322);
																					v380 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, v379);
																					v382 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v374, 80);
																					v384 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, v380, v322, v355);
																					v385 = bsl_w(v374, v384, v356);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v374, a6, v378, v355, v385);
																					v387 = bic_r(v374, v205);
																					v388 = any(&v387);
																					if v388 {
																						v392 = bsl_r(v387, add_r(v355, splat(1u32 as u32)), v355);
																						(v354, v355, v356) = (v387, v392, v385);
																						continue 'l102;
																					} else {
																						v359 = v385;
																						break 'b118;
																					}
																				} else {
																					v359 = v356;
																					break 'b118;
																				}
																			} else {
																				v359 = v356;
																				break 'b118;
																			}
																		}
																		v360 = bic_r(v335, v205);
																		v361 = add_r(splat(a7 as u32), v323);
																		v363 = (((base_on(&v360, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v364 = mul_r(splat(4u32 as u32), v361);
																		{ let i = words2(v364); stj_u32(v360, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v363 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i0270d32068cbfe3b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a6, v361, splat((-1i64 as i32) as u32));
																		(v349, v350) = (v360, v359);
																		break 'b103;
																	}
																} else {
																	(v349, v350) = (v335, v324);
																	break 'b103;
																}
															}
															v352 = bsl_r(v349, add_r(v323, splat(1u32 as u32)), v323);
															(v342, v343) = (v352, v350);
															break 'b94;
														} else {
															(v342, v343) = (v323, v324);
															break 'b94;
														}
													}
													v344 = bic_r(v329, v205);
													v345 = any(&v344);
													if v345 {
														v396 = bsl_r(v344, add_r(v322, splat(1u32 as u32)), v322);
														(v321, v322, v323, v324) = (v344, v396, v342, v343);
														continue 'l65;
													} else {
														v240 = v342;
														break 'b77;
													}
												} else {
													v240 = v323;
													break 'b77;
												}
											} else {
												v240 = v323;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v208 {
												if ((0u32 < a4)) {
													v404 = 0u32;
													'l108: loop {
														v405 = add_r(splat(a7 as u32), v240);
														v406 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a2, a3, v404);
														i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a6, v405, v404, v406);
														if v208 {
															v425 = v404.wrapping_add(1u32);
															if v208 {
																if ((v425 < a4)) {
																	v404 = v425;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v409 = add_r(splat(a7 as u32), v240);
										v411 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v412 = mul_r(splat(4u32 as u32), v409);
										{ let i = words2(v412); stj_u32(v207, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v411 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i0270d32068cbfe3b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v207, a6, v409, splat((1i64 as i32) as u32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v402 = bsl_r(v207, add_r(v240, splat(1u32 as u32)), v206);
								v44 = v402;
								break 'b5;
							} else {
								v44 = v206;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `key_cols`, called.
pub(super) unsafe fn i051497f9665e3d26(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `consolidate_encruns_items_n`, called.
pub(super) unsafe fn i054795aacca99ab5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v56: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25088);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28416);
		i1e8d787f57cf8aae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
		v40 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		core::ptr::copy((v38 as u64) as *const u8, (v29 as u64) as *mut u8, 104);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v44 = (((v33 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v50 = (cx.fp as u64).wrapping_add(25168);
				v51 = (((v50 as u64)) as *const u32).read_unaligned();
				v52 = (cx.fp as u64).wrapping_add(25176);
				v53 = (((v52 as u64)) as *const u32).read_unaligned();
				if ((v53 > 1u32)) {
					v58 = (((v52 as u64)) as *const u32).read_unaligned();
					v61 = v58;
					break 'b6;
				} else {
					v61 = 1u32;
					break 'b6;
				}
			}
			v62 = v51.wrapping_mul(v61);
			v56 = v62;
			break 'b3;
		}
	}
	return v56;
}

/// `k0_index_for`, called.
pub(super) unsafe fn i05663a14b073f05b(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `enc_for_reads`, called.
pub(super) unsafe fn i0582cd0c291f06a2(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b5: {
		v1 = k;
		v6 = (cx.fp as u64).wrapping_add(3072);
		v7 = (cx.fp as u64).wrapping_add(11008);
		i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v9 = (cx.fp as u64).wrapping_add(40960);
		core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 248);
		v12 = id660b0f5e60ea429(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6);
		if ((v12 >= 2u64)) {
			if ((((a1 as u64)) <= v12)) {
				v19 = (cx.fp as u64).wrapping_add(19200);
				v20 = (cx.fp as u64).wrapping_add(21248);
				i4736b12ffae2c791(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6, a1);
				v22 = (cx.fp as u64).wrapping_add(38912);
				core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
				v25 = (((v19 as u64)) as *const u32).read_unaligned();
				if ((v25 == 5u32)) {
					v36 = (cx.fp as u64).wrapping_add(23552);
					core::ptr::copy((v19 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v29 = (cx.fp as u64).wrapping_add(19200);
	id989a18959303cec(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6);
	v31 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
	v33 = (cx.fp as u64).wrapping_add(23552);
	core::ptr::copy((v29 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
	return ;
}

/// `sw_of`, called.
pub(super) unsafe fn i058451c2e0d9d496(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) {
	let mut v9: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v43: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	'b3: {
		v9 = k;
		v28 = fla((cx.fp as u64).wrapping_add(7168), 104);
		{ let i = words2(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(10496), 216);
		v31 = fla((cx.fp as u64).wrapping_add(17408), 216);
		v32 = (l64(a1)[first(&v9) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, a1);
			v39 = fla((cx.fp as u64).wrapping_add(44544), 216);
			cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(44544), &v9, 216);
			break 'b3;
		} else {
			ie99d8cd4c4215998(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v9, v32);
			v43 = (cx.fp as u64).wrapping_add(44544);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 216), [(v43 as u64); 8], &v9, 216);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(17408), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(204u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 216);
	v50 = fla((cx.fp as u64).wrapping_add(10504), 216);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(10504)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla((cx.fp as u64).wrapping_add(7176), 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla((cx.fp as u64).wrapping_add(7180), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla((cx.fp as u64).wrapping_add(7184), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla((cx.fp as u64).wrapping_add(7188), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla((cx.fp as u64).wrapping_add(7192), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla((cx.fp as u64).wrapping_add(7196), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64).wrapping_add(7196)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla((cx.fp as u64).wrapping_add(7232), 104);
	{ let i = words2(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64).wrapping_add(7232)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla((cx.fp as u64).wrapping_add(7236), 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64).wrapping_add(7236)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla((cx.fp as u64).wrapping_add(7240), 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words2(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64).wrapping_add(7240)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla((cx.fp as u64).wrapping_add(7244), 104);
	v113 = fla((cx.fp as u64).wrapping_add(10508), 216);
	v114 = ld_u32(((cx.fp as u64).wrapping_add(10508)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64).wrapping_add(7244)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla((cx.fp as u64).wrapping_add(7248), 104);
	v117 = ld_u32(((cx.fp as u64).wrapping_add(10504)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64).wrapping_add(7248)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla((cx.fp as u64).wrapping_add(7252), 104);
	v120 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64).wrapping_add(7252)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla((cx.fp as u64).wrapping_add(7256), 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7256)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla((cx.fp as u64).wrapping_add(7260), 104);
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64).wrapping_add(7260)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla((cx.fp as u64).wrapping_add(7264), 104);
	v131 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(7264)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla((cx.fp as u64).wrapping_add(7268), 104);
	v141 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7268)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64).wrapping_add(7240)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64).wrapping_add(7264)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64).wrapping_add(7236)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla((cx.fp as u64).wrapping_add(7204), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64).wrapping_add(7204)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64).wrapping_add(7268)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64).wrapping_add(7256)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla((cx.fp as u64).wrapping_add(7208), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64).wrapping_add(7268)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64).wrapping_add(7264)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla((cx.fp as u64).wrapping_add(7212), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64).wrapping_add(7260)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla((cx.fp as u64).wrapping_add(7216), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64).wrapping_add(7244)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla((cx.fp as u64).wrapping_add(7220), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64).wrapping_add(7220)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla((cx.fp as u64).wrapping_add(7224), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64).wrapping_add(7224)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64).wrapping_add(7248)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla((cx.fp as u64).wrapping_add(7228), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64).wrapping_add(7228)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla((cx.fp as u64).wrapping_add(7200), 104);
	{ let i = words2(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla((cx.fp as u64).wrapping_add(25600), 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(7168), &v9, 104);
	return ;
}

