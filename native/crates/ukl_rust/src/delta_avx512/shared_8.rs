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
pub(super) unsafe fn i20dff17b41b0f488(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v267: bool;
	let mut v276: R<1>;
	let mut v278: u32;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v304: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v867: bool;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v311: R<1>;
	let mut v312: u32;
	let mut v313: u64;
	let mut v315: u32;
	let mut v316: bool;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v346: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v869: R<2>;
	let mut v328: R<1>;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v355: u32;
	let mut v356: R<1>;
	let mut v357: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v348: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v331: u32;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v373: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v884: bool;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v430: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v886: R<1>;
	let mut v1037: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v435: bool;
	let mut v431: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: bool;
	let mut v887: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: bool;
	let mut v1039: R<1>;
	let mut v387: u32;
	let mut v393: u32;
	let mut v394: bool;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v913: R<1>;
	let mut v932: R<1>;
	let mut v936: R<1>;
	let mut v937: R<2>;
	let mut v938: u32;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v945: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<2>;
	let mut v948: R<1>;
	let mut v949: R<2>;
	let mut v1049: u32;
	let mut v1050: u32;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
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
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v956: bool;
	let mut v950: bool;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1055: bool;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<2>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v414: u32;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v466: bool;
	let mut v918: u32;
	let mut v919: u32;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v1027: R<1>;
	let mut v1063: R<1>;
	let mut v1064: bool;
	let mut v1096: bool;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v1083: R<1>;
	let mut v1067: u32;
	let mut v1068: R<1>;
	let mut v1073: R<1>;
	let mut v1075: R<2>;
	let mut v1079: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1105: bool;
	let mut v1098: R<2>;
	let mut v425: R<1>;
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
	let mut v929: R<1>;
	let mut v971: R<1>;
	let mut v973: R<1>;
	let mut v976: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1099: R<1>;
	let mut v1100: bool;
	let mut v509: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: bool;
	let mut v1113: bool;
	let mut v1248: u64;
	let mut v1249: u64;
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
	let mut v981: u32;
	let mut v982: u32;
	let mut v984: R<1>;
	let mut v987: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: bool;
	let mut v1115: R<1>;
	let mut v524: u32;
	let mut v525: u32;
	let mut v526: u32;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: bool;
	let mut v1130: u32;
	let mut v1131: u32;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: bool;
	let mut v1116: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v531: bool;
	let mut v595: R<1>;
	let mut v617: u64;
	let mut v618: bool;
	let mut v997: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1007: R<1>;
	let mut v1008: R<2>;
	let mut v1138: u32;
	let mut v1139: bool;
	let mut v1141: R<1>;
	let mut v1144: R<1>;
	let mut v1156: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<2>;
	let mut v1162: u32;
	let mut v1163: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1169: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: R<2>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<2>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v622: R<1>;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1015: R<1>;
	let mut v1016: u32;
	let mut v1019: R<2>;
	let mut v1009: R<1>;
	let mut v1010: bool;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: bool;
	let mut v1184: bool;
	let mut v1176: bool;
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
	let mut v1023: R<1>;
	let mut v1153: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: bool;
	let mut v1245: R<1>;
	let mut v559: u32;
	let mut v560: R<1>;
	let mut v564: R<1>;
	let mut v562: R<1>;
	let mut v631: bool;
	let mut v1192: u32;
	let mut v1193: u32;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1197: bool;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v1200: u32;
	let mut v1201: bool;
	let mut v1202: R<1>;
	let mut v1205: R<1>;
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
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1210: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v659: R<1>;
	let mut v671: bool;
	let mut v1213: u32;
	let mut v1214: R<1>;
	let mut v1219: R<1>;
	let mut v1221: R<2>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1228: R<1>;
	let mut v1230: R<2>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: R<2>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v576: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v1237: R<1>;
	let mut v1238: bool;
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
	let mut v1241: R<1>;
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
									v212 = (words1(v192)[first(&v208) & 15] as u32);
									v213 = ibf5fed50e7bc35e6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									if ((v213 != 4294967295u32)) {
										v217 = ibc8cd1d5efb66ee9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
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
						v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v236 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 15] as u64);
							v237 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v236);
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
							v250 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v246, v87, v249);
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
												v287 = (words1(v286)[first(&v269) & 15] != 0);
												if ((!v287)) {
													(v297, v298, v299) = (v272, v273, v274);
													break 'b48;
												} else {
													v304 = any(&v269);
													if v304 {
														v306 = bsl_r(v269, splat(if true { u32::MAX } else { 0 }), v272);
														v307 = add_r(splat(5u32 as u32), v270);
														v311 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v269, v307), 4);
														v312 = (words1(v311)[first(&v269) & 15] as u32);
														v313 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v269, v87, v312);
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
													v331 = (words1(v328)[first(&v300) & 15] as u32);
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
														v372 = (words1(v371)[first(&v360) & 15] as u32);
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
															v413 = (words1(v412)[first(&v403) & 15] as u32);
															v414 = ib766982a0d7eac6a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v403, v87, v413);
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
													v440 = (words1(v439)[first(&v437) & 15] as u32);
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
																	v487 = (words1(v486)[first(&v475) & 15] as u32);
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
																						v524 = (words1(v459)[first(&v520) & 15] as u32);
																						v525 = (words1(v504)[first(&v520) & 15] as u32);
																						v526 = if7af8a4bde5b4997(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525);
																						if ((v526 == 0u32)) {
																							(v536, v537, v538, v539) = (v505, v506, v507, v508);
																							break 'b182;
																						} else {
																							v531 = i8a366f0121780d52(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525, v526);
																							if ((!v531)) {
																								(v536, v537, v538, v539) = (v505, v506, v507, v508);
																								break 'b182;
																							} else {
																								if v521 {
																									'b212: {
																										v549 = (((v101.wrapping_add((((5u32.wrapping_add(((v526.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v550 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v87, v549);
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
																	{ let a = [(v250.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v600); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
																v617 = (l64(cat_w(v469, R([vdupq_n_u32(0); 1])))[first(&v613) & 15] as u64);
																v618 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v112, 15u32, v617);
																if ((!v618)) {
																	v622 = orr_r(v612, v613);
																	v430 = v622;
																	break 'b82;
																} else {
																	if v614 {
																		v625 = (((v181 as u64)) as *const u32).read_unaligned();
																		v626 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v87, v625);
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
																						{ let i = words1(v650); stj_u32(v645, splat(0u32 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																			if any(&v633) { (((v626.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v434)[last(&v633)] as u32)); }
																			v636 = (words1(v439)[first(&v633) & 15] as u32);
																			if any(&v633) { (((v626.wrapping_add(((v636 as u64))) as u64)) as *mut u32).write_unaligned((words1(v468)[last(&v633)] as u32)); }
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
																							v690 = (words1(v689)[first(&v678) & 15] as u32);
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
																												v729 = (words1(v663)[first(&v725) & 15] as u32);
																												v730 = (words1(v707)[first(&v725) & 15] as u32);
																												v731 = if7af8a4bde5b4997(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730);
																												if ((v731 == 0u32)) {
																													(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																													break 'b252;
																												} else {
																													v736 = i8a366f0121780d52(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730, v731);
																													if ((!v736)) {
																														(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																														break 'b252;
																													} else {
																														if v726 {
																															'b261: {
																																v749 = v731.wrapping_sub(1u32);
																																v750 = (v749 & 255u32);
																																v751 = bsl_r(v725, v439, v708);
																																v752 = (words1(v751)[first(&v725) & 15] as u32);
																																v753 = v752.wrapping_add(4u32);
																																v755 = add_r(splat(v753 as u32), mul_r(splat(20u32 as u32), v709));
																																v760 = (((v101.wrapping_add((((5u32.wrapping_add(v750) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v761 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v87, v760);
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
																																'l268: loop {
																																	'b273: {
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
																					(((v250.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v434)[last(&v673)] as u32));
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
																v901 = i1af22fae78546a42(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v897, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v882, v172, v174);
																v902 = cne_r(v901, splat(4294967295u32 as u32));
																v903 = v902;
																v904 = and_r(v897, v903);
																v905 = any(&v904);
																if v905 {
																	v908 = ic23d615e36210d86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v904, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v882, v172);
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
																	v918 = (words1(v901)[first(&v915) & 15] as u32);
																	v919 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v915, v171, v918);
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
														v937 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v892, v87, v936);
														v938 = (words1(v886)[first(&v892) & 15] as u32);
														v939 = i787ac7fe8728788e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v892, v937, v938);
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
																		v964 = i1af22fae78546a42(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v960, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v953, v172, v174);
																		v965 = ceq_r(v964, splat(4294967295u32 as u32));
																		v966 = v965;
																		v967 = bic_r(v960, v966);
																		v968 = any(&v967);
																		if v968 {
																			v971 = ic23d615e36210d86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v953, v172);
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
																			v981 = (words1(v964)[first(&v978) & 15] as u32);
																			v982 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v978, v171, v981);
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
																			{ let i = words1(v997); stj_u32(v991, v954, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1002 = cne_r(v954, splat(268435455u32 as u32));
																			v1003 = and_r(v991, v1002);
																			v1004 = any(&v1003);
																			if v1004 {
																				v1012 = (words1(v964)[first(&v1003) & 15] as u32);
																				v1013 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1003, v171, v1012);
																				v1015 = bsl_r(v1003, add_r(v954, splat(v1013 as u32)), v954);
																				v1016 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1003, v171, v1012);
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
														v1049 = (words1(v1033)[first(&v1045) & 15] as u32);
														v1050 = ibf5fed50e7bc35e6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1045, v156, v165, v168, v1049, v172, v174);
														if ((v1050 == 4294967295u32)) {
															(v1060, v1061, v1062) = (v1034, v1035, v1036);
															break 'b119;
														} else {
															v1055 = ibc8cd1d5efb66ee9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1045, v156, v165, v168, v1049, v172);
															if ((!v1055)) {
																(v1060, v1061, v1062) = (v1034, v1035, v1036);
																break 'b119;
															} else {
																if v1046 {
																	v1067 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																	v1068 = bsl_r(v1045, splat(v1067 as u32), v1034);
																	v1073 = bsl_r(v1045, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1068, v1033), splat(3u32 as u32)))), v1035);
																	v1075 = add64(splat64(v168 as u64), cat_w(v1073, R([vdupq_n_u32(0); 1])));
																	{ let i = words1(v1073); stj_u32(v1045, orr_r(splat(1610612736u32 as u32), v1036), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1039)[last(&v1040)] as u32));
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
																				v1130 = (words1(v1111)[first(&v1126) & 15] as u32);
																				v1131 = ibf5fed50e7bc35e6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1126, v156, v165, v168, v1130, v172, v174);
																				v1132 = ceq_r(splat(v1131 as u32), v1091);
																				v1133 = v1132;
																				v1134 = and_r(v1126, v1133);
																				v1135 = any(&v1134);
																				if v1135 {
																					v1138 = (words1(v1111)[first(&v1134) & 15] as u32);
																					v1139 = ibc8cd1d5efb66ee9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1134, v156, v165, v168, v1138, v172);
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
																		v1161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1121, v87, v1160);
																		v1162 = (words1(v1115)[first(&v1121) & 15] as u32);
																		v1163 = i787ac7fe8728788e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1121, v1161, v1162);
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
																						v1192 = (words1(v1179)[first(&v1188) & 15] as u32);
																						v1193 = ibf5fed50e7bc35e6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1188, v156, v165, v168, v1192, v172, v174);
																						v1194 = cne_r(splat(v1193 as u32), v1091);
																						v1195 = v1194;
																						v1196 = bic_r(v1188, v1195);
																						v1197 = any(&v1196);
																						if v1197 {
																							v1200 = (words1(v1179)[first(&v1196) & 15] as u32);
																							v1201 = ibc8cd1d5efb66ee9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1196, v156, v165, v168, v1200, v172);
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
																							v1221 = add64(splat64(v168 as u64), cat_w(v1219, R([vdupq_n_u32(0); 1])));
																							{ let i = words1(v1219); stj_u32(v1209, orr_r(splat(1610612736u32 as u32), v1182), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `phase_gone`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20e47fc733f6ff72(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v80: R<1>;
	v2 = k;
	v15 = lda_u64(a1, v2);
	v16 = lda_u64(a1, v2);
	v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
	v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
	v22 = lda_u32(add64(v16, splat64(28u64 as u64)), v2);
	v24 = cne_r(v22, splat(0u32 as u32));
	v25 = bic_r(v2, v24);
	v26 = bsl_r(v25, v18, v20);
	v31 = lda_u32(add64(v15, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v2);
	v32 = fla((cx.fp as u64).wrapping_add(9472), 24);
	v33 = lda_u64(a1, v2);
	v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
	v36 = mul_r(splat(4u32 as u32), v31);
	v40 = lda_u32(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 1]))), v2);
	v41 = fla((cx.fp as u64).wrapping_add(10240), 24);
	ide4e30d68286616e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v40);
	v43 = fla((cx.fp as u64).wrapping_add(14848), 24);
	cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(14848), &v2, 24);
	cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v2, 24);
	v46 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 24);
	v47 = sub_r(a3, v46);
	v48 = fla((cx.fp as u64).wrapping_add(9488), 24);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
	v51 = cge_r(v47, v49);
	v52 = and_r(v2, v51);
	v53 = bic_r(v2, v52);
	v54 = any(&v53);
	if v54 {
		v56 = a2.wrapping_add(352u64);
		v57 = (((v56 as u64)) as *const u64).read_unaligned();
		v58 = (v57 as u32);
		v59 = fla((cx.fp as u64).wrapping_add(9492), 24);
		v60 = ld_u32(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24);
		v61 = add_r(v60, v47);
		v62 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 24);
		v63 = i3bdacde104bbf159(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v53, a0, a1, v62);
		v64 = v58.wrapping_add(40u32);
		v66 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v53, a2, v64, v61, 0u32, v63);
		v67 = (((v56 as u64)) as *const u64).read_unaligned();
		v68 = (v67 as u32);
		v69 = ld_u32(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24);
		v70 = add_r(v69, v47);
		v71 = lda_u64(a1, v53);
		v73 = lda_u32(add64(a1, splat64(44u64 as u64)), v53);
		v77 = lda_u32(add64(v71, cat_w(add_r(v73, v36), R([vdupq_n_u32(0); 1]))), v53);
		v78 = v68.wrapping_add(40u32);
		v80 = ib4ba0e07bca16850(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v53, a2, v78, v70, 1u32, cat_w(v77, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end_stated`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i211eec25b5400512(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i6865cd806c067e1e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i2db2688285d9dcef(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21f4f2946a783c67(cx: Cx) {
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
	i97ea571c2206c869(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2202bf09c9b36511(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `bloom_x`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22c1c3052a9a329b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v22: R<1>;
	let mut v55: R<1>;
	v1 = k;
	v5 = 0u32;
	v6 = R([vdupq_n_u32(0); 1]);
	(v12, v13, v14, v15, v16, v17) = (v1, splat(0u32 as u32), splat(v5 as u32), a1, splat(v5 as u32), v6);
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v26 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v28 = clt_r(v13, splat(v26 as u32));
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v34 = add_r(splat(64u32 as u32), mul_r(v13, splat(16u32 as u32)));
					v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v34), 1);
					v38 = bsl_r(v29, v37, v14);
					v39 = ceq_r(v38, splat(16u32 as u32));
					v40 = v39;
					v41 = and_r(v29, v40);
					v43 = bsl_r(v41, sub_r(v15, splat(1u32 as u32)), v15);
					v46 = bsl_r(v41, ceq_r(v15, splat(0u32 as u32)), v39);
					v47 = and_r(v29, v46);
					v48 = bsl_r(v47, v13, v16);
					v49 = orr_r(v17, v47);
					v50 = bic_r(v29, v49);
					v51 = any(&v50);
					if v51 {
						v55 = bsl_r(v50, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16, v17) = (v50, v55, v38, v43, v48, v49);
						continue 'l1;
					} else {
						(v20, v21) = (v49, v48);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v1, v20);
		return bsl_r(v22, splat(4294967295u32 as u32), v21);
	}
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22eacf4caf8b99c8(cx: Cx) {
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
	i8b695bead5d2a914(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_forms`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23125c4eed41aee0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = add64(a0, splat64(68u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = clt_r(a2, v15);
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a0, splat64(72u64 as u64)), v18);
			v24 = cne_r(v22, splat(1u32 as u32));
			v25 = bic_r(v18, v24);
			v26 = any(&v25);
			if v26 {
				v34 = lda_u32(v14, v25);
				v35 = i50a48bbd5bf5cd18(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v25, a1, v34, a2);
				v37 = cne_r(v35, splat(0u32 as u32));
				v38 = bic_r(v25, v37);
				v40 = bsl_r(v25, bsl_r(v38, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
				(v29, v30) = (v18, v40);
				break 'b5;
			} else {
				(v29, v30) = (v18, splat(1u32 as u32));
				break 'b5;
			}
		} else {
			(v29, v30) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v31 = bic_r(v0, v29);
		v32 = any(&v31);
		if v32 {
			v43 = lda_u32(v14, v31);
			v44 = add64(a0, splat64(80u64 as u64));
			v45 = lda_u32(v44, v31);
			v47 = cge_r(a2, add_r(v43, v45));
			v48 = v47;
			v49 = and_r(v31, v48);
			v50 = lda_u32(v14, v49);
			v51 = sub_r(a2, v50);
			v52 = lda_u32(v44, v49);
			v53 = sub_r(v51, v52);
			v55 = lda_u32(add64(a0, splat64(76u64 as u64)), v49);
			v58 = and_r(v47, cge_r(v53, v55));
			v59 = and_r(v31, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = bsl_r(v62, splat(1u32 as u32), v60);
			v66 = v63;
			break 'b8;
		} else {
			v66 = v30;
			break 'b8;
		}
	}
	return v66;
}

/// `consolidate_sketch`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2318fa8d417838eb(cx: Cx) {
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
	i83de4b2c237c3fc1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2321f89629675331(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v6) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i2b8b5ca8e39c3831(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v9 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232e57a912564b5c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v16: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v39: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v25 = clt_r(v12, a4);
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = cat_w(v12, R([vdupq_n_u32(0); 1]));
					v35 = bsl_w(v26, orr_r(v13, shlv64(v30, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 1]))), splat(63)))), v13);
					if v27 {
						v39 = bsl_r(v26, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v26, v39, v35);
						continue 'l1;
					} else {
						v16 = v35;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		v17 = fla((cx.fp as u64).wrapping_add(6912), 352);
		i435f884455d8a5e1(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v16, a4);
		v19 = fla((cx.fp as u64).wrapping_add(59392), 352);
		cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
		v21 = fla((cx.fp as u64).wrapping_add(18432), 352);
		cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
		return ;
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2375adc081b171d0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v11: R<1>;
	let mut v21: i64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	'b3: {
		v1 = k;
		v5 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0i64;
		v24 = and_r(a1, splat(255u32 as u32));
		v26 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v29 = add64(a0, splat64(192u64 as u64));
		v30 = lda_u64(v29, v1);
		v31 = lda_u64(v29, v1);
		v32 = add64(a0, splat64(200u64 as u64));
		v33 = lda_u32(v32, v1);
		v35 = lda_u32(add64(v31, splat64(324u64 as u64)), v1);
		v42 = lda_u32(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v35, v33), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v43 = i45912f2587d607b5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v28, v42, v24);
		v44 = add64(a0, splat64(184u64 as u64));
		v45 = lda_u64(v44, v1);
		v46 = lda_u64(v27, v1);
		v50 = lda_u32(add64(v46, cat_w(add_r(v43, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v51 = ie8e579b2d0c171e0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v45, v50);
		v52 = lda_u64(v27, v1);
		v54 = cat_w(add_r(v43, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v56 = lda_u32(add64(v52, v54), v1);
		v60 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v56.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v61 = and_r(v1, v60);
		v62 = bic_r(v1, v60);
		v63 = any(&v61);
		if v63 {
			v65 = lda_u64(v44, v61);
			v67 = ib07738348e876537(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v61, v65, add64(a0, splat64(208u64 as u64)), v51);
			v70 = v67;
			break 'b3;
		} else {
			v70 = splat(v5 as u32);
			break 'b3;
		}
	}
	'b6: {
		v71 = bsl_r(v62, splat(4294967295u32 as u32), v70);
		v73 = cne_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v1, v73);
		v75 = any(&v74);
		if v75 {
			v77 = add64(a0, splat64(208u64 as u64));
			v78 = fla((cx.fp as u64).wrapping_add(16896), 48);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v77), &v74, 48);
			v80 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
			v81 = fla((cx.fp as u64).wrapping_add(16920), 48);
			v82 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
			v87 = lda_u32(add64(v80, mul64(cat_w(add_r(v82, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v74);
			v88 = ic59ec7a5fd4ec438(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, a0, v87);
			v89 = lda_u64(v29, v74);
			v90 = lda_u64(v29, v74);
			v91 = lda_u32(v32, v74);
			v92 = add_r(splat(4u32 as u32), v24);
			v94 = lda_u32(add64(v90, splat64(324u64 as u64)), v74);
			v101 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v94, v91), v92))), R([vdupq_n_u32(0); 1]))), v74);
			v102 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v74, v88, v101, v26);
			(v105, v106) = (v74, v102);
			break 'b6;
		} else {
			(v105, v106) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v107 = bic_r(v1, v105);
		v108 = any(&v107);
		if v108 {
			'b12: {
				v110 = lda_u64(v29, v107);
				v111 = lda_u64(v29, v107);
				v112 = lda_u32(v32, v107);
				v114 = lda_u32(add64(v111, splat64(324u64 as u64)), v107);
				v121 = lda_u32(add64(v110, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v114, v112), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v107);
				v122 = v121;
				v123 = lda_u64(v27, v107);
				v125 = lda_u32(add64(v123, v54), v107);
				v128 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v125.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v129 = v128;
				v130 = and_r(v107, v129);
				v131 = any(&v130);
				if v131 {
					v136 = lda_u64(v27, v130);
					v138 = lda_u32(add64(v136, v54), v130);
					v142 = bsl_r(v130, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v138.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v128);
					v145 = v142;
					break 'b12;
				} else {
					v145 = v128;
					break 'b12;
				}
			}
			'b15: {
				v146 = v145;
				v147 = and_r(v107, v146);
				v149 = bsl_r(v147, sub_r(R([vdupq_n_u32(0); 1]), v122), v122);
				v150 = lda_u64(v29, v107);
				v151 = lda_u64(v29, v107);
				v152 = lda_u32(v32, v107);
				v153 = add_r(splat(4u32 as u32), v24);
				v155 = lda_u32(add64(v151, splat64(324u64 as u64)), v107);
				v162 = lda_u32(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v155, v152), v153))), R([vdupq_n_u32(0); 1]))), v107);
				v163 = lda_u64(v44, v107);
				v164 = add64(a0, splat64(208u64 as u64));
				v165 = i2b41172c5d82f72b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v163, v164, v51);
				v167 = cne_r(and_r(v162, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v170 = and_r(v167, cne_r(v165, splat(4294967295u32 as u32)));
				v171 = and_r(v107, v170);
				v172 = any(&v171);
				if v172 {
					v174 = ideb122be28dcd6b3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v171, a0, v164, v165, v162, v26);
					v175 = bsl_w(v171, v174, v106);
					v176 = orr_r(v105, v171);
					(v179, v180) = (v176, v175);
					break 'b15;
				} else {
					(v179, v180) = (v105, v106);
					break 'b15;
				}
			}
			v181 = bic_r(v107, v179);
			v182 = any(&v181);
			if v182 {
				v184 = lda_u64(v27, v181);
				v186 = lda_u32(add64(v184, v54), v181);
				v189 = i57df5efb432ad82e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v181, a0, v51, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v149);
				v190 = lda_u64(v44, v181);
				v191 = i4a72fad1c49dc2ba(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v181, a0, v190, v51, v189, v162, v26);
				v192 = bsl_w(v181, v191, v180);
				v134 = v192;
				break 'b11;
			} else {
				v134 = v180;
				break 'b11;
			}
		} else {
			v134 = v106;
			break 'b11;
		}
	}
	return v134;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i238c3d256bc28744(cx: Cx) {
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
	i08b3d490460a8f1f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i239ec118486d7ffc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	v0 = k;
	v17 = fla((cx.fp as u64).wrapping_add(3840), 32);
	v19 = ceq_r(a2, splat(0u32 as u32));
	v20 = bic_r(v0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v20, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64).wrapping_add(3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(3844), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(3848), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(3852), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3856), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(3860), 32);
	v32 = lda_u64(a0, v0);
	v34 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v35 = add_r(v34, a1);
	v37 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v39 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v49 = lda_u32(add64(v32, cat_w(add_r(add_r(v37, mul_r(add_r(mul_r(add_r(mul_r(v35, v39), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v49, a2), |j| (((cx.fp as u64).wrapping_add(3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(3864), 32);
	v54 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v56 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v58 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v54, mul_r(add_r(mul_r(v56, v58), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(3868), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(3840), &v0, 32);
	return ;
}

