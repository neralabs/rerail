//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dac14240d150f2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v196: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v217: bool;
	let mut v224: R<1>;
	let mut v236: u64;
	let mut v237: bool;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v229: R<1>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: bool;
	let mut v257: u32;
	let mut v258: bool;
	let mut v261: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v279: R<1>;
	let mut v281: u32;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v307: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u32;
	let mut v319: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v349: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v331: R<1>;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v360: u32;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v351: R<1>;
	let mut v877: bool;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v334: u32;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v376: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v879: R<1>;
	let mut v1031: bool;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v894: u32;
	let mut v895: u32;
	let mut v896: bool;
	let mut v880: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: bool;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: bool;
	let mut v1033: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v435: bool;
	let mut v899: u32;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v922: R<1>;
	let mut v926: R<1>;
	let mut v927: u32;
	let mut v928: u64;
	let mut v929: u32;
	let mut v930: u32;
	let mut v934: R<1>;
	let mut v935: R<2>;
	let mut v1043: u32;
	let mut v1044: u32;
	let mut v1034: R<1>;
	let mut v1035: bool;
	let mut v390: u32;
	let mut v396: u32;
	let mut v397: bool;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v938: R<1>;
	let mut v942: R<1>;
	let mut v940: R<1>;
	let mut v936: bool;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1049: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: u32;
	let mut v442: u32;
	let mut v444: u32;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v909: u32;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: R<2>;
	let mut v1015: R<1>;
	let mut v1057: R<1>;
	let mut v1058: bool;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<2>;
	let mut v1093: R<2>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: u32;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v466: bool;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v948: bool;
	let mut v1018: u32;
	let mut v1079: R<1>;
	let mut v1061: u32;
	let mut v1062: R<1>;
	let mut v1063: u32;
	let mut v1068: R<1>;
	let mut v1069: u32;
	let mut v1071: u64;
	let mut v1075: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1094: R<1>;
	let mut v1095: bool;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v919: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: bool;
	let mut v1102: bool;
	let mut v1247: u64;
	let mut v1248: u64;
	let mut v428: R<1>;
	let mut v480: u32;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v489: u32;
	let mut v494: u32;
	let mut v495: R<1>;
	let mut v496: u32;
	let mut v500: u32;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v956: u32;
	let mut v957: u32;
	let mut v958: bool;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: bool;
	let mut v1104: R<1>;
	let mut v509: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v966: R<1>;
	let mut v962: u32;
	let mut v964: R<1>;
	let mut v1119: u32;
	let mut v1120: u32;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v1105: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v605: R<1>;
	let mut v606: u64;
	let mut v609: R<1>;
	let mut v612: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v1127: u32;
	let mut v1128: bool;
	let mut v1130: R<1>;
	let mut v1133: R<1>;
	let mut v1145: R<1>;
	let mut v1149: R<1>;
	let mut v1150: u32;
	let mut v1151: u64;
	let mut v1152: u32;
	let mut v1153: u32;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<2>;
	let mut v524: u32;
	let mut v525: u32;
	let mut v526: u32;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v971: u32;
	let mut v973: R<1>;
	let mut v976: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: bool;
	let mut v1163: R<1>;
	let mut v1167: R<1>;
	let mut v1165: R<1>;
	let mut v1161: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v531: bool;
	let mut v595: R<1>;
	let mut v617: u64;
	let mut v618: bool;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: bool;
	let mut v1142: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<2>;
	let mut v1238: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v622: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v996: R<1>;
	let mut v997: R<2>;
	let mut v1175: bool;
	let mut v1241: u32;
	let mut v591: R<1>;
	let mut v549: u32;
	let mut v550: u64;
	let mut v552: u32;
	let mut v553: bool;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v625: u32;
	let mut v626: u64;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v1001: u32;
	let mut v1003: R<1>;
	let mut v1004: u32;
	let mut v1007: R<2>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: bool;
	let mut v559: u32;
	let mut v560: R<1>;
	let mut v564: R<1>;
	let mut v562: R<1>;
	let mut v631: bool;
	let mut v1011: R<1>;
	let mut v1183: u32;
	let mut v1184: u32;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: bool;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v1191: u32;
	let mut v1192: bool;
	let mut v1193: R<1>;
	let mut v1196: R<1>;
	let mut v568: bool;
	let mut v650: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v633: R<1>;
	let mut v636: u32;
	let mut v641: u32;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1201: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v659: R<1>;
	let mut v671: bool;
	let mut v1204: u32;
	let mut v1205: R<1>;
	let mut v1206: u32;
	let mut v1211: R<1>;
	let mut v1212: u32;
	let mut v1214: u64;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1221: R<1>;
	let mut v1223: R<2>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<2>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v576: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v1230: R<1>;
	let mut v1231: bool;
	let mut v683: u32;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: u32;
	let mut v692: u32;
	let mut v697: u32;
	let mut v698: R<1>;
	let mut v699: u32;
	let mut v703: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v1234: R<1>;
	let mut v713: bool;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v729: u32;
	let mut v730: u32;
	let mut v731: u32;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v736: bool;
	let mut v854: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v850: R<1>;
	let mut v749: u32;
	let mut v750: u32;
	let mut v751: R<1>;
	let mut v752: u32;
	let mut v753: u32;
	let mut v755: R<1>;
	let mut v760: u32;
	let mut v761: u64;
	let mut v763: u32;
	let mut v764: bool;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v775: R<1>;
	let mut v773: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v786: R<1>;
	let mut v788: R<2>;
	let mut v791: R<1>;
	let mut v795: R<1>;
	let mut v799: R<1>;
	let mut v801: R<2>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v837: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v822: R<1>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v846: R<1>;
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
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = (cx.fp as u64).wrapping_add(24064);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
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
									v212 = (words1(v192)[first(&v208) & 7] as u32);
									v213 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									if ((v213 != 4294967295u32)) {
										v217 = i5c8b56ad46329ba5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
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
						v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v236 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 7] as u64);
							v237 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v236);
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
							v250 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v246, v87, v249);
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
												v290 = (words1(v289)[first(&v272) & 7] != 0);
												if ((!v290)) {
													(v300, v301, v302) = (v275, v276, v277);
													break 'b49;
												} else {
													v307 = any(&v272);
													if v307 {
														v309 = bsl_r(v272, splat(if true { u32::MAX } else { 0 }), v275);
														v310 = add_r(splat(5u32 as u32), v273);
														v314 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v272, v310), 4);
														v315 = (words1(v314)[first(&v272) & 7] as u32);
														v316 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v272, v87, v315);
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
													v334 = (words1(v331)[first(&v303) & 7] as u32);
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
														v375 = (words1(v374)[first(&v363) & 7] as u32);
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
															v416 = (words1(v415)[first(&v406) & 7] as u32);
															v417 = i69c5c09260c75fb2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v406, v87, v416);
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
												v440 = (words1(v439)[first(&v437) & 7] as u32);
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
																v487 = (words1(v486)[first(&v475) & 7] as u32);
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
																					v524 = (words1(v459)[first(&v520) & 7] as u32);
																					v525 = (words1(v504)[first(&v520) & 7] as u32);
																					v526 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525);
																					if ((v526 == 0u32)) {
																						(v536, v537, v538, v539) = (v505, v506, v507, v508);
																						break 'b191;
																					} else {
																						v531 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525, v526);
																						if ((!v531)) {
																							(v536, v537, v538, v539) = (v505, v506, v507, v508);
																							break 'b191;
																						} else {
																							if v521 {
																								'b221: {
																									v549 = (((v101.wrapping_add((((5u32.wrapping_add(((v526.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v550 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v87, v549);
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
																{ let a = [(v250.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v600); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
															v617 = (l64(cat_w(v469, R([vdupq_n_u32(0); 1])))[first(&v613) & 7] as u64);
															v618 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v112, 15u32, v617);
															if ((!v618)) {
																v622 = orr_r(v612, v613);
																v268 = v622;
																break 'b38;
															} else {
																if v614 {
																	v625 = (((v181 as u64)) as *const u32).read_unaligned();
																	v626 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v87, v625);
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
																					{ let i = words1(v650); stj_u32(v645, splat(0u32 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																		if any(&v633) { (((v626.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v434)[last(&v633)] as u32)); }
																		v636 = (words1(v439)[first(&v633) & 7] as u32);
																		if any(&v633) { (((v626.wrapping_add(((v636 as u64))) as u64)) as *mut u32).write_unaligned((words1(v468)[last(&v633)] as u32)); }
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
																						v690 = (words1(v689)[first(&v678) & 7] as u32);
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
																											v729 = (words1(v663)[first(&v725) & 7] as u32);
																											v730 = (words1(v707)[first(&v725) & 7] as u32);
																											v731 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730);
																											if ((v731 == 0u32)) {
																												(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																												break 'b261;
																											} else {
																												v736 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730, v731);
																												if ((!v736)) {
																													(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																													break 'b261;
																												} else {
																													if v726 {
																														'b270: {
																															v749 = v731.wrapping_sub(1u32);
																															v750 = (v749 & 255u32);
																															v751 = bsl_r(v725, v439, v708);
																															v752 = (words1(v751)[first(&v725) & 7] as u32);
																															v753 = v752.wrapping_add(4u32);
																															v755 = add_r(splat(v753 as u32), mul_r(splat(20u32 as u32), v709));
																															v760 = (((v101.wrapping_add((((5u32.wrapping_add(v750) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v761 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v87, v760);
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
																															{ let i = words1(v782); stj_u32(v781, splat(v750 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v786 = add_r(v755, splat(4u32 as u32));
																															v788 = add64(splat64(v626 as u64), cat_w(v786, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v786); stj_u32(v781, splat(v749.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v791 = add_r(v755, splat(8u32 as u32));
																															{ let i = words1(v791); stj_u32(v781, v778, |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v795 = add_r(v755, splat(12u32 as u32));
																															{ let i = words1(v795); stj_u32(v781, v712, |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v799 = add_r(v755, splat(16u32 as u32));
																															v801 = add64(splat64(v626 as u64), cat_w(v799, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v799); stj_u32(v781, add_r(v712, mul_r(splat(4u32 as u32), v778)), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																																			{ let i = words1(v837); stj_u32(v832, splat(0u32 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																				(((v250.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v434)[last(&v673)] as u32));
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
															v894 = (words1(v875)[first(&v890) & 7] as u32);
															v895 = ie374c5493912c205(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v890, v87, v156, v159, v162, v165, v177, v168, v171, v894, v172, v174);
															v896 = (v895 != 4294967295u32);
															if v896 {
																v899 = i94fdf94bb93cd8d8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v890, v156, v165, v168, v894, v172);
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
																v909 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v906, v171, v895);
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
														v927 = (words1(v926)[first(&v885) & 7] as u32);
														v928 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v885, v87, v927);
														v929 = (words1(v879)[first(&v885) & 7] as u32);
														v930 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v885, v928, v929);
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
																	v956 = (words1(v945)[first(&v952) & 7] as u32);
																	v957 = ie374c5493912c205(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v952, v87, v156, v159, v162, v165, v177, v168, v171, v956, v172, v174);
																	v958 = (v957 == 4294967295u32);
																	if v958 {
																		v966 = splat(if v958 { u32::MAX } else { 0 });
																		break 'b164;
																	} else {
																		v962 = i94fdf94bb93cd8d8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v952, v156, v165, v168, v956, v172);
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
																		v971 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v968, v171, v957);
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
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v957).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v946)[last(&v980)] as u32));
																		v991 = cne_r(v946, splat(268435455u32 as u32));
																		v992 = and_r(v980, v991);
																		v993 = any(&v992);
																		if v993 {
																			v1001 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v992, v171, v957);
																			v1003 = bsl_r(v992, add_r(v946, splat(v1001 as u32)), v946);
																			v1004 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v992, v171, v957);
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
													v1018 = (words1(v1015)[first(&v880) & 7] as u32);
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
													v1043 = (words1(v1027)[first(&v1039) & 7] as u32);
													v1044 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1039, v156, v165, v168, v1043, v172, v174);
													if ((v1044 == 4294967295u32)) {
														(v1054, v1055, v1056) = (v1028, v1029, v1030);
														break 'b113;
													} else {
														v1049 = i5c8b56ad46329ba5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1039, v156, v165, v168, v1043, v172);
														if ((!v1049)) {
															(v1054, v1055, v1056) = (v1028, v1029, v1030);
															break 'b113;
														} else {
															if v1040 {
																v1061 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v1062 = bsl_r(v1039, splat(v1061 as u32), v1028);
																v1063 = v1061;
																v1068 = bsl_r(v1039, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1063 as u32), v1027), splat(3u32 as u32)))), v1029);
																v1069 = (words1(v1068)[first(&v1039) & 7] as u32);
																v1071 = v168.wrapping_add(((v1069 as u64)));
																(((v1071 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1030))[last(&v1039)] as u32));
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
											(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1033)[last(&v1034)] as u32));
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
																		v1119 = (words1(v1100)[first(&v1115) & 7] as u32);
																		v1120 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1115, v156, v165, v168, v1119, v172, v174);
																		v1121 = ceq_r(splat(v1120 as u32), v1087);
																		v1122 = v1121;
																		v1123 = and_r(v1115, v1122);
																		v1124 = any(&v1123);
																		if v1124 {
																			v1127 = (words1(v1100)[first(&v1123) & 7] as u32);
																			v1128 = i5c8b56ad46329ba5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1123, v156, v165, v168, v1127, v172);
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
																	v1150 = (words1(v1149)[first(&v1110) & 7] as u32);
																	v1151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1110, v87, v1150);
																	v1152 = (words1(v1104)[first(&v1110) & 7] as u32);
																	v1153 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1110, v1151, v1152);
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
																				v1183 = (words1(v1170)[first(&v1179) & 7] as u32);
																				v1184 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1179, v156, v165, v168, v1183, v172, v174);
																				v1185 = cne_r(splat(v1184 as u32), v1087);
																				v1186 = v1185;
																				v1187 = bic_r(v1179, v1186);
																				v1188 = any(&v1187);
																				if v1188 {
																					v1191 = (words1(v1170)[first(&v1187) & 7] as u32);
																					v1192 = i5c8b56ad46329ba5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1187, v156, v165, v168, v1191, v172);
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
																					v1212 = (words1(v1211)[first(&v1200) & 7] as u32);
																					v1214 = v168.wrapping_add(((v1212 as u64)));
																					(((v1214 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1173))[last(&v1200)] as u32));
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
																v1241 = (words1(v1238)[first(&v1105) & 7] as u32);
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

/// `sk_few_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3df0aab58e109d93(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<2>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v37: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v71: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v73: R<1>;
	let mut v63: R<1>;
	let mut v76: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	v4 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	(v17, v18, v19, v20) = (v4, splat(0u32 as u32), splat(if v14 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v28 = cat_w(v18, R([vdupq_n_u32(0); 1]));
				v30 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v32 = lt64(v28, splat64(v30 as u64));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b11: {
						v37 = a0.wrapping_add(1360u64);
						v40 = add64(splat64(v37 as u64), mul64(cat_w(v18, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
						v42 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v33, v18), 16);
						v44 = eq64(v42, a1);
						v45 = and_r(v33, v44);
						v46 = any(&v45);
						if v46 {
							v49 = add64(v40, splat64(8u64 as u64));
							v50 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v18), 16);
							{ let i = words1(v18); stj_u64(v45, add64(v50, splat64(a2 as u64)), |j| ((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v53 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v19);
							v54 = orr_r(v20, v45);
							(v57, v58) = (v54, v53);
							break 'b11;
						} else {
							(v57, v58) = (v20, v19);
							break 'b11;
						}
					}
					v59 = bic_r(v33, v57);
					v60 = any(&v59);
					if v60 {
						v63 = bsl_r(v59, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v59, v63, v58, v57);
						continue 'l1;
					} else {
						(v23, v24) = (v57, v58);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		'b14: {
			v25 = bic_r(v4, v23);
			v26 = any(&v25);
			if v26 {
				v66 = a0.wrapping_add(16u64);
				v67 = (((v66 as u64)) as *const u64).read_unaligned();
				if ((v67 == 64u64)) {
					v73 = bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
					v71 = v73;
					break 'b14;
				} else {
					if v26 {
						v76 = a0.wrapping_add(1360u64);
						v77 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v77 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v25)] as i64));
						v83 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v83 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
						v89 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v66 as u64)) as *mut u64).write_unaligned(v89.wrapping_add(1u64));
						v92 = bsl_r(v25, splat(if true { u32::MAX } else { 0 }), v24);
						v71 = v92;
						break 'b14;
					} else {
						v71 = v24;
						break 'b14;
					}
				}
			} else {
				v71 = v24;
				break 'b14;
			}
		}
		return v71;
	}
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3df28dbc0bfe001b(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v263: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	v2 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v26 = fla((cx.fp as u64).wrapping_add(256), 472);
	cpy(at((cx.fp as u64).wrapping_add(256), iota(0), 472), l64(a1), &v2, 472);
	(v29, v30, v31, v32, v33, v34) = (v2, splat(0u32 as u32), v8, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v37 = ld_u32(((cx.fp as u64).wrapping_add(256)) as *const u8, iota(0), 472);
			v39 = clt_r(v30, v37);
			v40 = and_r(v29, v39);
			v41 = any(&v40);
			if v41 {
				v44 = i6415297ba7adb90d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v40, splat64(a0 as u64), v26, v30);
				v45 = add64(v26, splat64(16u64 as u64));
				v46 = cat_w(v30, R([vdupq_n_u32(0); 1]));
				v47 = mul64(v46, splat64(4u64 as u64));
				v49 = lda_u32(add64(v45, v47), v40);
				v50 = add_r(v44, splat(0u32 as u32));
				{ let i = words1(v50); stj_u32(v40, v49, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v56, v57) = (v40, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v58 = any(&v56);
						if v58 {
							v69 = clt_r(v57, v49);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								v76 = add64(add64(splat64(a0 as u64), cat_w(v44, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v79 = add64(v76, cat_w(mul_r(splat(2u32 as u32), v57), R([vdupq_n_u32(0); 1])));
								v80 = add64(v26, splat64(56u64 as u64));
								v82 = add64(v80, mul64(v46, splat64(32u64 as u64)));
								v86 = lda_u32(add64(v82, mul64(cat_w(v57, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
								sta_u16(v79, v70, and_r(v86, splat(0xffff)));
								v89 = bic_r(v70, v31);
								v90 = any(&v89);
								if v90 {
									v94 = bsl_r(v89, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57) = (v89, v94);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v60 = bic_r(v40, v31);
						v61 = fla((cx.fp as u64).wrapping_add(260), 472);
						v62 = ld_u32(((cx.fp as u64).wrapping_add(260)) as *const u8, iota(0), 472);
						v64 = cge_r(v30, v62);
						v65 = and_r(v60, v64);
						v66 = any(&v65);
						if v66 {
							'b19: {
								v99 = lda_u32(add64(add64(v26, splat64(36u64 as u64)), v47), v65);
								v102 = cne_r(and_r(v99, splat(2u32 as u32)), splat(0u32 as u32));
								v103 = and_r(v65, v102);
								v104 = bic_r(v65, v102);
								v105 = any(&v103);
								if v105 {
									v116 = fla((cx.fp as u64).wrapping_add(476), 472);
									v117 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									v121 = bsl_r(v103, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v117, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), v32);
									v124 = v121;
									break 'b19;
								} else {
									v124 = v32;
									break 'b19;
								}
							}
							v125 = bsl_r(v104, splat(0u32 as u32), v124);
							v128 = cne_r(and_r(v99, splat(4u32 as u32)), splat(0u32 as u32));
							v129 = and_r(v65, v128);
							v130 = bic_r(v65, v128);
							v131 = fla((cx.fp as u64).wrapping_add(476), 472);
							v132 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
							v134 = bsl_r(v130, splat(0u32 as u32), bsl_r(v129, v132, v33));
							v135 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
							v137 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, mul_r(splat(4u32 as u32), v135), 8u32);
							v139 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, mul_r(splat(8u32 as u32), v125), 8u32);
							v140 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, v134, 8u32);
							v141 = ceq_r(v137, splat(4294967295u32 as u32));
							v143 = orr_r(v141, ceq_r(v139, splat(4294967295u32 as u32)));
							v146 = orr_r(v143, ceq_r(v140, splat(4294967295u32 as u32)));
							v147 = and_r(v65, v146);
							v148 = orr_r(v31, v147);
							v149 = bic_r(v65, v148);
							v150 = any(&v149);
							if v150 {
								v152 = add_r(v44, splat(4u32 as u32));
								{ let i = words1(v152); stj_u32(v149, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v156 = add_r(v44, splat(40u32 as u32));
								v157 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, v156, v137, v157, 4u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(56u32 as u32)), v139, v125, 8u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(72u32 as u32)), v140, v134, 1u32);
								(v108, v109, v110, v111) = (v149, v148, v125, v134);
								break 'b18;
							} else {
								(v108, v109, v110, v111) = (v8, v148, v125, v134);
								break 'b18;
							}
						} else {
							(v108, v109, v110, v111) = (v8, v31, v32, v33);
							break 'b18;
						}
					}
					'b26: {
						v112 = bic_r(v60, v108);
						v113 = bic_r(v112, v109);
						v114 = any(&v113);
						if v114 {
							'b27: {
								v165 = ceq_r(v49, splat(1u32 as u32));
								v166 = v165;
								v167 = and_r(v113, v166);
								v168 = fla((cx.fp as u64).wrapping_add(472), 472);
								v169 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 472);
								v170 = add_r(v169, splat(32u32 as u32));
								v173 = ld_u32(base_on(&v167, 0u64.wrapping_add((a0 as u64))), ix_on(v167, v170), 1);
								v175 = and_r(v165, ceq_r(v173, splat(1u32 as u32)));
								v176 = v175;
								v177 = and_r(v113, v176);
								v178 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 472);
								v182 = ld_u16(base_on(&v177, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v177, v178), 1);
								v183 = v182;
								v184 = add64(v26, splat64(56u64 as u64));
								v188 = lda_u32(add64(add64(v184, mul64(v46, splat64(32u64 as u64))), splat64(0u64 as u64)), v177);
								v191 = and_r(v175, ceq_r(v183, v188));
								v192 = and_r(v113, v191);
								v193 = any(&v192);
								if v193 {
									v201 = add_r(v44, splat(4u32 as u32));
									{ let i = words1(v201); stj_u32(v192, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v205 = orr_r(v108, v192);
									v208 = v205;
									break 'b27;
								} else {
									v208 = v108;
									break 'b27;
								}
							}
							v209 = bic_r(v113, v208);
							v210 = bic_r(v209, v109);
							v211 = any(&v210);
							if v211 {
								v213 = fla((cx.fp as u64).wrapping_add(484), 472);
								v214 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 472);
								v217 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v214, splat(1u32 as u32))), 8u32);
								v218 = fla((cx.fp as u64).wrapping_add(476), 472);
								v219 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
								v221 = cgt_r(v219, splat(1u32 as u32));
								v222 = and_r(v210, v221);
								v223 = bic_r(v210, v221);
								v224 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
								v226 = bsl_r(v223, splat(1u32 as u32), bsl_r(v222, v224, v34));
								v228 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, mul_r(splat(8u32 as u32), v226), 8u32);
								v229 = ceq_r(v217, splat(4294967295u32 as u32));
								v232 = orr_r(v229, ceq_r(v228, splat(4294967295u32 as u32)));
								v233 = and_r(v210, v232);
								v234 = orr_r(v109, v233);
								v235 = bic_r(v210, v208);
								v236 = bic_r(v235, v234);
								v237 = any(&v236);
								if v237 {
									v240 = add_r(v44, splat(24u32 as u32));
									v242 = add64(splat64(a0 as u64), cat_w(v240, R([vdupq_n_u32(0); 1])));
									v243 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 472);
									{ let i = words1(v240); stj_u64(v236, cat_w(sub_r(v243, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v247 = add_r(v44, splat(32u32 as u32));
									v248 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 472);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v236, a0, v247, v217, add_r(v248, splat(1u32 as u32)), 4u32);
									v251 = add_r(v44, splat(40u32 as u32));
									v252 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v236, a0, v251, v228, v252, 4u32);
									v254 = add_r(v44, splat(48u32 as u32));
									v255 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									v257 = add_r(v228, mul_r(splat(4u32 as u32), v255));
									v258 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v236, a0, v254, v257, v258, 4u32);
									(v196, v197) = (v234, v226);
									break 'b26;
								} else {
									(v196, v197) = (v234, v226);
									break 'b26;
								}
							} else {
								(v196, v197) = (v109, v34);
								break 'b26;
							}
						} else {
							(v196, v197) = (v109, v34);
							break 'b26;
						}
					}
					v198 = bic_r(v40, v196);
					v199 = any(&v198);
					if v199 {
						v263 = bsl_r(v198, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31, v32, v33, v34) = (v198, v263, v196, v110, v111, v197);
						continue 'l1;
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

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e2169d0593af7b7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v9 = i9ceb5744e9fa177a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, splat(a3 as u32));
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<1, 2>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e2d7f1c22205a60(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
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
			v28 = (((v15.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = (v28 == 1u32);
					if v34 {
						v43 = (((v15.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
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

/// `live_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e454697f143dad5(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21) = (v0, splat(a1 as u32), splat(v5 as u32), v4);
			'l3: loop {
				'b9: {
					v22 = any(&v18);
					if v22 {
						v28 = cne_r(v19, splat(4294967295u32 as u32));
						v29 = and_r(v18, v28);
						v30 = any(&v29);
						if v30 {
							'b12: {
								v33 = fla((cx.fp as u64).wrapping_add(7424), 80);
								v34 = fla((cx.fp as u64).wrapping_add(9984), 80);
								v35 = (l64(a0)[first(&v29) & 7] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, a0, v19);
									v43 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v29, 80);
									break 'b12;
								} else {
									i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, v35, v19);
									v47 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v29, 80);
									break 'b12;
								}
							}
							'b15: {
								cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v29, 80);
								v51 = icf5d588bb09b072e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, a0, v33, a2);
								v52 = cne_r(v51, splat(4294967295u32 as u32));
								v53 = v52;
								v54 = and_r(v29, v53);
								v55 = any(&v54);
								if v55 {
									v57 = i01ef2c758b693db5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v54, a0, splat(a1 as u32), v51);
									v58 = bsl_r(v54, v57, v52);
									v61 = v58;
									break 'b15;
								} else {
									v61 = v52;
									break 'b15;
								}
							}
							v62 = v61;
							v63 = and_r(v29, v62);
							v64 = bsl_r(v63, v51, v20);
							v65 = orr_r(v21, v63);
							v66 = bic_r(v29, v65);
							v67 = fla((cx.fp as u64).wrapping_add(7476), 80);
							v68 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
							v69 = bsl_r(v66, v68, v19);
							(v18, v19, v20, v21) = (v66, v69, v64, v65);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v24 = bic_r(v0, v21);
				v25 = bsl_r(v24, splat(4294967295u32 as u32), v20);
				v16 = v25;
				break 'b4;
			}
		} else {
			v14 = i331173b8a39b4a91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `wv_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e4cc27ca92d596c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: i64;
	let mut v37: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(((a5 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((a0.wrapping_add(((a5.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = ica75734dbe85abf3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((a0.wrapping_add(((a5.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((a0.wrapping_add(((a5.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `wave_join_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5f64c1f6b8c685(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<1>;
	let mut v163: u32;
	let mut v167: R<1>;
	let mut v169: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = ie8f2ba6bcec6733b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 2u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
				v148 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 48);
				core::ptr::copy((v146 as u64) as *const u8, (v135 as u64) as *mut u8, 48);
				v152 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v152);
				v155 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v155);
				v157 = (((v122 as u64)) as *const u32).read_unaligned();
				v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v157);
				v159 = (((v136 as u64)) as *const u32).read_unaligned();
				v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v159);
				v161 = ie4a83e07246f82d0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v118, v153, v156, v158, v160, v135, v121, v85, v126, 2u32, 0u64, 0u32);
				v163 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v85), splat(3u32 as u32))));
				v169 = add64(splat64(v121 as u64), cat_w(v167, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v167); stj_u32(v131, orr_r(splat(536870912u32 as u32), v161), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `fx_wants`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e86321eef5f59a5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(32u64 as u64));
			v18 = lda_u32(v17, v1);
			v20 = ceq_r(v18, splat(0u32 as u32));
			v21 = and_r(v1, v20);
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				v29 = lda_u32(v17, v22);
				v31 = ceq_r(v29, splat(1u32 as u32));
				v32 = and_r(v22, v31);
				v33 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v34 = v33;
				v35 = bic_r(v32, v34);
				v36 = add64(a0, splat64(36u64 as u64));
				v37 = lda_u32(v36, v35);
				v39 = orr_r(v33, cne_r(v37, splat(1u32 as u32)));
				v42 = bsl_r(v32, orr_r(v39, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), splat(if true { u32::MAX } else { 0 }));
				v43 = orr_r(v21, v32);
				v44 = bic_r(v22, v43);
				v45 = a2;
				v46 = and_r(v44, v45);
				v47 = lda_u32(v36, v46);
				v49 = and_r(a2, ceq_r(v47, splat(2u32 as u32)));
				v52 = bsl_r(v44, and_r(v49, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), v42);
				v27 = v52;
				break 'b5;
			} else {
				v27 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v25 = i3eb6d5c3fc8c54c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e91428dff115683(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: i64, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: i64;
	let mut v24: R<2>;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v0 = k;
		v13 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v14 = i7ef7690545058254(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = (a2 as i64);
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				ic570e9da6c2e25a0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = i0580022b2bc68e41(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = ib76d858d0a699c49(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e929e0f008fb9dd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v59: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		iaf6371b1d16cb045(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, true);
		v11 = (cx.fp as u64).wrapping_add(54272);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(37888);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(34816);
		core::ptr::copy((v14 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			v35 = (cx.fp as u64).wrapping_add(25088);
			i1b42547e9d6676bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v8, v26);
			v37 = (cx.fp as u64).wrapping_add(58880);
			core::ptr::copy((v37 as u64) as *const u8, (v35 as u64) as *mut u8, 280);
			v39 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v35 as u64) as *const u8, (v39 as u64) as *mut u8, 280);
			v41 = (cx.fp as u64).wrapping_add(34828);
			v42 = (((v41 as u64)) as *const u32).read_unaligned();
			v43 = (cx.fp as u64).wrapping_add(34840);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = v42.wrapping_mul(v44);
			v46 = (cx.fp as u64).wrapping_add(34832);
			v47 = (((v46 as u64)) as *const u32).read_unaligned();
			v48 = (cx.fp as u64).wrapping_add(34844);
			v49 = (((v48 as u64)) as *const u32).read_unaligned();
			v51 = v45.wrapping_add(v47.wrapping_mul(v49));
			v52 = (cx.fp as u64).wrapping_add(34836);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (cx.fp as u64).wrapping_add(34848);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v57 = v51.wrapping_add(v53.wrapping_mul(v55));
			v59 = v57;
			break 'b3;
		}
	}
	return v59;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eb6d5c3fc8c54c4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `consolidate_pscan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ebcc9d62365ebbb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v121 = fla((cx.fp as u64).wrapping_add(27648), 208);
			ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(65536), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(65536), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v126 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v127 = v65.wrapping_add(4u64);
			v128 = (((v127 as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v128);
			v130 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v132 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v129, v131);
			v134 = fla((cx.fp as u64).wrapping_add(49152), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(49152), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v137 = (((v127 as u64)) as *const u32).read_unaligned();
			v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v137);
			v139 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v141 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v141);
			v143 = fla((cx.fp as u64).wrapping_add(46080), 64);
			cpyb((cx.fp as u64).wrapping_add(46080), (cx.fp as u64).wrapping_add(34304), &v6, 64);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 64);
			v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v6);
			v148 = fla((cx.fp as u64).wrapping_add(41984), 104);
			i36ff9686e0356cbd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v142, v120, v147);
			v150 = fla((cx.fp as u64).wrapping_add(71680), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(71680), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v6, 104);
			ia682a47ba6bbb48e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v126, v138, a30, a31, a27, v76);
			i23e8b58bcef92b79(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v126, v139, a30, a31, a28);
			return ;
		}
	}
}

