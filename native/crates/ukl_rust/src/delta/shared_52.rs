//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn id8faf51f2562c734(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v268: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v279: R<2>;
	let mut v281: u32;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v307: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<4>;
	let mut v868: R<4>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u32;
	let mut v319: bool;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v349: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v331: R<2>;
	let mut v325: u32;
	let mut v327: R<2>;
	let mut v358: u32;
	let mut v359: R<2>;
	let mut v360: u32;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v351: R<2>;
	let mut v877: bool;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v334: u32;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v376: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: bool;
	let mut v879: R<2>;
	let mut v1031: bool;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v894: u32;
	let mut v895: u32;
	let mut v896: bool;
	let mut v880: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: bool;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: bool;
	let mut v1033: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v435: bool;
	let mut v899: u32;
	let mut v901: R<2>;
	let mut v904: R<2>;
	let mut v922: R<2>;
	let mut v926: R<2>;
	let mut v927: u32;
	let mut v928: u64;
	let mut v929: u32;
	let mut v930: u32;
	let mut v934: R<2>;
	let mut v935: R<4>;
	let mut v1043: u32;
	let mut v1044: u32;
	let mut v1034: R<2>;
	let mut v1035: bool;
	let mut v390: u32;
	let mut v396: u32;
	let mut v397: bool;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v938: R<2>;
	let mut v942: R<2>;
	let mut v940: R<2>;
	let mut v936: bool;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1049: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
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
	let mut v909: u32;
	let mut v911: R<2>;
	let mut v914: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: R<4>;
	let mut v1015: R<2>;
	let mut v1057: R<2>;
	let mut v1058: bool;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: R<4>;
	let mut v1093: R<4>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v417: u32;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v466: bool;
	let mut v915: R<2>;
	let mut v916: bool;
	let mut v948: bool;
	let mut v1018: u32;
	let mut v1079: R<2>;
	let mut v1061: u32;
	let mut v1062: R<2>;
	let mut v1063: u32;
	let mut v1068: R<2>;
	let mut v1069: u32;
	let mut v1071: u64;
	let mut v1075: R<2>;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1094: R<2>;
	let mut v1095: bool;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v919: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v953: bool;
	let mut v1102: bool;
	let mut v1247: u64;
	let mut v1248: u64;
	let mut v428: R<2>;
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
	let mut v956: u32;
	let mut v957: u32;
	let mut v958: bool;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: bool;
	let mut v1104: R<2>;
	let mut v509: bool;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v966: R<2>;
	let mut v962: u32;
	let mut v964: R<2>;
	let mut v1119: u32;
	let mut v1120: u32;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v1105: R<2>;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: bool;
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
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: bool;
	let mut v1127: u32;
	let mut v1128: bool;
	let mut v1130: R<2>;
	let mut v1133: R<2>;
	let mut v1145: R<2>;
	let mut v1149: R<2>;
	let mut v1150: u32;
	let mut v1151: u64;
	let mut v1152: u32;
	let mut v1153: u32;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<4>;
	let mut v524: u32;
	let mut v525: u32;
	let mut v526: u32;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v971: u32;
	let mut v973: R<2>;
	let mut v976: R<2>;
	let mut v1134: R<2>;
	let mut v1135: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v1139: bool;
	let mut v1163: R<2>;
	let mut v1167: R<2>;
	let mut v1165: R<2>;
	let mut v1161: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v531: bool;
	let mut v595: R<2>;
	let mut v617: u64;
	let mut v618: bool;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: bool;
	let mut v1142: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1174: R<4>;
	let mut v1238: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v622: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: bool;
	let mut v996: R<2>;
	let mut v997: R<4>;
	let mut v1175: bool;
	let mut v1241: u32;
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
	let mut v1001: u32;
	let mut v1003: R<2>;
	let mut v1004: u32;
	let mut v1007: R<4>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: bool;
	let mut v559: u32;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v562: R<2>;
	let mut v631: bool;
	let mut v1011: R<2>;
	let mut v1183: u32;
	let mut v1184: u32;
	let mut v1185: R<2>;
	let mut v1186: R<2>;
	let mut v1187: R<2>;
	let mut v1188: bool;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v1191: u32;
	let mut v1192: bool;
	let mut v1193: R<2>;
	let mut v1196: R<2>;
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
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1199: R<2>;
	let mut v1200: R<2>;
	let mut v1201: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v659: R<2>;
	let mut v671: bool;
	let mut v1204: u32;
	let mut v1205: R<2>;
	let mut v1206: u32;
	let mut v1211: R<2>;
	let mut v1212: u32;
	let mut v1214: u64;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1221: R<2>;
	let mut v1223: R<4>;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1229: R<4>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v576: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v1230: R<2>;
	let mut v1231: bool;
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
	let mut v1234: R<2>;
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
									v213 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									if ((v213 != 4294967295u32)) {
										v217 = ic13004f6f291594b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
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
							v262 = splat(if v261 { u32::MAX } else { 0 });
							v263 = and_r(v246, v262);
							v264 = any(&v263);
							if v264 {
								'b40: {
									if v264 {
										(v272, v273, v274, v275, v276, v277) = (v263, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l39: loop {
											'b49: {
												v279 = add_r(splat(v174.wrapping_mul(8u32) as u32), v273);
												v281 = (((base_on(&v272, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v284 = add_r(add_r(splat(v281 as u32), mul_r(splat(128u32 as u32), v279)), splat(8u32 as u32));
												v287 = ld_u32(base_on(&v272, 0u64.wrapping_add((v165 as u64))), ix_on(v272, v284), 1);
												v289 = bsl_r(v272, cne_r(v287, splat(0u32 as u32)), v274);
												v290 = (words2(v289)[first(&v272) & 7] != 0);
												if ((!v290)) {
													(v300, v301, v302) = (v275, v276, v277);
													break 'b49;
												} else {
													v307 = any(&v272);
													if v307 {
														v309 = bsl_r(v272, splat(if true { u32::MAX } else { 0 }), v275);
														v310 = add_r(splat(5u32 as u32), v273);
														v314 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v272, v310), 4);
														v315 = (words2(v314)[first(&v272) & 7] as u32);
														v316 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v272, v87, v315);
														v318 = (((v316.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v319 = (v318 == 810440018u32);
														v320 = bsl_r(v272, splat(if v319 { u32::MAX } else { 0 }), v276);
														v321 = v319;
														if v321 {
															v325 = (((v316.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v327 = bsl_r(v272, add_r(v277, splat(v325 as u32)), v277);
															(v300, v301, v302) = (v309, v320, v327);
															break 'b49;
														} else {
															(v300, v301, v302) = (v309, v320, v277);
															break 'b49;
														}
													} else {
														(v300, v301, v302) = (v275, v276, v277);
														break 'b49;
													}
												}
											}
											v303 = bic_r(v272, v245);
											v304 = any(&v303);
											if v304 {
												v331 = bsl_r(v303, add_r(v273, splat(1u32 as u32)), v273);
												if v304 {
													v334 = (words2(v331)[first(&v303) & 7] as u32);
													if ((v334 < 8u32)) {
														(v272, v273, v274, v275, v276, v277) = (v303, v331, v289, v300, v301, v302);
														continue 'l39;
													} else {
														(v293, v294) = (v302, v300);
														break 'b40;
													}
												} else {
													(v293, v294) = (v302, v300);
													break 'b40;
												}
											} else {
												(v293, v294) = (v302, v300);
												break 'b40;
											}
										}
									} else {
										(v293, v294) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b40;
									}
								}
								v295 = bic_r(v263, v245);
								v296 = any(&v295);
								if v296 {
									(v342, v343, v344, v345, v346, v347, v348) = (v295, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v293);
									'l52: loop {
										'b68: {
											v349 = any(&v342);
											if v349 {
												v358 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v359 = bsl_r(v342, splat(v358 as u32), v344);
												v360 = v358;
												v362 = clt_r(v343, splat(v360 as u32));
												v363 = and_r(v342, v362);
												v364 = any(&v363);
												if v364 {
													'b83: {
														v367 = mul_r(splat(8u32 as u32), v343);
														v370 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v367, splat(4u32 as u32))));
														v373 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v363, v370), 1);
														v374 = bsl_r(v363, v373, v345);
														v375 = (words2(v374)[first(&v363) & 7] as u32);
														v376 = (v375 != 4294967295u32);
														if v376 {
															v381 = bsl_r(v363, splat(if ((v375.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v376 { u32::MAX } else { 0 }));
															v384 = v381;
															break 'b83;
														} else {
															v384 = splat(if v376 { u32::MAX } else { 0 });
															break 'b83;
														}
													}
													'b104: {
														v385 = v384;
														v386 = and_r(v363, v385);
														v387 = any(&v386);
														if v387 {
															v390 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v396 = (((v165.wrapping_add(((v390.wrapping_add(128u32.wrapping_mul(v375)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v397 = (v396 != 0u32);
															v398 = bsl_r(v386, splat(if v397 { u32::MAX } else { 0 }), v346);
															v399 = v397;
															v400 = bsl_r(v386, splat(if v399 { u32::MAX } else { 0 }), v384);
															(v403, v404) = (v400, v398);
															break 'b104;
														} else {
															(v403, v404) = (v384, v346);
															break 'b104;
														}
													}
													'b131: {
														v405 = v403;
														v406 = and_r(v363, v405);
														v407 = any(&v406);
														if v407 {
															v411 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v367, splat(2u32 as u32))));
															v414 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v406, v411), 1);
															v415 = bsl_r(v406, v414, v347);
															v416 = (words2(v415)[first(&v406) & 7] as u32);
															v417 = ifd280203b00b7912(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v406, v87, v416);
															v419 = bsl_r(v406, add_r(v348, splat(v417 as u32)), v348);
															(v422, v423) = (v415, v419);
															break 'b131;
														} else {
															(v422, v423) = (v347, v348);
															break 'b131;
														}
													}
													v424 = bic_r(v363, v245);
													v425 = any(&v424);
													if v425 {
														v428 = bsl_r(v424, add_r(v343, splat(1u32 as u32)), v343);
														(v342, v343, v344, v345, v346, v347, v348) = (v424, v428, v359, v374, v404, v422, v423);
														continue 'l52;
													} else {
														v351 = v423;
														break 'b68;
													}
												} else {
													v351 = v348;
													break 'b68;
												}
											} else {
												v351 = v348;
												break 'b68;
											}
										}
										v352 = bic_r(v295, v245);
										v353 = v294;
										v354 = and_r(v352, v353);
										v355 = any(&v354);
										if v355 {
											(v433, v434) = (v354, splat(16u32 as u32));
											'l84: loop {
												'b107: {
													v435 = any(&v433);
													if v435 {
														v448 = clt_r(v434, mul_r(splat(2u32 as u32), v351));
														v449 = and_r(v433, v448);
														v450 = any(&v449);
														if v450 {
															v454 = bsl_r(v449, mul_r(v434, splat(2u32 as u32)), v434);
															v455 = bic_r(v449, v245);
															(v433, v434) = (v455, v454);
															continue 'l84;
														} else {
															break 'b107;
														}
													} else {
														break 'b107;
													}
												}
												v437 = bic_r(v354, v245);
												v439 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v434));
												v440 = (words2(v439)[first(&v437) & 7] as u32);
												v442 = v440.wrapping_add(4u32).wrapping_add(160u32);
												v444 = (((base_on(&v437, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												(v458, v459, v460, v461, v462, v463, v464, v465) = (v437, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v442 as u32));
												'l120: loop {
													'b147: {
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
																'l152: loop {
																	'b171: {
																		v509 = any(&v503);
																		if v509 {
																			v519 = clt_r(v504, splat(v500 as u32));
																			v520 = and_r(v503, v519);
																			v521 = any(&v520);
																			if v521 {
																				'b191: {
																					v524 = (words2(v459)[first(&v520) & 7] as u32);
																					v525 = (words2(v504)[first(&v520) & 7] as u32);
																					v526 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525);
																					if ((v526 == 0u32)) {
																						(v536, v537, v538, v539) = (v505, v506, v507, v508);
																						break 'b191;
																					} else {
																						v531 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525, v526);
																						if ((!v531)) {
																							(v536, v537, v538, v539) = (v505, v506, v507, v508);
																							break 'b191;
																						} else {
																							if v521 {
																								'b221: {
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
																										break 'b221;
																									} else {
																										v562 = bsl_r(v520, splat(0u32 as u32), v506);
																										v564 = v562;
																										break 'b221;
																									}
																								}
																								(v566, v567) = (v520, splat(16u32 as u32));
																								'l226: loop {
																									'b240: {
																										v568 = any(&v566);
																										if v568 {
																											v580 = clt_r(v567, mul_r(splat(2u32 as u32), v564));
																											v581 = and_r(v566, v580);
																											v582 = any(&v581);
																											if v582 {
																												v586 = bsl_r(v581, mul_r(v567, splat(2u32 as u32)), v567);
																												v587 = bic_r(v581, v245);
																												(v566, v567) = (v587, v586);
																												continue 'l226;
																											} else {
																												break 'b240;
																											}
																										} else {
																											break 'b240;
																										}
																									}
																									v570 = bic_r(v520, v245);
																									v572 = bsl_r(v570, add_r(v507, splat(1u32 as u32)), v507);
																									v576 = bsl_r(v570, add_r(v508, mul_r(splat(4u32 as u32), add_r(v567, v564))), v508);
																									(v536, v537, v538, v539) = (v554, v564, v572, v576);
																									break 'b191;
																								}
																							} else {
																								(v536, v537, v538, v539) = (v505, v506, v507, v508);
																								break 'b191;
																							}
																						}
																					}
																				}
																				v540 = bic_r(v520, v245);
																				v541 = any(&v540);
																				if v541 {
																					v591 = bsl_r(v540, add_r(v504, splat(1u32 as u32)), v504);
																					(v503, v504, v505, v506, v507, v508) = (v540, v591, v536, v537, v538, v539);
																					continue 'l152;
																				} else {
																					(v511, v512, v513, v514) = (v536, v537, v538, v539);
																					break 'b171;
																				}
																			} else {
																				(v511, v512, v513, v514) = (v505, v506, v507, v508);
																				break 'b171;
																			}
																		} else {
																			(v511, v512, v513, v514) = (v505, v506, v507, v508);
																			break 'b171;
																		}
																	}
																	v515 = bic_r(v475, v245);
																	v516 = any(&v515);
																	if v516 {
																		v595 = bsl_r(v515, add_r(v459, splat(1u32 as u32)), v459);
																		(v458, v459, v460, v461, v462, v463, v464, v465) = (v515, v595, v486, v495, v511, v512, v513, v514);
																		continue 'l120;
																	} else {
																		(v468, v469) = (v513, v514);
																		break 'b147;
																	}
																}
															} else {
																(v468, v469) = (v464, v465);
																break 'b147;
															}
														} else {
															(v468, v469) = (v464, v465);
															break 'b147;
														}
													}
													v470 = bic_r(v437, v245);
													v471 = any(&v470);
													if v471 {
														'b172: {
															v599 = cgt_r(v468, splat(8u32 as u32));
															v600 = and_r(v470, v599);
															v601 = any(&v600);
															if v601 {
																{ let a = [(v250.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v600); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																v606 = v112.wrapping_add(360u64);
																(((v606 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v609 = orr_r(v245, v600);
																v612 = v609;
																break 'b172;
															} else {
																v612 = v245;
																break 'b172;
															}
														}
														v613 = bic_r(v470, v612);
														v614 = any(&v613);
														if v614 {
															v617 = (l64(cat_w(v469, R([vdupq_n_u32(0); 2])))[first(&v613) & 7] as u64);
															v618 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v112, 15u32, v617);
															if ((!v618)) {
																v622 = orr_r(v612, v613);
																v268 = v622;
																break 'b38;
															} else {
																if v614 {
																	v625 = (((v181 as u64)) as *const u32).read_unaligned();
																	v626 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v87, v625);
																	(v629, v630) = (v613, splat(0u32 as u32));
																	'l216: loop {
																		'b229: {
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
																						continue 'l216;
																					} else {
																						break 'b229;
																					}
																				} else {
																					break 'b229;
																				}
																			} else {
																				break 'b229;
																			}
																		}
																		v633 = bic_r(v613, v612);
																		if any(&v633) { (((v626.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v434)[last(&v633)] as u32)); }
																		v636 = (words2(v439)[first(&v633) & 7] as u32);
																		if any(&v633) { (((v626.wrapping_add(((v636 as u64))) as u64)) as *mut u32).write_unaligned((words2(v468)[last(&v633)] as u32)); }
																		v641 = v636.wrapping_add(4u32).wrapping_add(160u32);
																		(v662, v663, v664, v665, v666, v667, v668, v669, v670) = (v633, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v641 as u32));
																		'l235: loop {
																			'b246: {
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
																						'l249: loop {
																							'b256: {
																								v713 = any(&v706);
																								if v713 {
																									v724 = clt_r(v707, splat(v703 as u32));
																									v725 = and_r(v706, v724);
																									v726 = any(&v725);
																									if v726 {
																										'b261: {
																											v729 = (words2(v663)[first(&v725) & 7] as u32);
																											v730 = (words2(v707)[first(&v725) & 7] as u32);
																											v731 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730);
																											if ((v731 == 0u32)) {
																												(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																												break 'b261;
																											} else {
																												v736 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730, v731);
																												if ((!v736)) {
																													(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																													break 'b261;
																												} else {
																													if v726 {
																														'b270: {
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
																																break 'b270;
																															} else {
																																v773 = bsl_r(v725, splat(0u32 as u32), v711);
																																v775 = v773;
																																break 'b270;
																															}
																														}
																														(v777, v778) = (v725, splat(16u32 as u32));
																														'l271: loop {
																															'b276: {
																																v779 = any(&v777);
																																if v779 {
																																	v808 = clt_r(v778, mul_r(splat(2u32 as u32), v775));
																																	v809 = and_r(v777, v808);
																																	v810 = any(&v809);
																																	if v810 {
																																		v814 = bsl_r(v809, mul_r(v778, splat(2u32 as u32)), v778);
																																		v815 = bic_r(v809, v612);
																																		(v777, v778) = (v815, v814);
																																		continue 'l271;
																																	} else {
																																		break 'b276;
																																	}
																																} else {
																																	break 'b276;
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
																															'l277: loop {
																																'b282: {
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
																																				continue 'l277;
																																			} else {
																																				break 'b282;
																																			}
																																		} else {
																																			break 'b282;
																																		}
																																	} else {
																																		break 'b282;
																																	}
																																}
																																v822 = bic_r(v781, v612);
																																v826 = bsl_r(v822, add_r(v712, mul_r(splat(4u32 as u32), add_r(v778, v775))), v712);
																																v828 = bsl_r(v822, add_r(v709, splat(1u32 as u32)), v709);
																																(v741, v742, v743, v744, v745) = (v751, v828, v765, v775, v826);
																																break 'b261;
																															}
																														}
																													} else {
																														(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																														break 'b261;
																													}
																												}
																											}
																										}
																										v746 = bic_r(v725, v612);
																										v747 = any(&v746);
																										if v747 {
																											v850 = bsl_r(v746, add_r(v707, splat(1u32 as u32)), v707);
																											(v706, v707, v708, v709, v710, v711, v712) = (v746, v850, v741, v742, v743, v744, v745);
																											continue 'l249;
																										} else {
																											(v715, v716, v717, v718, v719) = (v741, v742, v743, v744, v745);
																											break 'b256;
																										}
																									} else {
																										(v715, v716, v717, v718, v719) = (v708, v709, v710, v711, v712);
																										break 'b256;
																									}
																								} else {
																									(v715, v716, v717, v718, v719) = (v708, v709, v710, v711, v712);
																									break 'b256;
																								}
																							}
																							v720 = bic_r(v678, v612);
																							v721 = any(&v720);
																							if v721 {
																								v854 = bsl_r(v720, add_r(v663, splat(1u32 as u32)), v663);
																								(v662, v663, v664, v665, v666, v667, v668, v669, v670) = (v720, v854, v689, v698, v715, v716, v717, v718, v719);
																								continue 'l235;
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
																			v673 = bic_r(v633, v612);
																			v674 = any(&v673);
																			if v674 {
																				(((v250.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v434)[last(&v673)] as u32));
																				v268 = v612;
																				break 'b38;
																			} else {
																				v268 = v612;
																				break 'b38;
																			}
																		}
																	}
																} else {
																	v268 = v612;
																	break 'b38;
																}
															}
														} else {
															v268 = v612;
															break 'b38;
														}
													} else {
														v268 = v245;
														break 'b38;
													}
												}
											}
										} else {
											v268 = v245;
											break 'b38;
										}
									}
								} else {
									v268 = v245;
									break 'b38;
								}
							} else {
								v268 = v245;
								break 'b38;
							}
						}
						v269 = bic_r(v246, v268);
						v270 = any(&v269);
						if v270 {
							'b54: {
								if v270 {
									(v863, v864, v865, v866) = (v269, splat(0u32 as u32), splat(v54 as u32), splat64(0u64 as u64));
									'l53: loop {
										(v874, v875, v876) = (v863, splat(0u32 as u32), splat(0u32 as u32));
										'l61: loop {
											'b80: {
												v877 = any(&v874);
												if v877 {
													v889 = clt_r(v875, splat(v176 as u32));
													v890 = and_r(v874, v889);
													v891 = any(&v890);
													if v891 {
														'b96: {
															v894 = (words2(v875)[first(&v890) & 7] as u32);
															v895 = ib8af317dd3747736(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v890, v87, v156, v159, v162, v165, v177, v168, v171, v894, v172, v174);
															v896 = (v895 != 4294967295u32);
															if v896 {
																v899 = iec4805826488c37c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v890, v156, v165, v168, v894, v172);
																v901 = bsl_r(v890, ceq_r(splat(v899 as u32), v864), splat(if v896 { u32::MAX } else { 0 }));
																v904 = v901;
																break 'b96;
															} else {
																v904 = splat(if v896 { u32::MAX } else { 0 });
																break 'b96;
															}
														}
														'b121: {
															v905 = v904;
															v906 = and_r(v890, v905);
															v907 = any(&v906);
															if v907 {
																v909 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v906, v171, v895);
																v911 = bsl_r(v906, add_r(v876, splat(v909 as u32)), v876);
																v914 = v911;
																break 'b121;
															} else {
																v914 = v876;
																break 'b121;
															}
														}
														v915 = bic_r(v890, v268);
														v916 = any(&v915);
														if v916 {
															v919 = bsl_r(v915, add_r(v875, splat(1u32 as u32)), v875);
															(v874, v875, v876) = (v915, v919, v914);
															continue 'l61;
														} else {
															v879 = v914;
															break 'b80;
														}
													} else {
														v879 = v876;
														break 'b80;
													}
												} else {
													v879 = v876;
													break 'b80;
												}
											}
											'b99: {
												v880 = bic_r(v863, v268);
												v882 = ceq_r(v879, splat(0u32 as u32));
												v883 = and_r(v880, v882);
												v884 = bic_r(v880, v883);
												v885 = bic_r(v884, v268);
												v886 = any(&v885);
												if v886 {
													'b110: {
														v922 = add_r(splat(5u32 as u32), v864);
														v926 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v885, v922), 4);
														v927 = (words2(v926)[first(&v885) & 7] as u32);
														v928 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v885, v87, v927);
														v929 = (words2(v879)[first(&v885) & 7] as u32);
														v930 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v885, v928, v929);
														if ((v930 == 4294967295u32)) {
															v938 = bsl_r(v885, splat(268435455u32 as u32), v865);
															v942 = v938;
															break 'b110;
														} else {
															v940 = bsl_r(v885, splat(v930 as u32), v865);
															v942 = v940;
															break 'b110;
														}
													}
													(v944, v945, v946, v947) = (v885, splat(0u32 as u32), v942, v866);
													'l122: loop {
														v948 = any(&v944);
														if v948 {
															v951 = clt_r(v945, splat(v176 as u32));
															v952 = and_r(v944, v951);
															v953 = any(&v952);
															if v953 {
																'b164: {
																	v956 = (words2(v945)[first(&v952) & 7] as u32);
																	v957 = ib8af317dd3747736(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v952, v87, v156, v159, v162, v165, v177, v168, v171, v956, v172, v174);
																	v958 = (v957 == 4294967295u32);
																	if v958 {
																		v966 = splat(if v958 { u32::MAX } else { 0 });
																		break 'b164;
																	} else {
																		v962 = iec4805826488c37c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v952, v156, v165, v168, v956, v172);
																		v964 = bsl_r(v952, cne_r(splat(v962 as u32), v864), splat(if v958 { u32::MAX } else { 0 }));
																		v966 = v964;
																		break 'b164;
																	}
																}
																'b185: {
																	v967 = v966;
																	v968 = bic_r(v952, v967);
																	v969 = any(&v968);
																	if v969 {
																		v971 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v968, v171, v957);
																		v973 = bsl_r(v968, splat(if ((v971 == 0u32)) { u32::MAX } else { 0 }), v966);
																		v976 = v973;
																		break 'b185;
																	} else {
																		v976 = v966;
																		break 'b185;
																	}
																}
																'b209: {
																	v977 = v976;
																	v978 = and_r(v952, v977);
																	v979 = bic_r(v952, v978);
																	v980 = bic_r(v979, v268);
																	v981 = any(&v980);
																	if v981 {
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v957).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v946)[last(&v980)] as u32));
																		v991 = cne_r(v946, splat(268435455u32 as u32));
																		v992 = and_r(v980, v991);
																		v993 = any(&v992);
																		if v993 {
																			v1001 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v992, v171, v957);
																			v1003 = bsl_r(v992, add_r(v946, splat(v1001 as u32)), v946);
																			v1004 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v992, v171, v957);
																			v1007 = bsl_w(v992, add64(v947, splat64(((v1004 as u64)) as u64)), v947);
																			(v996, v997) = (v1003, v1007);
																			break 'b209;
																		} else {
																			(v996, v997) = (v946, v947);
																			break 'b209;
																		}
																	} else {
																		(v996, v997) = (v946, v947);
																		break 'b209;
																	}
																}
																v998 = bic_r(v952, v268);
																v999 = any(&v998);
																if v999 {
																	v1011 = bsl_r(v998, add_r(v945, splat(1u32 as u32)), v945);
																	(v944, v945, v946, v947) = (v998, v1011, v996, v997);
																	continue 'l122;
																} else {
																	(v934, v935) = (v942, v997);
																	break 'b99;
																}
															} else {
																(v934, v935) = (v942, v947);
																break 'b99;
															}
														} else {
															(v934, v935) = (v942, v947);
															break 'b99;
														}
													}
												} else {
													(v934, v935) = (v865, v866);
													break 'b99;
												}
											}
											v936 = any(&v880);
											if v936 {
												v1015 = bsl_r(v880, add_r(v864, splat(1u32 as u32)), v864);
												if v936 {
													v1018 = (words2(v1015)[first(&v880) & 7] as u32);
													if ((v1018 < 8u32)) {
														(v863, v864, v865, v866) = (v880, v1015, v934, v935);
														continue 'l53;
													} else {
														v868 = v935;
														break 'b54;
													}
												} else {
													v868 = v935;
													break 'b54;
												}
											} else {
												v868 = v935;
												break 'b54;
											}
										}
									}
								} else {
									v868 = splat64(0u64 as u64);
									break 'b54;
								}
							}
							v869 = bic_r(v269, v268);
							v870 = any(&v869);
							if v870 {
								(v1026, v1027, v1028, v1029, v1030) = (v869, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
								'l71: loop {
									'b91: {
										v1031 = any(&v1026);
										if v1031 {
											v1038 = clt_r(v1027, splat(v176 as u32));
											v1039 = and_r(v1026, v1038);
											v1040 = any(&v1039);
											if v1040 {
												'b113: {
													v1043 = (words2(v1027)[first(&v1039) & 7] as u32);
													v1044 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1039, v156, v165, v168, v1043, v172, v174);
													if ((v1044 == 4294967295u32)) {
														(v1054, v1055, v1056) = (v1028, v1029, v1030);
														break 'b113;
													} else {
														v1049 = ic13004f6f291594b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1039, v156, v165, v168, v1043, v172);
														if ((!v1049)) {
															(v1054, v1055, v1056) = (v1028, v1029, v1030);
															break 'b113;
														} else {
															if v1040 {
																v1061 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v1062 = bsl_r(v1039, splat(v1061 as u32), v1028);
																v1063 = v1061;
																v1068 = bsl_r(v1039, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1063 as u32), v1027), splat(3u32 as u32)))), v1029);
																v1069 = (words2(v1068)[first(&v1039) & 7] as u32);
																v1071 = v168.wrapping_add(((v1069 as u64)));
																(((v1071 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1030))[last(&v1039)] as u32));
																v1075 = bsl_r(v1039, add_r(v1030, splat(1u32 as u32)), v1030);
																(v1054, v1055, v1056) = (v1062, v1068, v1075);
																break 'b113;
															} else {
																(v1054, v1055, v1056) = (v1028, v1029, v1030);
																break 'b113;
															}
														}
													}
												}
												v1057 = bic_r(v1039, v268);
												v1058 = any(&v1057);
												if v1058 {
													v1079 = bsl_r(v1057, add_r(v1027, splat(1u32 as u32)), v1027);
													(v1026, v1027, v1028, v1029, v1030) = (v1057, v1079, v1054, v1055, v1056);
													continue 'l71;
												} else {
													v1033 = v1056;
													break 'b91;
												}
											} else {
												v1033 = v1030;
												break 'b91;
											}
										} else {
											v1033 = v1030;
											break 'b91;
										}
									}
									v1034 = bic_r(v869, v268);
									v1035 = any(&v1034);
									if v1035 {
										'b130: {
											(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v1033)[last(&v1034)] as u32));
											if v1035 {
												(v1086, v1087, v1088, v1089, v1090, v1091) = (v1034, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v868);
												'l129: loop {
													(v1099, v1100, v1101) = (v1086, splat(0u32 as u32), splat(0u32 as u32));
													'l140: loop {
														'b159: {
															v1102 = any(&v1099);
															if v1102 {
																v1114 = clt_r(v1100, splat(v176 as u32));
																v1115 = and_r(v1099, v1114);
																v1116 = any(&v1115);
																if v1116 {
																	'b175: {
																		v1119 = (words2(v1100)[first(&v1115) & 7] as u32);
																		v1120 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1115, v156, v165, v168, v1119, v172, v174);
																		v1121 = ceq_r(splat(v1120 as u32), v1087);
																		v1122 = v1121;
																		v1123 = and_r(v1115, v1122);
																		v1124 = any(&v1123);
																		if v1124 {
																			v1127 = (words2(v1100)[first(&v1123) & 7] as u32);
																			v1128 = ic13004f6f291594b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1123, v156, v165, v168, v1127, v172);
																			v1130 = bsl_r(v1123, splat(if ((!v1128)) { u32::MAX } else { 0 }), v1121);
																			v1133 = v1130;
																			break 'b175;
																		} else {
																			v1133 = v1121;
																			break 'b175;
																		}
																	}
																	v1134 = v1133;
																	v1135 = and_r(v1115, v1134);
																	v1137 = bsl_r(v1135, add_r(v1101, splat(1u32 as u32)), v1101);
																	v1138 = bic_r(v1115, v268);
																	v1139 = any(&v1138);
																	if v1139 {
																		v1142 = bsl_r(v1138, add_r(v1100, splat(1u32 as u32)), v1100);
																		(v1099, v1100, v1101) = (v1138, v1142, v1137);
																		continue 'l140;
																	} else {
																		v1104 = v1137;
																		break 'b159;
																	}
																} else {
																	v1104 = v1101;
																	break 'b159;
																}
															} else {
																v1104 = v1101;
																break 'b159;
															}
														}
														'b178: {
															v1105 = bic_r(v1086, v268);
															v1107 = ceq_r(v1104, splat(0u32 as u32));
															v1108 = and_r(v1105, v1107);
															v1109 = bic_r(v1105, v1108);
															v1110 = bic_r(v1109, v268);
															v1111 = any(&v1110);
															if v1111 {
																'b188: {
																	v1145 = add_r(splat(5u32 as u32), v1087);
																	v1149 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v1110, v1145), 4);
																	v1150 = (words2(v1149)[first(&v1110) & 7] as u32);
																	v1151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1110, v87, v1150);
																	v1152 = (words2(v1104)[first(&v1110) & 7] as u32);
																	v1153 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1110, v1151, v1152);
																	if ((v1153 == 4294967295u32)) {
																		v1163 = bsl_r(v1110, splat(268435455u32 as u32), v1088);
																		v1167 = v1163;
																		break 'b188;
																	} else {
																		v1165 = bsl_r(v1110, splat(v1153 as u32), v1088);
																		v1167 = v1165;
																		break 'b188;
																	}
																}
																(v1169, v1170, v1171, v1172, v1173, v1174) = (v1110, splat(0u32 as u32), v1089, v1090, v1167, v1091);
																'l198: loop {
																	v1175 = any(&v1169);
																	if v1175 {
																		v1178 = clt_r(v1170, splat(v176 as u32));
																		v1179 = and_r(v1169, v1178);
																		v1180 = any(&v1179);
																		if v1180 {
																			'b230: {
																				v1183 = (words2(v1170)[first(&v1179) & 7] as u32);
																				v1184 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1179, v156, v165, v168, v1183, v172, v174);
																				v1185 = cne_r(splat(v1184 as u32), v1087);
																				v1186 = v1185;
																				v1187 = bic_r(v1179, v1186);
																				v1188 = any(&v1187);
																				if v1188 {
																					v1191 = (words2(v1170)[first(&v1187) & 7] as u32);
																					v1192 = ic13004f6f291594b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1187, v156, v165, v168, v1191, v172);
																					v1193 = bsl_r(v1187, splat(if v1192 { u32::MAX } else { 0 }), v1185);
																					v1196 = v1193;
																					break 'b230;
																				} else {
																					v1196 = v1185;
																					break 'b230;
																				}
																			}
																			'b243: {
																				v1197 = v1196;
																				v1198 = and_r(v1179, v1197);
																				v1199 = bic_r(v1179, v1198);
																				v1200 = bic_r(v1199, v268);
																				v1201 = any(&v1200);
																				if v1201 {
																					v1204 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1205 = bsl_r(v1200, splat(v1204 as u32), v1171);
																					v1206 = v1204;
																					v1211 = bsl_r(v1200, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1206 as u32), v1170), splat(3u32 as u32)))), v1172);
																					v1212 = (words2(v1211)[first(&v1200) & 7] as u32);
																					v1214 = v168.wrapping_add(((v1212 as u64)));
																					(((v1214 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1173))[last(&v1200)] as u32));
																					v1218 = cne_r(v1173, splat(268435455u32 as u32));
																					v1219 = and_r(v1200, v1218);
																					v1221 = bsl_r(v1219, add_r(v1173, splat(1u32 as u32)), v1173);
																					v1223 = bsl_w(v1219, add64(v1174, splat64(1u64 as u64)), v1174);
																					(v1226, v1227, v1228, v1229) = (v1205, v1211, v1221, v1223);
																					break 'b243;
																				} else {
																					(v1226, v1227, v1228, v1229) = (v1171, v1172, v1173, v1174);
																					break 'b243;
																				}
																			}
																			v1230 = bic_r(v1179, v268);
																			v1231 = any(&v1230);
																			if v1231 {
																				v1234 = bsl_r(v1230, add_r(v1170, splat(1u32 as u32)), v1170);
																				(v1169, v1170, v1171, v1172, v1173, v1174) = (v1230, v1234, v1226, v1227, v1228, v1229);
																				continue 'l198;
																			} else {
																				(v1157, v1158, v1159, v1160) = (v1167, v1226, v1227, v1229);
																				break 'b178;
																			}
																		} else {
																			(v1157, v1158, v1159, v1160) = (v1167, v1171, v1172, v1174);
																			break 'b178;
																		}
																	} else {
																		(v1157, v1158, v1159, v1160) = (v1167, v1171, v1172, v1174);
																		break 'b178;
																	}
																}
															} else {
																(v1157, v1158, v1159, v1160) = (v1088, v1089, v1090, v1091);
																break 'b178;
															}
														}
														v1161 = any(&v1105);
														if v1161 {
															v1238 = bsl_r(v1105, add_r(v1087, splat(1u32 as u32)), v1087);
															if v1161 {
																v1241 = (words2(v1238)[first(&v1105) & 7] as u32);
																if ((v1241 < 8u32)) {
																	(v1086, v1087, v1088, v1089, v1090, v1091) = (v1105, v1238, v1157, v1158, v1159, v1160);
																	continue 'l129;
																} else {
																	v1093 = v1160;
																	break 'b130;
																}
															} else {
																v1093 = v1160;
																break 'b130;
															}
														} else {
															v1093 = v1160;
															break 'b130;
														}
													}
												}
											} else {
												v1093 = v868;
												break 'b130;
											}
										}
										v1094 = bic_r(v1034, v268);
										v1095 = any(&v1094);
										if v1095 {
											v1247 = v250.wrapping_add(344u64);
											v1248 = (((v1247 as u64)) as *const u64).read_unaligned();
											(((v1247 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1248 as u64), v1093))[last(&v1094)] as u64));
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

/// `fx_rounds_own`, called.
pub(super) unsafe fn id930446662487097(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `clif_f16_end_stated`, called.
#[inline]
pub(super) unsafe fn id936070a1b151071(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: R<4>;
	v0 = k;
	v6 = i14329869d2c76af5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i330fe2aefa908178(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<2, 4>(v7)));
}

/// `rl_cell`, called.
pub(super) unsafe fn id956938ca7b12533(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: i64;
	let mut v29: i64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: i64;
	let mut v44: bool;
	let mut v57: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: bool;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v74: i64;
	'b3: {
		v1 = k;
		v18 = i67798bdb3580b62f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = ib8b5b1dbfe65381b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, a3, a4);
			v22 = (cx.fp as u64).wrapping_add(15616);
			i71ddea7bf67dc3de(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, v21);
			v24 = (cx.fp as u64).wrapping_add(27648);
			core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 80);
			v26 = id4b8dfa2b3569724(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, v22, a4, v18);
			v29 = v26;
			break 'b3;
		} else {
			v31 = 0u32;
			'l4: loop {
				'b9: {
					v32 = (cx.fp as u64).wrapping_add(7168);
					v35 = v32.wrapping_add((((v31 as u64)).wrapping_mul(8u64)));
					v36 = 11u32.wrapping_add(v31);
					v37 = ib8b5b1dbfe65381b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, a3, a4);
					v38 = (cx.fp as u64).wrapping_add(15616);
					i71ddea7bf67dc3de(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, v37);
					v40 = (cx.fp as u64).wrapping_add(27648);
					core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 80);
					v42 = id4b8dfa2b3569724(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, v38, a4, v36);
					(((v35 as u64)) as *mut i64).write_unaligned(v42);
					v44 = any(&v1);
					if v44 {
						v57 = v31.wrapping_add(1u32);
						if v44 {
							if ((v57 < 4u32)) {
								v31 = v57;
								continue 'l4;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v52 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v53 = (cx.fp as u64).wrapping_add(8192);
				v54 = i5a87effe120a75a6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v52, v32, v53);
				if ((!v54)) {
					v29 = (0i64 as i64);
					break 'b3;
				} else {
					v66 = (((v53 as u64)) as *const u32).read_unaligned();
					v67 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v66);
					v68 = (cx.fp as u64).wrapping_add(8196);
					v69 = (((v68 as u64)) as *const u32).read_unaligned();
					v73 = (((v67.wrapping_add(((v69.wrapping_add(324u32) as u64))) as u64)) as *const u32).read_unaligned();
					v74 = (v73 as i64);
					v29 = v74;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `probe_cmp_at`, called.
pub(super) unsafe fn id95e50a3433aeec3(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v15: u32;
	let mut v16: i32;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v15 = (((v8.wrapping_add(((v10.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v16 = idf9bb1d747cdc572(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v7, v15, a2);
	return v16;
}

/// `enc_pick`, called.
pub(super) unsafe fn id989a18959303cec(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: bool;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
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
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v109: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: i64;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: i64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: i64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	v4 = k;
	v13 = (cx.fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v13 as u64) as *mut u8, 248);
	v15 = (cx.fp as u64).wrapping_add(88);
	v16 = ((((v15 as u64)) as *const u8).read_unaligned() != 0);
	if v16 {
		v18 = v13.wrapping_add(96u64);
		v19 = (cx.fp as u64).wrapping_add(12800);
		core::ptr::copy((v18 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v22 = (cx.fp as u64).wrapping_add(7936);
			v23 = (cx.fp as u64).wrapping_add(84);
			v24 = (((v23 as u64)) as *const u32).read_unaligned();
			v25 = (((v13 as u64)) as *const i64).read_unaligned();
			v26 = (cx.fp as u64).wrapping_add(15360);
			(((v26 as u64)) as *mut u32).write_unaligned(0u32);
			v28 = (cx.fp as u64).wrapping_add(15364);
			(((v28 as u64)) as *mut u32).write_unaligned(0u32);
			v30 = (cx.fp as u64).wrapping_add(15368);
			(((v30 as u64)) as *mut u32).write_unaligned(0u32);
			v32 = (cx.fp as u64).wrapping_add(15372);
			(((v32 as u64)) as *mut u32).write_unaligned(0u32);
			v34 = (cx.fp as u64).wrapping_add(15376);
			(((v34 as u64)) as *mut u32).write_unaligned(v24);
			v36 = (cx.fp as u64).wrapping_add(15384);
			(((v36 as u64)) as *mut i64).write_unaligned(v25);
			v38 = (cx.fp as u64).wrapping_add(15392);
			(((v38 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v40 = (cx.fp as u64).wrapping_add(15400);
			(((v40 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v42 = (cx.fp as u64).wrapping_add(15408);
			(((v42 as u64)) as *mut u64).write_unaligned(1u64);
			v44 = (cx.fp as u64).wrapping_add(15416);
			(((v44 as u64)) as *mut u64).write_unaligned(0u64);
			v46 = (cx.fp as u64).wrapping_add(17408);
			core::ptr::copy((v26 as u64) as *const u8, (v46 as u64) as *mut u8, 64);
			v48 = (cx.fp as u64).wrapping_add(9984);
			core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 64);
			core::ptr::copy((v48 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
			v51 = (cx.fp as u64).wrapping_add(200);
			v52 = (((v51 as u64)) as *const u64).read_unaligned();
			v53 = (cx.fp as u64).wrapping_add(208);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			v55 = v52.wrapping_add(v54);
			v56 = (cx.fp as u64).wrapping_add(216);
			v57 = (((v56 as u64)) as *const u64).read_unaligned();
			v58 = (cx.fp as u64).wrapping_add(224);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = v57.wrapping_add(v59);
			v61 = (cx.fp as u64).wrapping_add(192);
			v62 = (((v61 as u64)) as *const u64).read_unaligned();
			if ((v55 < v62)) {
				v67 = v55;
				break 'b5;
			} else {
				v67 = v62;
				break 'b5;
			}
		}
		'b8: {
			v68 = (cx.fp as u64).wrapping_add(232);
			v69 = (((v68 as u64)) as *const u64).read_unaligned();
			if ((v69 < v67)) {
				v72 = (((v68 as u64)) as *const u64).read_unaligned();
				v75 = v72;
				break 'b8;
			} else {
				v75 = v67;
				break 'b8;
			}
		}
		'b13: {
			v76 = (cx.fp as u64).wrapping_add(240);
			v77 = (((v76 as u64)) as *const u64).read_unaligned();
			if ((v77 == v60)) {
				v80 = (((v76 as u64)) as *const u64).read_unaligned();
				if ((v80 < v75)) {
					(((v22 as u64)) as *mut u32).write_unaligned(4u32);
					v85 = (cx.fp as u64).wrapping_add(7940);
					v86 = (cx.fp as u64).wrapping_add(168);
					v87 = (((v86 as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v87);
					v89 = (cx.fp as u64).wrapping_add(7944);
					v90 = (cx.fp as u64).wrapping_add(172);
					v91 = (((v90 as u64)) as *const u32).read_unaligned();
					(((v89 as u64)) as *mut u32).write_unaligned(v91);
					v93 = (cx.fp as u64).wrapping_add(7948);
					v94 = (((v23 as u64)) as *const u32).read_unaligned();
					(((v93 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v99 = (cx.fp as u64).wrapping_add(7984);
					v100 = (((v56 as u64)) as *const u64).read_unaligned();
					(((v99 as u64)) as *mut u64).write_unaligned(v100);
					v102 = (cx.fp as u64).wrapping_add(7992);
					v103 = (((v58 as u64)) as *const u64).read_unaligned();
					(((v102 as u64)) as *mut u64).write_unaligned(v103);
					v105 = (cx.fp as u64).wrapping_add(12800);
					core::ptr::copy((v22 as u64) as *const u8, (v105 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v109 = (((v76 as u64)) as *const u64).read_unaligned();
		if ((v109 == v55)) {
			(((v22 as u64)) as *mut u32).write_unaligned(2u32);
			v113 = (cx.fp as u64).wrapping_add(7940);
			v114 = (cx.fp as u64).wrapping_add(160);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			(((v113 as u64)) as *mut u32).write_unaligned(v115);
			v117 = (cx.fp as u64).wrapping_add(7944);
			v118 = (cx.fp as u64).wrapping_add(164);
			v119 = (((v118 as u64)) as *const u32).read_unaligned();
			(((v117 as u64)) as *mut u32).write_unaligned(v119);
			v121 = (cx.fp as u64).wrapping_add(7948);
			v122 = (cx.fp as u64).wrapping_add(80);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			(((v121 as u64)) as *mut u32).write_unaligned(v123);
			v125 = (cx.fp as u64).wrapping_add(7984);
			v126 = (((v51 as u64)) as *const u64).read_unaligned();
			(((v125 as u64)) as *mut u64).write_unaligned(v126);
			v128 = (cx.fp as u64).wrapping_add(7992);
			v129 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v128 as u64)) as *mut u64).write_unaligned(v129);
			v131 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v22 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v134 = (((v76 as u64)) as *const u64).read_unaligned();
				v135 = (((v68 as u64)) as *const u64).read_unaligned();
				if ((v134 == v135)) {
					v138 = (((v68 as u64)) as *const u64).read_unaligned();
					v139 = (((v61 as u64)) as *const u64).read_unaligned();
					if ((v138 < v139)) {
						(((v22 as u64)) as *mut u32).write_unaligned(3u32);
						v144 = (cx.fp as u64).wrapping_add(7940);
						v145 = (cx.fp as u64).wrapping_add(176);
						v146 = (((v145 as u64)) as *const u32).read_unaligned();
						(((v144 as u64)) as *mut u32).write_unaligned(v146);
						v148 = (cx.fp as u64).wrapping_add(7960);
						v149 = (cx.fp as u64).wrapping_add(24);
						v150 = (((v149 as u64)) as *const i64).read_unaligned();
						(((v148 as u64)) as *mut i64).write_unaligned(v150);
						v152 = (cx.fp as u64).wrapping_add(7968);
						v153 = (cx.fp as u64).wrapping_add(32);
						v154 = (((v153 as u64)) as *const i64).read_unaligned();
						(((v152 as u64)) as *mut i64).write_unaligned(v154);
						v156 = (cx.fp as u64).wrapping_add(7976);
						v157 = (cx.fp as u64).wrapping_add(184);
						v158 = (((v157 as u64)) as *const i64).read_unaligned();
						(((v156 as u64)) as *mut i64).write_unaligned(v158);
						v160 = (cx.fp as u64).wrapping_add(7984);
						v161 = (((v68 as u64)) as *const u64).read_unaligned();
						(((v160 as u64)) as *mut u64).write_unaligned(v161);
						v163 = (cx.fp as u64).wrapping_add(12800);
						core::ptr::copy((v22 as u64) as *const u8, (v163 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v22 as u64)) as *mut u32).write_unaligned(1u32);
			v168 = (cx.fp as u64).wrapping_add(7940);
			v169 = (cx.fp as u64).wrapping_add(160);
			v170 = (((v169 as u64)) as *const u32).read_unaligned();
			(((v168 as u64)) as *mut u32).write_unaligned(v170);
			v172 = (cx.fp as u64).wrapping_add(7984);
			v173 = (((v61 as u64)) as *const u64).read_unaligned();
			(((v172 as u64)) as *mut u64).write_unaligned(v173);
			v175 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v22 as u64) as *const u8, (v175 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `consolidate_passes_items`'s chunk of every lane.
pub(super) unsafe fn id990e4d10f73fadc(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ie4ed1b3adeaf905c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_clear_items_n`, called.
pub(super) unsafe fn id9b1263b4f76a046(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `merge_pscan_items`'s chunk of every lane.
pub(super) unsafe fn id9e4ca9333e1ea10(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	icc05a26e58c8e810(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_clear_inner`, called.
pub(super) unsafe fn ida0f5387069adb85(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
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
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<2>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<2>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<2>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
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
					v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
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
					v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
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
					v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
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
					v224 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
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
					v261 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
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
					v298 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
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
					v335 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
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
					v372 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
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
				v409 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words2(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_encwords`'s chunk of every lane.
pub(super) unsafe fn ida69c68be4361e8d(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i269c0f43cd0b8a4e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

