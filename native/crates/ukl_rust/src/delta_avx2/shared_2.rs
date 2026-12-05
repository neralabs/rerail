//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04181ebd53352663(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v40: R<1>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v138: R<1>;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: u64;
	let mut v151: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u64;
	let mut v295: u32;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v313: u32;
	let mut v314: u64;
	let mut v317: u32;
	let mut v318: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v337: u32;
	let mut v338: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v345: u32;
	let mut v346: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v353: u32;
	let mut v354: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v385: u32;
	let mut v386: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: u32;
	let mut v394: u64;
	let mut v397: u32;
	let mut v398: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v410: u64;
	let mut v413: u32;
	let mut v414: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v421: u32;
	let mut v422: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v438: u32;
	let mut v443: u64;
	let mut v444: u32;
	let mut v445: u64;
	let mut v448: u32;
	let mut v449: u64;
	let mut v452: u32;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v460: u32;
	let mut v461: u64;
	let mut v464: u32;
	let mut v465: u64;
	let mut v468: u32;
	let mut v469: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u32;
	let mut v513: u64;
	let mut v516: u32;
	let mut v517: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v524: u32;
	let mut v525: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v544: u32;
	let mut v545: u64;
	let mut v548: u32;
	let mut v549: u64;
	let mut v552: u32;
	let mut v553: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v560: u32;
	let mut v561: u64;
	let mut v564: u32;
	let mut v565: u64;
	let mut v568: u32;
	let mut v569: u64;
	let mut v572: u32;
	let mut v573: u64;
	let mut v574: u32;
	let mut v575: u64;
	let mut v577: u64;
	let mut v581: u32;
	let mut v586: u64;
	let mut v587: u32;
	let mut v588: u64;
	let mut v591: u32;
	let mut v592: u64;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v600: u64;
	let mut v603: u32;
	let mut v604: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v611: u32;
	let mut v612: u64;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: u32;
	let mut v620: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: u32;
	let mut v632: u64;
	let mut v635: u32;
	let mut v636: u64;
	let mut v639: u32;
	let mut v640: u64;
	let mut v643: u32;
	let mut v644: u64;
	let mut v647: u32;
	let mut v648: u64;
	let mut v651: u32;
	let mut v652: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v671: u32;
	let mut v672: u64;
	let mut v675: u32;
	let mut v676: u64;
	let mut v679: u32;
	let mut v680: u64;
	let mut v683: u32;
	let mut v684: u64;
	let mut v687: u32;
	let mut v688: u64;
	let mut v691: u32;
	let mut v692: u64;
	let mut v695: u32;
	let mut v696: u64;
	let mut v699: u32;
	let mut v700: u64;
	let mut v703: u32;
	let mut v704: u64;
	let mut v707: u32;
	let mut v708: u64;
	let mut v711: u32;
	let mut v712: u64;
	let mut v715: u32;
	let mut v716: u64;
	let mut v717: u32;
	let mut v718: u64;
	let mut v720: u64;
	let mut v724: u32;
	let mut v729: u64;
	let mut v730: u32;
	let mut v731: u64;
	let mut v734: u32;
	let mut v735: u64;
	let mut v738: u32;
	let mut v739: u64;
	let mut v742: u32;
	let mut v743: u64;
	let mut v746: u32;
	let mut v747: u64;
	let mut v750: u32;
	let mut v751: u64;
	let mut v754: u32;
	let mut v755: u64;
	let mut v758: u32;
	let mut v759: u64;
	let mut v762: u32;
	let mut v763: u64;
	let mut v766: u32;
	let mut v767: u64;
	let mut v770: u32;
	let mut v771: u64;
	let mut v774: u32;
	let mut v775: u64;
	let mut v778: u32;
	let mut v779: u64;
	let mut v782: u32;
	let mut v783: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v790: u32;
	let mut v791: u64;
	let mut v794: u32;
	let mut v795: u64;
	let mut v798: u32;
	let mut v799: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v806: u32;
	let mut v807: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v814: u32;
	let mut v815: u64;
	let mut v818: u32;
	let mut v819: u64;
	let mut v822: u32;
	let mut v823: u64;
	let mut v826: u32;
	let mut v827: u64;
	let mut v830: u32;
	let mut v831: u64;
	let mut v834: u32;
	let mut v835: u64;
	let mut v838: u32;
	let mut v839: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v846: u32;
	let mut v847: u64;
	let mut v850: u32;
	let mut v851: u64;
	let mut v854: u32;
	let mut v855: u64;
	let mut v858: u32;
	let mut v859: u64;
	let mut v860: u32;
	let mut v861: u64;
	let mut v863: u64;
	let mut v867: u32;
	let mut v872: u64;
	let mut v873: u32;
	let mut v874: u64;
	let mut v877: u32;
	let mut v878: u64;
	let mut v881: u32;
	let mut v882: u64;
	let mut v885: u32;
	let mut v886: u64;
	let mut v889: u32;
	let mut v890: u64;
	let mut v893: u32;
	let mut v894: u64;
	let mut v897: u32;
	let mut v898: u64;
	let mut v901: u32;
	let mut v902: u64;
	let mut v905: u32;
	let mut v906: u64;
	let mut v909: u32;
	let mut v910: u64;
	let mut v913: u32;
	let mut v914: u64;
	let mut v917: u32;
	let mut v918: u64;
	let mut v921: u32;
	let mut v922: u64;
	let mut v925: u32;
	let mut v926: u64;
	let mut v929: u32;
	let mut v930: u64;
	let mut v933: u32;
	let mut v934: u64;
	let mut v937: u32;
	let mut v938: u64;
	let mut v941: u32;
	let mut v942: u64;
	let mut v945: u32;
	let mut v946: u64;
	let mut v949: u32;
	let mut v950: u64;
	let mut v953: u32;
	let mut v954: u64;
	let mut v957: u32;
	let mut v958: u64;
	let mut v961: u32;
	let mut v962: u64;
	let mut v965: u32;
	let mut v966: u64;
	let mut v969: u32;
	let mut v970: u64;
	let mut v973: u32;
	let mut v974: u64;
	let mut v977: u32;
	let mut v978: u64;
	let mut v981: u32;
	let mut v982: u64;
	let mut v985: u32;
	let mut v986: u64;
	let mut v989: u32;
	let mut v990: u64;
	let mut v993: u32;
	let mut v994: u64;
	let mut v997: u32;
	let mut v998: u64;
	let mut v1001: u32;
	let mut v1002: u64;
	let mut v1003: u32;
	let mut v1004: u64;
	let mut v1006: u64;
	let mut v1010: u32;
	let mut v1015: u64;
	let mut v1016: u32;
	let mut v1017: u64;
	let mut v1020: u32;
	let mut v1021: u64;
	let mut v1024: u32;
	let mut v1025: u64;
	let mut v1028: u32;
	let mut v1029: u64;
	let mut v1032: u32;
	let mut v1033: u64;
	let mut v1036: u32;
	let mut v1037: u64;
	let mut v1040: u32;
	let mut v1041: u64;
	let mut v1044: u32;
	let mut v1045: u64;
	let mut v1048: u32;
	let mut v1049: u64;
	let mut v1052: u32;
	let mut v1053: u64;
	let mut v1056: u32;
	let mut v1057: u64;
	let mut v1060: u32;
	let mut v1061: u64;
	let mut v1064: u32;
	let mut v1065: u64;
	let mut v1068: u32;
	let mut v1069: u64;
	let mut v1072: u32;
	let mut v1073: u64;
	let mut v1076: u32;
	let mut v1077: u64;
	let mut v1080: u32;
	let mut v1081: u64;
	let mut v1084: u32;
	let mut v1085: u64;
	let mut v1088: u32;
	let mut v1089: u64;
	let mut v1092: u32;
	let mut v1093: u64;
	let mut v1096: u32;
	let mut v1097: u64;
	let mut v1100: u32;
	let mut v1101: u64;
	let mut v1104: u32;
	let mut v1105: u64;
	let mut v1108: u32;
	let mut v1109: u64;
	let mut v1112: u32;
	let mut v1113: u64;
	let mut v1116: u32;
	let mut v1117: u64;
	let mut v1120: u32;
	let mut v1121: u64;
	let mut v1124: u32;
	let mut v1125: u64;
	let mut v1128: u32;
	let mut v1129: u64;
	let mut v1132: u32;
	let mut v1133: u64;
	let mut v1136: u32;
	let mut v1137: u64;
	let mut v1140: u32;
	let mut v1141: u64;
	let mut v1144: u32;
	let mut v1145: u64;
	let mut v1146: u32;
	let mut v1147: u64;
	let mut v1149: u64;
	let mut v1153: u32;
	let mut v1158: u64;
	let mut v1159: u32;
	let mut v1160: u64;
	let mut v1163: u32;
	let mut v1164: u64;
	let mut v1167: u32;
	let mut v1168: u64;
	let mut v1171: u32;
	let mut v1172: u64;
	let mut v1175: u32;
	let mut v1176: u64;
	let mut v1179: u32;
	let mut v1180: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1187: u32;
	let mut v1188: u64;
	let mut v1191: u32;
	let mut v1192: u64;
	let mut v1195: u32;
	let mut v1196: u64;
	let mut v1199: u32;
	let mut v1200: u64;
	let mut v1203: u32;
	let mut v1204: u64;
	let mut v1207: u32;
	let mut v1208: u64;
	let mut v1211: u32;
	let mut v1212: u64;
	let mut v1215: u32;
	let mut v1216: u64;
	let mut v1219: u32;
	let mut v1220: u64;
	let mut v1223: u32;
	let mut v1224: u64;
	let mut v1227: u32;
	let mut v1228: u64;
	let mut v1231: u32;
	let mut v1232: u64;
	let mut v1235: u32;
	let mut v1236: u64;
	let mut v1239: u32;
	let mut v1240: u64;
	let mut v1243: u32;
	let mut v1244: u64;
	let mut v1247: u32;
	let mut v1248: u64;
	let mut v1251: u32;
	let mut v1252: u64;
	let mut v1255: u32;
	let mut v1256: u64;
	let mut v1259: u32;
	let mut v1260: u64;
	let mut v1263: u32;
	let mut v1264: u64;
	let mut v1267: u32;
	let mut v1268: u64;
	let mut v1271: u32;
	let mut v1272: u64;
	let mut v1275: u32;
	let mut v1276: u64;
	let mut v1279: u32;
	let mut v1280: u64;
	let mut v1283: u32;
	let mut v1284: u64;
	let mut v1287: u32;
	let mut v1288: u64;
	let mut v1289: u32;
	let mut v1290: u64;
	let mut v1292: u64;
	v40 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (cx.fp as u64).wrapping_add(7936);
	v97 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v99 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v103 = (((v97.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v104 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
	if ((v104 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v108 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, v104);
			v112 = a1.wrapping_add((((v104.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v115 = a2.wrapping_add(((v104.wrapping_mul(v94) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = a4.wrapping_add(v121);
			v123 = a5.wrapping_add(v121);
			v125 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v126 = (v125 != 0u32);
			if v126 {
				v133 = v126;
				break 'b5;
			} else {
				v130 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v131 = (v130 != 0u32);
				v133 = v131;
				break 'b5;
			}
		}
		if v133 {
			return ;
		} else {
			v138 = add_r(splat(a27.wrapping_sub(v108).wrapping_mul(8u32) as u32), a28);
			v143 = (((v122.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v145 = cge_r(v138, splat(v143 as u32));
			v146 = and_r(v40, v145);
			v147 = bic_r(v40, v146);
			v148 = any(&v147);
			if v148 {
				'b12: {
					v150 = v115.wrapping_add(16u64);
					v151 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v151.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v157 = v112.wrapping_add(16u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v158);
						(((v159.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v162 = (((v157 as u64)) as *const u32).read_unaligned();
						v163 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v162);
						(((v163.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v166 = (((v157 as u64)) as *const u32).read_unaligned();
						v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v166);
						(((v167.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v170 = (((v157 as u64)) as *const u32).read_unaligned();
						v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v170);
						(((v171.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v174 = (((v157 as u64)) as *const u32).read_unaligned();
						v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v174);
						(((v175.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v178 = (((v157 as u64)) as *const u32).read_unaligned();
						v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v178);
						(((v179.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v182 = (((v157 as u64)) as *const u32).read_unaligned();
						v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v182);
						(((v183.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v186 = (((v157 as u64)) as *const u32).read_unaligned();
						v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v186);
						(((v187.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v190 = (((v157 as u64)) as *const u32).read_unaligned();
						v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v190);
						(((v191.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v194 = (((v157 as u64)) as *const u32).read_unaligned();
						v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v194);
						(((v195.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v198 = (((v157 as u64)) as *const u32).read_unaligned();
						v199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v198);
						(((v199.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v202 = (((v157 as u64)) as *const u32).read_unaligned();
						v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v202);
						(((v203.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v206 = (((v157 as u64)) as *const u32).read_unaligned();
						v207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v206);
						(((v207.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v210 = (((v157 as u64)) as *const u32).read_unaligned();
						v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v210);
						(((v211.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v214 = (((v157 as u64)) as *const u32).read_unaligned();
						v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v214);
						(((v215.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v218 = (((v157 as u64)) as *const u32).read_unaligned();
						v219 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v218);
						(((v219.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v222 = (((v157 as u64)) as *const u32).read_unaligned();
						v223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v222);
						(((v223.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v226 = (((v157 as u64)) as *const u32).read_unaligned();
						v227 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v226);
						(((v227.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v230 = (((v157 as u64)) as *const u32).read_unaligned();
						v231 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v230);
						(((v231.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v234 = (((v157 as u64)) as *const u32).read_unaligned();
						v235 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v234);
						(((v235.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v238 = (((v157 as u64)) as *const u32).read_unaligned();
						v239 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v238);
						(((v239.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v242 = (((v157 as u64)) as *const u32).read_unaligned();
						v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v242);
						(((v243.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v246 = (((v157 as u64)) as *const u32).read_unaligned();
						v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v246);
						(((v247.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v250 = (((v157 as u64)) as *const u32).read_unaligned();
						v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v250);
						(((v251.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v254 = (((v157 as u64)) as *const u32).read_unaligned();
						v255 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v254);
						(((v255.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v258 = (((v157 as u64)) as *const u32).read_unaligned();
						v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v258);
						(((v259.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v262 = (((v157 as u64)) as *const u32).read_unaligned();
						v263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v262);
						(((v263.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v266 = (((v157 as u64)) as *const u32).read_unaligned();
						v267 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v266);
						(((v267.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v270 = (((v157 as u64)) as *const u32).read_unaligned();
						v271 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v270);
						(((v271.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v274 = (((v157 as u64)) as *const u32).read_unaligned();
						v275 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v274);
						(((v275.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v278 = (((v157 as u64)) as *const u32).read_unaligned();
						v279 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v278);
						(((v279.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v282 = (((v157 as u64)) as *const u32).read_unaligned();
						v283 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v282);
						(((v283.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v286 = (((v157 as u64)) as *const u32).read_unaligned();
						v287 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v286);
						v288 = (((v157 as u64)) as *const u32).read_unaligned();
						v289 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v103, v288);
						v291 = (((v289.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v287, v291);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v295 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v295.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v300 = v112.wrapping_add(20u64);
						v301 = (((v300 as u64)) as *const u32).read_unaligned();
						v302 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v301);
						(((v302.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v305 = (((v300 as u64)) as *const u32).read_unaligned();
						v306 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v305);
						(((v306.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v309 = (((v300 as u64)) as *const u32).read_unaligned();
						v310 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v309);
						(((v310.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v313 = (((v300 as u64)) as *const u32).read_unaligned();
						v314 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v313);
						(((v314.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v317 = (((v300 as u64)) as *const u32).read_unaligned();
						v318 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v317);
						(((v318.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v321 = (((v300 as u64)) as *const u32).read_unaligned();
						v322 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v321);
						(((v322.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v325 = (((v300 as u64)) as *const u32).read_unaligned();
						v326 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v325);
						(((v326.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v329 = (((v300 as u64)) as *const u32).read_unaligned();
						v330 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v329);
						(((v330.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v333 = (((v300 as u64)) as *const u32).read_unaligned();
						v334 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v333);
						(((v334.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v337 = (((v300 as u64)) as *const u32).read_unaligned();
						v338 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v337);
						(((v338.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v341 = (((v300 as u64)) as *const u32).read_unaligned();
						v342 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v341);
						(((v342.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v345 = (((v300 as u64)) as *const u32).read_unaligned();
						v346 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v345);
						(((v346.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v349 = (((v300 as u64)) as *const u32).read_unaligned();
						v350 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v349);
						(((v350.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v353 = (((v300 as u64)) as *const u32).read_unaligned();
						v354 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v353);
						(((v354.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v357 = (((v300 as u64)) as *const u32).read_unaligned();
						v358 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v357);
						(((v358.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v361 = (((v300 as u64)) as *const u32).read_unaligned();
						v362 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v361);
						(((v362.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v365 = (((v300 as u64)) as *const u32).read_unaligned();
						v366 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v365);
						(((v366.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v369 = (((v300 as u64)) as *const u32).read_unaligned();
						v370 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v369);
						(((v370.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v373 = (((v300 as u64)) as *const u32).read_unaligned();
						v374 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v373);
						(((v374.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v377 = (((v300 as u64)) as *const u32).read_unaligned();
						v378 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v377);
						(((v378.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v381 = (((v300 as u64)) as *const u32).read_unaligned();
						v382 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v381);
						(((v382.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v385 = (((v300 as u64)) as *const u32).read_unaligned();
						v386 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v385);
						(((v386.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v389 = (((v300 as u64)) as *const u32).read_unaligned();
						v390 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v389);
						(((v390.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v393 = (((v300 as u64)) as *const u32).read_unaligned();
						v394 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v393);
						(((v394.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v397 = (((v300 as u64)) as *const u32).read_unaligned();
						v398 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v397);
						(((v398.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v401 = (((v300 as u64)) as *const u32).read_unaligned();
						v402 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v401);
						(((v402.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v405 = (((v300 as u64)) as *const u32).read_unaligned();
						v406 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v405);
						(((v406.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v409 = (((v300 as u64)) as *const u32).read_unaligned();
						v410 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v409);
						(((v410.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v413 = (((v300 as u64)) as *const u32).read_unaligned();
						v414 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v413);
						(((v414.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v417 = (((v300 as u64)) as *const u32).read_unaligned();
						v418 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v417);
						(((v418.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v421 = (((v300 as u64)) as *const u32).read_unaligned();
						v422 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v421);
						(((v422.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v425 = (((v300 as u64)) as *const u32).read_unaligned();
						v426 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v425);
						(((v426.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v429 = (((v300 as u64)) as *const u32).read_unaligned();
						v430 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v429);
						v431 = (((v300 as u64)) as *const u32).read_unaligned();
						v432 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v103, v431);
						v434 = (((v432.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v430, v434);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v438 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v438.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v443 = v112.wrapping_add(24u64);
						v444 = (((v443 as u64)) as *const u32).read_unaligned();
						v445 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v444);
						(((v445.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v448 = (((v443 as u64)) as *const u32).read_unaligned();
						v449 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v448);
						(((v449.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v452 = (((v443 as u64)) as *const u32).read_unaligned();
						v453 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v452);
						(((v453.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v456 = (((v443 as u64)) as *const u32).read_unaligned();
						v457 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v456);
						(((v457.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v460 = (((v443 as u64)) as *const u32).read_unaligned();
						v461 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v460);
						(((v461.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v464 = (((v443 as u64)) as *const u32).read_unaligned();
						v465 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v464);
						(((v465.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v468 = (((v443 as u64)) as *const u32).read_unaligned();
						v469 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v468);
						(((v469.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v472 = (((v443 as u64)) as *const u32).read_unaligned();
						v473 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v472);
						(((v473.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v476 = (((v443 as u64)) as *const u32).read_unaligned();
						v477 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v476);
						(((v477.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v480 = (((v443 as u64)) as *const u32).read_unaligned();
						v481 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v480);
						(((v481.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v484 = (((v443 as u64)) as *const u32).read_unaligned();
						v485 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v484);
						(((v485.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v488 = (((v443 as u64)) as *const u32).read_unaligned();
						v489 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v488);
						(((v489.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v492 = (((v443 as u64)) as *const u32).read_unaligned();
						v493 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v492);
						(((v493.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v496 = (((v443 as u64)) as *const u32).read_unaligned();
						v497 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v496);
						(((v497.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v500 = (((v443 as u64)) as *const u32).read_unaligned();
						v501 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v500);
						(((v501.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v504 = (((v443 as u64)) as *const u32).read_unaligned();
						v505 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v504);
						(((v505.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v508 = (((v443 as u64)) as *const u32).read_unaligned();
						v509 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v508);
						(((v509.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v512 = (((v443 as u64)) as *const u32).read_unaligned();
						v513 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v512);
						(((v513.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v516 = (((v443 as u64)) as *const u32).read_unaligned();
						v517 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v516);
						(((v517.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v520 = (((v443 as u64)) as *const u32).read_unaligned();
						v521 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v520);
						(((v521.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v524 = (((v443 as u64)) as *const u32).read_unaligned();
						v525 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v524);
						(((v525.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v528 = (((v443 as u64)) as *const u32).read_unaligned();
						v529 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v528);
						(((v529.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v532 = (((v443 as u64)) as *const u32).read_unaligned();
						v533 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v532);
						(((v533.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v536 = (((v443 as u64)) as *const u32).read_unaligned();
						v537 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v536);
						(((v537.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v540 = (((v443 as u64)) as *const u32).read_unaligned();
						v541 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v540);
						(((v541.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v544 = (((v443 as u64)) as *const u32).read_unaligned();
						v545 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v544);
						(((v545.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v548 = (((v443 as u64)) as *const u32).read_unaligned();
						v549 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v548);
						(((v549.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v552 = (((v443 as u64)) as *const u32).read_unaligned();
						v553 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v552);
						(((v553.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v556 = (((v443 as u64)) as *const u32).read_unaligned();
						v557 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v556);
						(((v557.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v560 = (((v443 as u64)) as *const u32).read_unaligned();
						v561 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v560);
						(((v561.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v564 = (((v443 as u64)) as *const u32).read_unaligned();
						v565 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v564);
						(((v565.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v568 = (((v443 as u64)) as *const u32).read_unaligned();
						v569 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v568);
						(((v569.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v572 = (((v443 as u64)) as *const u32).read_unaligned();
						v573 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v572);
						v574 = (((v443 as u64)) as *const u32).read_unaligned();
						v575 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v103, v574);
						v577 = (((v575.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v573, v577);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v581 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v581.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v586 = v112.wrapping_add(28u64);
						v587 = (((v586 as u64)) as *const u32).read_unaligned();
						v588 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v587);
						(((v588.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v591 = (((v586 as u64)) as *const u32).read_unaligned();
						v592 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v591);
						(((v592.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v595 = (((v586 as u64)) as *const u32).read_unaligned();
						v596 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v595);
						(((v596.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v599 = (((v586 as u64)) as *const u32).read_unaligned();
						v600 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v599);
						(((v600.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v603 = (((v586 as u64)) as *const u32).read_unaligned();
						v604 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v603);
						(((v604.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v607 = (((v586 as u64)) as *const u32).read_unaligned();
						v608 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v607);
						(((v608.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v611 = (((v586 as u64)) as *const u32).read_unaligned();
						v612 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v611);
						(((v612.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v615 = (((v586 as u64)) as *const u32).read_unaligned();
						v616 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v615);
						(((v616.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v619 = (((v586 as u64)) as *const u32).read_unaligned();
						v620 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v619);
						(((v620.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v623 = (((v586 as u64)) as *const u32).read_unaligned();
						v624 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v623);
						(((v624.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v627 = (((v586 as u64)) as *const u32).read_unaligned();
						v628 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v627);
						(((v628.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v631 = (((v586 as u64)) as *const u32).read_unaligned();
						v632 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v631);
						(((v632.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v635 = (((v586 as u64)) as *const u32).read_unaligned();
						v636 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v635);
						(((v636.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v639 = (((v586 as u64)) as *const u32).read_unaligned();
						v640 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v639);
						(((v640.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v643 = (((v586 as u64)) as *const u32).read_unaligned();
						v644 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v643);
						(((v644.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v647 = (((v586 as u64)) as *const u32).read_unaligned();
						v648 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v647);
						(((v648.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v651 = (((v586 as u64)) as *const u32).read_unaligned();
						v652 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v651);
						(((v652.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v655 = (((v586 as u64)) as *const u32).read_unaligned();
						v656 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v655);
						(((v656.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v659 = (((v586 as u64)) as *const u32).read_unaligned();
						v660 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v659);
						(((v660.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v663 = (((v586 as u64)) as *const u32).read_unaligned();
						v664 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v663);
						(((v664.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v667 = (((v586 as u64)) as *const u32).read_unaligned();
						v668 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v667);
						(((v668.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v671 = (((v586 as u64)) as *const u32).read_unaligned();
						v672 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v671);
						(((v672.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v675 = (((v586 as u64)) as *const u32).read_unaligned();
						v676 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v675);
						(((v676.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v679 = (((v586 as u64)) as *const u32).read_unaligned();
						v680 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v679);
						(((v680.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v683 = (((v586 as u64)) as *const u32).read_unaligned();
						v684 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v683);
						(((v684.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v687 = (((v586 as u64)) as *const u32).read_unaligned();
						v688 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v687);
						(((v688.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v691 = (((v586 as u64)) as *const u32).read_unaligned();
						v692 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v691);
						(((v692.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v695 = (((v586 as u64)) as *const u32).read_unaligned();
						v696 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v695);
						(((v696.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v699 = (((v586 as u64)) as *const u32).read_unaligned();
						v700 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v699);
						(((v700.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v703 = (((v586 as u64)) as *const u32).read_unaligned();
						v704 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v703);
						(((v704.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v707 = (((v586 as u64)) as *const u32).read_unaligned();
						v708 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v707);
						(((v708.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v711 = (((v586 as u64)) as *const u32).read_unaligned();
						v712 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v711);
						(((v712.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v715 = (((v586 as u64)) as *const u32).read_unaligned();
						v716 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v715);
						v717 = (((v586 as u64)) as *const u32).read_unaligned();
						v718 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v103, v717);
						v720 = (((v718.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v716, v720);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v724 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v724.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v729 = v112.wrapping_add(32u64);
						v730 = (((v729 as u64)) as *const u32).read_unaligned();
						v731 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v730);
						(((v731.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v734 = (((v729 as u64)) as *const u32).read_unaligned();
						v735 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v734);
						(((v735.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v738 = (((v729 as u64)) as *const u32).read_unaligned();
						v739 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v738);
						(((v739.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v742 = (((v729 as u64)) as *const u32).read_unaligned();
						v743 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v742);
						(((v743.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v746 = (((v729 as u64)) as *const u32).read_unaligned();
						v747 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v746);
						(((v747.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v750 = (((v729 as u64)) as *const u32).read_unaligned();
						v751 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v750);
						(((v751.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v754 = (((v729 as u64)) as *const u32).read_unaligned();
						v755 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v754);
						(((v755.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v758 = (((v729 as u64)) as *const u32).read_unaligned();
						v759 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v758);
						(((v759.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v762 = (((v729 as u64)) as *const u32).read_unaligned();
						v763 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v762);
						(((v763.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v766 = (((v729 as u64)) as *const u32).read_unaligned();
						v767 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v766);
						(((v767.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v770 = (((v729 as u64)) as *const u32).read_unaligned();
						v771 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v770);
						(((v771.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v774 = (((v729 as u64)) as *const u32).read_unaligned();
						v775 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v774);
						(((v775.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v778 = (((v729 as u64)) as *const u32).read_unaligned();
						v779 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v778);
						(((v779.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v782 = (((v729 as u64)) as *const u32).read_unaligned();
						v783 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v782);
						(((v783.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v786 = (((v729 as u64)) as *const u32).read_unaligned();
						v787 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v786);
						(((v787.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v790 = (((v729 as u64)) as *const u32).read_unaligned();
						v791 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v790);
						(((v791.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v794 = (((v729 as u64)) as *const u32).read_unaligned();
						v795 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v794);
						(((v795.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v798 = (((v729 as u64)) as *const u32).read_unaligned();
						v799 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v798);
						(((v799.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v802 = (((v729 as u64)) as *const u32).read_unaligned();
						v803 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v802);
						(((v803.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v806 = (((v729 as u64)) as *const u32).read_unaligned();
						v807 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v806);
						(((v807.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v810 = (((v729 as u64)) as *const u32).read_unaligned();
						v811 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v810);
						(((v811.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v814 = (((v729 as u64)) as *const u32).read_unaligned();
						v815 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v814);
						(((v815.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v818 = (((v729 as u64)) as *const u32).read_unaligned();
						v819 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v818);
						(((v819.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v822 = (((v729 as u64)) as *const u32).read_unaligned();
						v823 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v822);
						(((v823.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v826 = (((v729 as u64)) as *const u32).read_unaligned();
						v827 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v826);
						(((v827.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v830 = (((v729 as u64)) as *const u32).read_unaligned();
						v831 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v830);
						(((v831.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v834 = (((v729 as u64)) as *const u32).read_unaligned();
						v835 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v834);
						(((v835.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v838 = (((v729 as u64)) as *const u32).read_unaligned();
						v839 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v838);
						(((v839.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v842 = (((v729 as u64)) as *const u32).read_unaligned();
						v843 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v842);
						(((v843.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v846 = (((v729 as u64)) as *const u32).read_unaligned();
						v847 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v846);
						(((v847.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v850 = (((v729 as u64)) as *const u32).read_unaligned();
						v851 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v850);
						(((v851.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v854 = (((v729 as u64)) as *const u32).read_unaligned();
						v855 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v854);
						(((v855.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v858 = (((v729 as u64)) as *const u32).read_unaligned();
						v859 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v858);
						v860 = (((v729 as u64)) as *const u32).read_unaligned();
						v861 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v103, v860);
						v863 = (((v861.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v859, v863);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v867 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v867.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v872 = v112.wrapping_add(36u64);
						v873 = (((v872 as u64)) as *const u32).read_unaligned();
						v874 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v873);
						(((v874.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v877 = (((v872 as u64)) as *const u32).read_unaligned();
						v878 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v877);
						(((v878.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v881 = (((v872 as u64)) as *const u32).read_unaligned();
						v882 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v881);
						(((v882.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v885 = (((v872 as u64)) as *const u32).read_unaligned();
						v886 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v885);
						(((v886.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v889 = (((v872 as u64)) as *const u32).read_unaligned();
						v890 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v889);
						(((v890.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v893 = (((v872 as u64)) as *const u32).read_unaligned();
						v894 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v893);
						(((v894.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v897 = (((v872 as u64)) as *const u32).read_unaligned();
						v898 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v897);
						(((v898.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v901 = (((v872 as u64)) as *const u32).read_unaligned();
						v902 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v901);
						(((v902.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v905 = (((v872 as u64)) as *const u32).read_unaligned();
						v906 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v905);
						(((v906.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v909 = (((v872 as u64)) as *const u32).read_unaligned();
						v910 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v909);
						(((v910.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v913 = (((v872 as u64)) as *const u32).read_unaligned();
						v914 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v913);
						(((v914.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v917 = (((v872 as u64)) as *const u32).read_unaligned();
						v918 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v917);
						(((v918.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v921 = (((v872 as u64)) as *const u32).read_unaligned();
						v922 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v921);
						(((v922.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v925 = (((v872 as u64)) as *const u32).read_unaligned();
						v926 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v925);
						(((v926.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v929 = (((v872 as u64)) as *const u32).read_unaligned();
						v930 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v929);
						(((v930.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v933 = (((v872 as u64)) as *const u32).read_unaligned();
						v934 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v933);
						(((v934.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v937 = (((v872 as u64)) as *const u32).read_unaligned();
						v938 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v937);
						(((v938.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v941 = (((v872 as u64)) as *const u32).read_unaligned();
						v942 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v941);
						(((v942.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v945 = (((v872 as u64)) as *const u32).read_unaligned();
						v946 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v945);
						(((v946.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v949 = (((v872 as u64)) as *const u32).read_unaligned();
						v950 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v949);
						(((v950.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v953 = (((v872 as u64)) as *const u32).read_unaligned();
						v954 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v953);
						(((v954.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v957 = (((v872 as u64)) as *const u32).read_unaligned();
						v958 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v957);
						(((v958.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v961 = (((v872 as u64)) as *const u32).read_unaligned();
						v962 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v961);
						(((v962.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v965 = (((v872 as u64)) as *const u32).read_unaligned();
						v966 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v965);
						(((v966.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v969 = (((v872 as u64)) as *const u32).read_unaligned();
						v970 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v969);
						(((v970.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v973 = (((v872 as u64)) as *const u32).read_unaligned();
						v974 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v973);
						(((v974.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v977 = (((v872 as u64)) as *const u32).read_unaligned();
						v978 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v977);
						(((v978.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v981 = (((v872 as u64)) as *const u32).read_unaligned();
						v982 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v981);
						(((v982.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v985 = (((v872 as u64)) as *const u32).read_unaligned();
						v986 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v985);
						(((v986.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v989 = (((v872 as u64)) as *const u32).read_unaligned();
						v990 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v989);
						(((v990.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v993 = (((v872 as u64)) as *const u32).read_unaligned();
						v994 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v993);
						(((v994.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v997 = (((v872 as u64)) as *const u32).read_unaligned();
						v998 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v997);
						(((v998.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1001 = (((v872 as u64)) as *const u32).read_unaligned();
						v1002 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1001);
						v1003 = (((v872 as u64)) as *const u32).read_unaligned();
						v1004 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v103, v1003);
						v1006 = (((v1004.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v1002, v1006);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1010 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v1010.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1015 = v112.wrapping_add(40u64);
						v1016 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1017 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1016);
						(((v1017.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1020 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1021 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1020);
						(((v1021.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1024 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1025 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1024);
						(((v1025.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1028 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1029 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1028);
						(((v1029.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1032 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1033 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1032);
						(((v1033.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1036 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1037 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1036);
						(((v1037.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1040 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1041 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1040);
						(((v1041.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1044 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1045 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1044);
						(((v1045.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1048 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1049 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1048);
						(((v1049.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1052 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1053 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1052);
						(((v1053.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1056 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1057 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1056);
						(((v1057.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1060 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1061 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1060);
						(((v1061.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1064 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1065 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1064);
						(((v1065.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1068 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1069 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1068);
						(((v1069.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1072 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1073 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1072);
						(((v1073.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1076 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1077 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1076);
						(((v1077.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1080 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1081 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1080);
						(((v1081.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1084 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1085 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1084);
						(((v1085.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1088 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1089 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1088);
						(((v1089.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1092 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1093 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1092);
						(((v1093.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1096 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1097 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1096);
						(((v1097.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1100 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1101 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1100);
						(((v1101.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1104 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1105 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1104);
						(((v1105.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1108 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1109 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1108);
						(((v1109.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1112 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1113 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1112);
						(((v1113.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1116 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1117 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1116);
						(((v1117.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1120 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1120);
						(((v1121.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1124 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1124);
						(((v1125.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1128 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1128);
						(((v1129.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1132 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1132);
						(((v1133.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1136 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1136);
						(((v1137.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1140 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1140);
						(((v1141.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1144 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1144);
						v1146 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1147 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v103, v1146);
						v1149 = (((v1147.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v1145, v1149);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v1153 = (((v150 as u64)) as *const u32).read_unaligned();
				if ((((v1153.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1158 = v112.wrapping_add(44u64);
					v1159 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1159);
					(((v1160.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1163 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1164 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1163);
					(((v1164.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1167 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1167);
					(((v1168.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1171 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1171);
					(((v1172.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1175 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1175);
					(((v1176.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1179 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1179);
					(((v1180.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1183 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1184 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1183);
					(((v1184.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1187 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1187);
					(((v1188.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1191 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1191);
					(((v1192.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1195 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1195);
					(((v1196.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1199 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1200 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1199);
					(((v1200.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1203 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1203);
					(((v1204.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1207 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1207);
					(((v1208.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1211 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1212 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1211);
					(((v1212.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1215 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1216 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1215);
					(((v1216.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1219 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1220 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1219);
					(((v1220.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1223 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1223);
					(((v1224.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1227 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1228 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1227);
					(((v1228.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1231 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1232 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1231);
					(((v1232.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1235 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1236 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1235);
					(((v1236.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1239 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1240 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1239);
					(((v1240.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1243 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1243);
					(((v1244.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1247 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1247);
					(((v1248.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1251 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1252 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1251);
					(((v1252.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1255 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1256 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1255);
					(((v1256.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1259 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1260 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1259);
					(((v1260.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1263 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1264 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1263);
					(((v1264.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1267 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1268 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1267);
					(((v1268.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1271 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1272 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1271);
					(((v1272.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1275 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1276 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1275);
					(((v1276.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1279 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1280 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1279);
					(((v1280.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1283 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1284 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1283);
					(((v1284.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1287 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1288 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v96, v1287);
					v1289 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1290 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v103, v1289);
					v1292 = (((v1290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v1288, v1292);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04593c8659a037df(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = i82141349528a2365(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04c22d85395c8d85(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (cx.fp as u64).wrapping_add(19968);
				v102 = (cx.fp as u64).wrapping_add(26624);
				ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v63, v66, false);
				v104 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (cx.fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v111);
				v113 = (cx.fp as u64).wrapping_add(35328);
				i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v112, v108);
				v115 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v118);
				v120 = (cx.fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v122);
				v124 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (cx.fp as u64).wrapping_add(40960);
				i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v123, v101, v128);
				v131 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (cx.fp as u64).wrapping_add(44288);
				i76bff079c21a43af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v101, v109, v119, v120);
				v136 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				ifc140e6c3b3723c9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04e533b582ddac88(cx: Cx) {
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
	i9ba9a80789b7fe8b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04f4c652a37aa67a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 7] as u32);
			v38 = (words1(a2)[first(&v36) & 7] as u32);
			v39 = i12a9f70c9feeb5cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i051c4c6dd11a2f04(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v2: R<1>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	v2 = k;
	v26 = fla((cx.fp as u64).wrapping_add(5888), 352);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 352), l64(a0), &v2, 176);
	v28 = fla((cx.fp as u64).wrapping_add(17408), 352);
	v29 = add64(v28, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(17408).wrapping_add(0u64), iota(0), 352), at((cx.fp as u64).wrapping_add(5888).wrapping_add(0u64), iota(0), 352), &v2, 176);
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(264u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(272u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(280u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(288u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(296u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(300u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(304u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(308u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(312u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(316u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(320u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(324u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(328u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(332u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(336u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(17408).wrapping_add(344u64)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	return ;
}

/// `digest_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0536f939e122569e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = lda_u64(a0, v1);
		v14 = lda_u32(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0569ced3d4f7c2d0(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i8c69c94b170adbbd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05ed56bb1af3de18(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v9 = 0u32;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v33 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v34 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v33, a3, 1u32);
			v35 = lo::<1, 2>(v34);
			v40 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v42 = clt_r(v35, v40);
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v35, v40);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v44);
				v58 = add_r(v40, mul_r(v51, v56));
				(v61, v62, v63) = (v44, v44, splat(v9 as u32));
				'l6: loop {
					v64 = any(&v61);
					if v64 {
						v66 = iota(cx.lid0 % 32);
						v67 = (words1(v66)[first(&v61) & 7] as u32);
						v69 = ceq_r(v66, splat(v67 as u32));
						v70 = and_r(v61, v69);
						v71 = (l64(a0)[first(&v70) & 7] as u64);
						v72 = (l64(a1)[first(&v70) & 7] as u64);
						v73 = (l64(a2)[first(&v70) & 7] as u64);
						v74 = (words1(a3)[first(&v70) & 7] as u32);
						v75 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v70, v71, v72, v73, 0u32, v74);
						v76 = bsl_r(v70, splat(v75 as u32), v63);
						v77 = bic_r(v61, v70);
						(v61, v62, v63) = (v77, v70, v76);
						continue 'l6;
					} else {
						v80 = bsl_r(v44, add_r(v58, v63), v35);
						v49 = v80;
						break 'b5;
					}
				}
			} else {
				v49 = v35;
				break 'b5;
			}
		} else {
			v47 = ic4ca5b4ca4442f60(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `px_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05fc3578169048ec(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: u32;
	v0 = k;
	v7 = 0u32;
	v15 = (l64(a0)[first(&v0) & 7] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = (l64(a3)[first(&v0) & 7] as u64);
	v21 = eq64(a3, splat64(v19 as u64));
	v22 = bic_r(v0, v21);
	v23 = orr_r(v18, v22);
	v24 = any(&v23);
	if v24 {
		v27 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v30 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v0);
		(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v0, 0u32, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
		'l3: loop {
			v47 = any(&v34);
			if v47 {
				v50 = clt_r(splat(v35 as u32), v30);
				v51 = and_r(v34, v50);
				v52 = any(&v51);
				if v52 {
					'b10: {
						v55 = bsl_r(v51, v27, v36);
						v56 = add_r(v55, splat(4u32 as u32));
						v57 = 5u32.wrapping_mul(v35);
						v63 = lda_u32(add64(a0, cat_w(add_r(v56, splat(4u32.wrapping_mul(v57.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v51);
						v64 = bsl_r(v51, v63, v37);
						v66 = cne_r(v64, a2);
						v67 = and_r(v51, v66);
						v68 = bic_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v72 = bsl_r(v68, v27, v38);
							v73 = add_r(v72, splat(4u32 as u32));
							v79 = lda_u32(add64(a0, cat_w(add_r(v73, splat(4u32.wrapping_mul(v57.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v80 = bsl_r(v68, v79, v39);
							v81 = bsl_r(v68, v27, v40);
							v82 = add_r(v81, splat(4u32 as u32));
							v88 = lda_u32(add64(a0, cat_w(add_r(v82, splat(4u32.wrapping_mul(v57.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v89 = bsl_r(v68, v88, v41);
							v90 = bsl_r(v68, v27, v42);
							v91 = add_r(v90, splat(4u32 as u32));
							v97 = lda_u32(add64(a0, cat_w(add_r(v91, splat(4u32.wrapping_mul(v57.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v98 = bsl_r(v68, v97, v43);
							v99 = if00225b69c0a7aed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v68, a3, a4, a2, v80);
							v106 = add64(a0, cat_w(add_r(v98, mul_r(splat(4u32 as u32), and_r(and_r(v99, sub_r(v89, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
							v108 = { let a = l64(v106); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v68); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v109 = bsl_r(v68, v108, v44);
							v110 = bsl_r(v68, v27, v45);
							v111 = add_r(v110, splat(4u32 as u32));
							v117 = lda_u32(add64(a0, cat_w(add_r(v111, splat(4u32.wrapping_mul(v57.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v118 = bsl_r(v68, v117, v46);
							sta_u32(add64(a0, cat_w(add_r(v118, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v68, v109);
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v72, v80, v81, v89, v90, v98, v109, v110, v118);
							break 'b10;
						} else {
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v38, v39, v40, v41, v42, v43, v44, v45, v46);
							break 'b10;
						}
					}
					if v52 {
						v136 = v35.wrapping_add(1u32);
						(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v51, v136, v55, v64, v126, v127, v128, v129, v130, v131, v132, v133, v134);
						continue 'l3;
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
		i6e9ba0854130a2e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, v19, a4);
		return ;
	}
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0652d1c586ab63a3(cx: Cx) {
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
	i021384dbd274a8a2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

