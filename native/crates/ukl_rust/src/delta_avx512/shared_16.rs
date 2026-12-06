//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a92e94276232d26(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	v96 = (fp as u64).wrapping_add(7936);
	v97 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v99 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v103 = (((v97.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v104 = ibe6d247a837ab50d(cx, fp.wrapping_add(20480), v40, a5, a3, a27);
	if ((v104 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v108 = iac6657bd4d719089(cx, fp.wrapping_add(20480), v40, a5, a3, v104);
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
			v138 = add_r(splat(a27.wrapping_sub(v108).wrapping_mul(16u32) as u32), a28);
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
						v159 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v158);
						(((v159.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v162 = (((v157 as u64)) as *const u32).read_unaligned();
						v163 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v162);
						(((v163.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v166 = (((v157 as u64)) as *const u32).read_unaligned();
						v167 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v166);
						(((v167.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v170 = (((v157 as u64)) as *const u32).read_unaligned();
						v171 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v170);
						(((v171.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v174 = (((v157 as u64)) as *const u32).read_unaligned();
						v175 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v174);
						(((v175.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v178 = (((v157 as u64)) as *const u32).read_unaligned();
						v179 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v178);
						(((v179.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v182 = (((v157 as u64)) as *const u32).read_unaligned();
						v183 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v182);
						(((v183.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v186 = (((v157 as u64)) as *const u32).read_unaligned();
						v187 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v186);
						(((v187.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v190 = (((v157 as u64)) as *const u32).read_unaligned();
						v191 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v190);
						(((v191.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v194 = (((v157 as u64)) as *const u32).read_unaligned();
						v195 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v194);
						(((v195.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v198 = (((v157 as u64)) as *const u32).read_unaligned();
						v199 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v198);
						(((v199.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v202 = (((v157 as u64)) as *const u32).read_unaligned();
						v203 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v202);
						(((v203.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v206 = (((v157 as u64)) as *const u32).read_unaligned();
						v207 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v206);
						(((v207.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v210 = (((v157 as u64)) as *const u32).read_unaligned();
						v211 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v210);
						(((v211.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v214 = (((v157 as u64)) as *const u32).read_unaligned();
						v215 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v214);
						(((v215.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v218 = (((v157 as u64)) as *const u32).read_unaligned();
						v219 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v218);
						(((v219.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v222 = (((v157 as u64)) as *const u32).read_unaligned();
						v223 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v222);
						(((v223.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v226 = (((v157 as u64)) as *const u32).read_unaligned();
						v227 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v226);
						(((v227.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v230 = (((v157 as u64)) as *const u32).read_unaligned();
						v231 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v230);
						(((v231.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v234 = (((v157 as u64)) as *const u32).read_unaligned();
						v235 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v234);
						(((v235.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v238 = (((v157 as u64)) as *const u32).read_unaligned();
						v239 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v238);
						(((v239.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v242 = (((v157 as u64)) as *const u32).read_unaligned();
						v243 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v242);
						(((v243.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v246 = (((v157 as u64)) as *const u32).read_unaligned();
						v247 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v246);
						(((v247.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v250 = (((v157 as u64)) as *const u32).read_unaligned();
						v251 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v250);
						(((v251.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v254 = (((v157 as u64)) as *const u32).read_unaligned();
						v255 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v254);
						(((v255.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v258 = (((v157 as u64)) as *const u32).read_unaligned();
						v259 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v258);
						(((v259.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v262 = (((v157 as u64)) as *const u32).read_unaligned();
						v263 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v262);
						(((v263.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v266 = (((v157 as u64)) as *const u32).read_unaligned();
						v267 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v266);
						(((v267.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v270 = (((v157 as u64)) as *const u32).read_unaligned();
						v271 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v270);
						(((v271.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v274 = (((v157 as u64)) as *const u32).read_unaligned();
						v275 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v274);
						(((v275.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v278 = (((v157 as u64)) as *const u32).read_unaligned();
						v279 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v278);
						(((v279.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v282 = (((v157 as u64)) as *const u32).read_unaligned();
						v283 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v282);
						(((v283.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v286 = (((v157 as u64)) as *const u32).read_unaligned();
						v287 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v286);
						v288 = (((v157 as u64)) as *const u32).read_unaligned();
						v289 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v147, v103, v288);
						v291 = (((v289.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i9370bba299e94a4e(cx, fp.wrapping_add(20480), v147, v287, v291);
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
						v302 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v301);
						(((v302.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v305 = (((v300 as u64)) as *const u32).read_unaligned();
						v306 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v305);
						(((v306.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v309 = (((v300 as u64)) as *const u32).read_unaligned();
						v310 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v309);
						(((v310.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v313 = (((v300 as u64)) as *const u32).read_unaligned();
						v314 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v313);
						(((v314.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v317 = (((v300 as u64)) as *const u32).read_unaligned();
						v318 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v317);
						(((v318.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v321 = (((v300 as u64)) as *const u32).read_unaligned();
						v322 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v321);
						(((v322.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v325 = (((v300 as u64)) as *const u32).read_unaligned();
						v326 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v325);
						(((v326.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v329 = (((v300 as u64)) as *const u32).read_unaligned();
						v330 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v329);
						(((v330.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v333 = (((v300 as u64)) as *const u32).read_unaligned();
						v334 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v333);
						(((v334.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v337 = (((v300 as u64)) as *const u32).read_unaligned();
						v338 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v337);
						(((v338.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v341 = (((v300 as u64)) as *const u32).read_unaligned();
						v342 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v341);
						(((v342.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v345 = (((v300 as u64)) as *const u32).read_unaligned();
						v346 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v345);
						(((v346.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v349 = (((v300 as u64)) as *const u32).read_unaligned();
						v350 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v349);
						(((v350.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v353 = (((v300 as u64)) as *const u32).read_unaligned();
						v354 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v353);
						(((v354.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v357 = (((v300 as u64)) as *const u32).read_unaligned();
						v358 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v357);
						(((v358.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v361 = (((v300 as u64)) as *const u32).read_unaligned();
						v362 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v361);
						(((v362.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v365 = (((v300 as u64)) as *const u32).read_unaligned();
						v366 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v365);
						(((v366.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v369 = (((v300 as u64)) as *const u32).read_unaligned();
						v370 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v369);
						(((v370.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v373 = (((v300 as u64)) as *const u32).read_unaligned();
						v374 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v373);
						(((v374.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v377 = (((v300 as u64)) as *const u32).read_unaligned();
						v378 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v377);
						(((v378.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v381 = (((v300 as u64)) as *const u32).read_unaligned();
						v382 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v381);
						(((v382.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v385 = (((v300 as u64)) as *const u32).read_unaligned();
						v386 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v385);
						(((v386.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v389 = (((v300 as u64)) as *const u32).read_unaligned();
						v390 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v389);
						(((v390.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v393 = (((v300 as u64)) as *const u32).read_unaligned();
						v394 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v393);
						(((v394.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v397 = (((v300 as u64)) as *const u32).read_unaligned();
						v398 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v397);
						(((v398.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v401 = (((v300 as u64)) as *const u32).read_unaligned();
						v402 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v401);
						(((v402.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v405 = (((v300 as u64)) as *const u32).read_unaligned();
						v406 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v405);
						(((v406.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v409 = (((v300 as u64)) as *const u32).read_unaligned();
						v410 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v409);
						(((v410.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v413 = (((v300 as u64)) as *const u32).read_unaligned();
						v414 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v413);
						(((v414.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v417 = (((v300 as u64)) as *const u32).read_unaligned();
						v418 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v417);
						(((v418.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v421 = (((v300 as u64)) as *const u32).read_unaligned();
						v422 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v421);
						(((v422.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v425 = (((v300 as u64)) as *const u32).read_unaligned();
						v426 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v425);
						(((v426.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v429 = (((v300 as u64)) as *const u32).read_unaligned();
						v430 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v429);
						v431 = (((v300 as u64)) as *const u32).read_unaligned();
						v432 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v147, v103, v431);
						v434 = (((v432.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i9370bba299e94a4e(cx, fp.wrapping_add(20480), v147, v430, v434);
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
						v445 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v444);
						(((v445.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v448 = (((v443 as u64)) as *const u32).read_unaligned();
						v449 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v448);
						(((v449.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v452 = (((v443 as u64)) as *const u32).read_unaligned();
						v453 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v452);
						(((v453.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v456 = (((v443 as u64)) as *const u32).read_unaligned();
						v457 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v456);
						(((v457.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v460 = (((v443 as u64)) as *const u32).read_unaligned();
						v461 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v460);
						(((v461.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v464 = (((v443 as u64)) as *const u32).read_unaligned();
						v465 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v464);
						(((v465.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v468 = (((v443 as u64)) as *const u32).read_unaligned();
						v469 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v468);
						(((v469.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v472 = (((v443 as u64)) as *const u32).read_unaligned();
						v473 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v472);
						(((v473.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v476 = (((v443 as u64)) as *const u32).read_unaligned();
						v477 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v476);
						(((v477.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v480 = (((v443 as u64)) as *const u32).read_unaligned();
						v481 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v480);
						(((v481.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v484 = (((v443 as u64)) as *const u32).read_unaligned();
						v485 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v484);
						(((v485.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v488 = (((v443 as u64)) as *const u32).read_unaligned();
						v489 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v488);
						(((v489.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v492 = (((v443 as u64)) as *const u32).read_unaligned();
						v493 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v492);
						(((v493.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v496 = (((v443 as u64)) as *const u32).read_unaligned();
						v497 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v496);
						(((v497.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v500 = (((v443 as u64)) as *const u32).read_unaligned();
						v501 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v500);
						(((v501.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v504 = (((v443 as u64)) as *const u32).read_unaligned();
						v505 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v504);
						(((v505.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v508 = (((v443 as u64)) as *const u32).read_unaligned();
						v509 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v508);
						(((v509.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v512 = (((v443 as u64)) as *const u32).read_unaligned();
						v513 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v512);
						(((v513.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v516 = (((v443 as u64)) as *const u32).read_unaligned();
						v517 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v516);
						(((v517.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v520 = (((v443 as u64)) as *const u32).read_unaligned();
						v521 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v520);
						(((v521.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v524 = (((v443 as u64)) as *const u32).read_unaligned();
						v525 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v524);
						(((v525.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v528 = (((v443 as u64)) as *const u32).read_unaligned();
						v529 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v528);
						(((v529.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v532 = (((v443 as u64)) as *const u32).read_unaligned();
						v533 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v532);
						(((v533.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v536 = (((v443 as u64)) as *const u32).read_unaligned();
						v537 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v536);
						(((v537.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v540 = (((v443 as u64)) as *const u32).read_unaligned();
						v541 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v540);
						(((v541.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v544 = (((v443 as u64)) as *const u32).read_unaligned();
						v545 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v544);
						(((v545.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v548 = (((v443 as u64)) as *const u32).read_unaligned();
						v549 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v548);
						(((v549.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v552 = (((v443 as u64)) as *const u32).read_unaligned();
						v553 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v552);
						(((v553.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v556 = (((v443 as u64)) as *const u32).read_unaligned();
						v557 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v556);
						(((v557.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v560 = (((v443 as u64)) as *const u32).read_unaligned();
						v561 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v560);
						(((v561.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v564 = (((v443 as u64)) as *const u32).read_unaligned();
						v565 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v564);
						(((v565.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v568 = (((v443 as u64)) as *const u32).read_unaligned();
						v569 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v568);
						(((v569.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v572 = (((v443 as u64)) as *const u32).read_unaligned();
						v573 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v572);
						v574 = (((v443 as u64)) as *const u32).read_unaligned();
						v575 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v147, v103, v574);
						v577 = (((v575.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i9370bba299e94a4e(cx, fp.wrapping_add(20480), v147, v573, v577);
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
						v588 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v587);
						(((v588.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v591 = (((v586 as u64)) as *const u32).read_unaligned();
						v592 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v591);
						(((v592.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v595 = (((v586 as u64)) as *const u32).read_unaligned();
						v596 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v595);
						(((v596.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v599 = (((v586 as u64)) as *const u32).read_unaligned();
						v600 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v599);
						(((v600.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v603 = (((v586 as u64)) as *const u32).read_unaligned();
						v604 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v603);
						(((v604.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v607 = (((v586 as u64)) as *const u32).read_unaligned();
						v608 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v607);
						(((v608.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v611 = (((v586 as u64)) as *const u32).read_unaligned();
						v612 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v611);
						(((v612.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v615 = (((v586 as u64)) as *const u32).read_unaligned();
						v616 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v615);
						(((v616.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v619 = (((v586 as u64)) as *const u32).read_unaligned();
						v620 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v619);
						(((v620.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v623 = (((v586 as u64)) as *const u32).read_unaligned();
						v624 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v623);
						(((v624.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v627 = (((v586 as u64)) as *const u32).read_unaligned();
						v628 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v627);
						(((v628.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v631 = (((v586 as u64)) as *const u32).read_unaligned();
						v632 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v631);
						(((v632.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v635 = (((v586 as u64)) as *const u32).read_unaligned();
						v636 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v635);
						(((v636.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v639 = (((v586 as u64)) as *const u32).read_unaligned();
						v640 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v639);
						(((v640.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v643 = (((v586 as u64)) as *const u32).read_unaligned();
						v644 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v643);
						(((v644.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v647 = (((v586 as u64)) as *const u32).read_unaligned();
						v648 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v647);
						(((v648.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v651 = (((v586 as u64)) as *const u32).read_unaligned();
						v652 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v651);
						(((v652.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v655 = (((v586 as u64)) as *const u32).read_unaligned();
						v656 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v655);
						(((v656.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v659 = (((v586 as u64)) as *const u32).read_unaligned();
						v660 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v659);
						(((v660.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v663 = (((v586 as u64)) as *const u32).read_unaligned();
						v664 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v663);
						(((v664.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v667 = (((v586 as u64)) as *const u32).read_unaligned();
						v668 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v667);
						(((v668.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v671 = (((v586 as u64)) as *const u32).read_unaligned();
						v672 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v671);
						(((v672.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v675 = (((v586 as u64)) as *const u32).read_unaligned();
						v676 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v675);
						(((v676.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v679 = (((v586 as u64)) as *const u32).read_unaligned();
						v680 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v679);
						(((v680.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v683 = (((v586 as u64)) as *const u32).read_unaligned();
						v684 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v683);
						(((v684.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v687 = (((v586 as u64)) as *const u32).read_unaligned();
						v688 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v687);
						(((v688.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v691 = (((v586 as u64)) as *const u32).read_unaligned();
						v692 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v691);
						(((v692.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v695 = (((v586 as u64)) as *const u32).read_unaligned();
						v696 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v695);
						(((v696.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v699 = (((v586 as u64)) as *const u32).read_unaligned();
						v700 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v699);
						(((v700.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v703 = (((v586 as u64)) as *const u32).read_unaligned();
						v704 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v703);
						(((v704.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v707 = (((v586 as u64)) as *const u32).read_unaligned();
						v708 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v707);
						(((v708.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v711 = (((v586 as u64)) as *const u32).read_unaligned();
						v712 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v711);
						(((v712.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v715 = (((v586 as u64)) as *const u32).read_unaligned();
						v716 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v715);
						v717 = (((v586 as u64)) as *const u32).read_unaligned();
						v718 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v147, v103, v717);
						v720 = (((v718.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i9370bba299e94a4e(cx, fp.wrapping_add(20480), v147, v716, v720);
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
						v731 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v730);
						(((v731.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v734 = (((v729 as u64)) as *const u32).read_unaligned();
						v735 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v734);
						(((v735.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v738 = (((v729 as u64)) as *const u32).read_unaligned();
						v739 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v738);
						(((v739.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v742 = (((v729 as u64)) as *const u32).read_unaligned();
						v743 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v742);
						(((v743.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v746 = (((v729 as u64)) as *const u32).read_unaligned();
						v747 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v746);
						(((v747.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v750 = (((v729 as u64)) as *const u32).read_unaligned();
						v751 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v750);
						(((v751.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v754 = (((v729 as u64)) as *const u32).read_unaligned();
						v755 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v754);
						(((v755.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v758 = (((v729 as u64)) as *const u32).read_unaligned();
						v759 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v758);
						(((v759.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v762 = (((v729 as u64)) as *const u32).read_unaligned();
						v763 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v762);
						(((v763.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v766 = (((v729 as u64)) as *const u32).read_unaligned();
						v767 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v766);
						(((v767.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v770 = (((v729 as u64)) as *const u32).read_unaligned();
						v771 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v770);
						(((v771.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v774 = (((v729 as u64)) as *const u32).read_unaligned();
						v775 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v774);
						(((v775.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v778 = (((v729 as u64)) as *const u32).read_unaligned();
						v779 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v778);
						(((v779.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v782 = (((v729 as u64)) as *const u32).read_unaligned();
						v783 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v782);
						(((v783.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v786 = (((v729 as u64)) as *const u32).read_unaligned();
						v787 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v786);
						(((v787.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v790 = (((v729 as u64)) as *const u32).read_unaligned();
						v791 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v790);
						(((v791.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v794 = (((v729 as u64)) as *const u32).read_unaligned();
						v795 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v794);
						(((v795.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v798 = (((v729 as u64)) as *const u32).read_unaligned();
						v799 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v798);
						(((v799.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v802 = (((v729 as u64)) as *const u32).read_unaligned();
						v803 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v802);
						(((v803.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v806 = (((v729 as u64)) as *const u32).read_unaligned();
						v807 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v806);
						(((v807.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v810 = (((v729 as u64)) as *const u32).read_unaligned();
						v811 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v810);
						(((v811.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v814 = (((v729 as u64)) as *const u32).read_unaligned();
						v815 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v814);
						(((v815.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v818 = (((v729 as u64)) as *const u32).read_unaligned();
						v819 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v818);
						(((v819.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v822 = (((v729 as u64)) as *const u32).read_unaligned();
						v823 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v822);
						(((v823.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v826 = (((v729 as u64)) as *const u32).read_unaligned();
						v827 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v826);
						(((v827.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v830 = (((v729 as u64)) as *const u32).read_unaligned();
						v831 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v830);
						(((v831.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v834 = (((v729 as u64)) as *const u32).read_unaligned();
						v835 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v834);
						(((v835.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v838 = (((v729 as u64)) as *const u32).read_unaligned();
						v839 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v838);
						(((v839.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v842 = (((v729 as u64)) as *const u32).read_unaligned();
						v843 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v842);
						(((v843.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v846 = (((v729 as u64)) as *const u32).read_unaligned();
						v847 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v846);
						(((v847.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v850 = (((v729 as u64)) as *const u32).read_unaligned();
						v851 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v850);
						(((v851.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v854 = (((v729 as u64)) as *const u32).read_unaligned();
						v855 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v854);
						(((v855.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v858 = (((v729 as u64)) as *const u32).read_unaligned();
						v859 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v858);
						v860 = (((v729 as u64)) as *const u32).read_unaligned();
						v861 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v147, v103, v860);
						v863 = (((v861.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i9370bba299e94a4e(cx, fp.wrapping_add(20480), v147, v859, v863);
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
						v874 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v873);
						(((v874.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v877 = (((v872 as u64)) as *const u32).read_unaligned();
						v878 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v877);
						(((v878.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v881 = (((v872 as u64)) as *const u32).read_unaligned();
						v882 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v881);
						(((v882.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v885 = (((v872 as u64)) as *const u32).read_unaligned();
						v886 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v885);
						(((v886.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v889 = (((v872 as u64)) as *const u32).read_unaligned();
						v890 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v889);
						(((v890.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v893 = (((v872 as u64)) as *const u32).read_unaligned();
						v894 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v893);
						(((v894.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v897 = (((v872 as u64)) as *const u32).read_unaligned();
						v898 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v897);
						(((v898.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v901 = (((v872 as u64)) as *const u32).read_unaligned();
						v902 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v901);
						(((v902.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v905 = (((v872 as u64)) as *const u32).read_unaligned();
						v906 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v905);
						(((v906.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v909 = (((v872 as u64)) as *const u32).read_unaligned();
						v910 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v909);
						(((v910.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v913 = (((v872 as u64)) as *const u32).read_unaligned();
						v914 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v913);
						(((v914.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v917 = (((v872 as u64)) as *const u32).read_unaligned();
						v918 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v917);
						(((v918.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v921 = (((v872 as u64)) as *const u32).read_unaligned();
						v922 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v921);
						(((v922.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v925 = (((v872 as u64)) as *const u32).read_unaligned();
						v926 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v925);
						(((v926.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v929 = (((v872 as u64)) as *const u32).read_unaligned();
						v930 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v929);
						(((v930.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v933 = (((v872 as u64)) as *const u32).read_unaligned();
						v934 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v933);
						(((v934.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v937 = (((v872 as u64)) as *const u32).read_unaligned();
						v938 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v937);
						(((v938.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v941 = (((v872 as u64)) as *const u32).read_unaligned();
						v942 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v941);
						(((v942.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v945 = (((v872 as u64)) as *const u32).read_unaligned();
						v946 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v945);
						(((v946.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v949 = (((v872 as u64)) as *const u32).read_unaligned();
						v950 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v949);
						(((v950.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v953 = (((v872 as u64)) as *const u32).read_unaligned();
						v954 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v953);
						(((v954.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v957 = (((v872 as u64)) as *const u32).read_unaligned();
						v958 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v957);
						(((v958.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v961 = (((v872 as u64)) as *const u32).read_unaligned();
						v962 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v961);
						(((v962.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v965 = (((v872 as u64)) as *const u32).read_unaligned();
						v966 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v965);
						(((v966.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v969 = (((v872 as u64)) as *const u32).read_unaligned();
						v970 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v969);
						(((v970.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v973 = (((v872 as u64)) as *const u32).read_unaligned();
						v974 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v973);
						(((v974.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v977 = (((v872 as u64)) as *const u32).read_unaligned();
						v978 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v977);
						(((v978.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v981 = (((v872 as u64)) as *const u32).read_unaligned();
						v982 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v981);
						(((v982.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v985 = (((v872 as u64)) as *const u32).read_unaligned();
						v986 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v985);
						(((v986.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v989 = (((v872 as u64)) as *const u32).read_unaligned();
						v990 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v989);
						(((v990.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v993 = (((v872 as u64)) as *const u32).read_unaligned();
						v994 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v993);
						(((v994.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v997 = (((v872 as u64)) as *const u32).read_unaligned();
						v998 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v997);
						(((v998.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1001 = (((v872 as u64)) as *const u32).read_unaligned();
						v1002 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1001);
						v1003 = (((v872 as u64)) as *const u32).read_unaligned();
						v1004 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v147, v103, v1003);
						v1006 = (((v1004.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i9370bba299e94a4e(cx, fp.wrapping_add(20480), v147, v1002, v1006);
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
						v1017 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1016);
						(((v1017.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1020 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1021 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1020);
						(((v1021.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1024 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1025 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1024);
						(((v1025.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1028 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1029 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1028);
						(((v1029.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1032 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1033 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1032);
						(((v1033.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1036 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1037 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1036);
						(((v1037.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1040 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1041 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1040);
						(((v1041.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1044 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1045 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1044);
						(((v1045.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1048 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1049 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1048);
						(((v1049.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1052 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1053 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1052);
						(((v1053.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1056 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1057 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1056);
						(((v1057.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1060 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1061 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1060);
						(((v1061.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1064 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1065 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1064);
						(((v1065.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1068 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1069 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1068);
						(((v1069.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1072 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1073 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1072);
						(((v1073.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1076 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1077 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1076);
						(((v1077.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1080 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1081 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1080);
						(((v1081.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1084 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1085 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1084);
						(((v1085.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1088 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1089 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1088);
						(((v1089.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1092 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1093 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1092);
						(((v1093.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1096 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1097 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1096);
						(((v1097.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1100 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1101 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1100);
						(((v1101.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1104 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1105 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1104);
						(((v1105.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1108 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1109 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1108);
						(((v1109.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1112 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1113 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1112);
						(((v1113.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1116 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1117 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1116);
						(((v1117.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1120 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1121 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1120);
						(((v1121.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1124 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1125 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1124);
						(((v1125.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1128 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1129 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1128);
						(((v1129.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1132 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1133 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1132);
						(((v1133.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1136 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1137 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1136);
						(((v1137.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1140 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1141 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1140);
						(((v1141.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1144 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1145 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1144);
						v1146 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1147 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v147, v103, v1146);
						v1149 = (((v1147.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i9370bba299e94a4e(cx, fp.wrapping_add(20480), v147, v1145, v1149);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v1153 = (((v150 as u64)) as *const u32).read_unaligned();
				if ((((v1153.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1158 = v112.wrapping_add(44u64);
					v1159 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1160 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1159);
					(((v1160.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1163 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1164 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1163);
					(((v1164.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1167 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1168 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1167);
					(((v1168.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1171 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1172 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1171);
					(((v1172.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1175 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1176 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1175);
					(((v1176.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1179 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1180 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1179);
					(((v1180.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1183 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1184 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1183);
					(((v1184.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1187 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1188 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1187);
					(((v1188.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1191 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1192 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1191);
					(((v1192.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1195 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1196 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1195);
					(((v1196.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1199 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1200 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1199);
					(((v1200.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1203 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1204 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1203);
					(((v1204.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1207 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1208 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1207);
					(((v1208.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1211 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1212 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1211);
					(((v1212.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1215 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1216 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1215);
					(((v1216.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1219 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1220 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1219);
					(((v1220.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1223 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1224 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1223);
					(((v1224.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1227 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1228 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1227);
					(((v1228.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1231 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1232 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1231);
					(((v1232.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1235 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1236 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1235);
					(((v1236.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1239 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1240 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1239);
					(((v1240.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1243 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1244 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1243);
					(((v1244.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1247 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1248 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1247);
					(((v1248.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1251 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1252 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1251);
					(((v1252.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1255 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1256 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1255);
					(((v1256.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1259 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1260 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1259);
					(((v1260.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1263 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1264 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1263);
					(((v1264.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1267 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1268 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1267);
					(((v1268.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1271 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1272 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1271);
					(((v1272.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1275 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1276 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1275);
					(((v1276.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1279 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1280 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1279);
					(((v1280.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1283 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1284 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1283);
					(((v1284.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1287 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1288 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v147, v96, v1287);
					v1289 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1290 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v147, v103, v1289);
					v1292 = (((v1290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9370bba299e94a4e(cx, fp.wrapping_add(20480), v147, v1288, v1292);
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

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ab085c47c51245b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i7bc32eeab165f8c6(cx, fp.wrapping_add(3072), v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ade4f615a3f7d28(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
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

/// `docs_of_docs_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ae175b8aa131984(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b22794d8d6307c0(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	id96310a38d985e59(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b251a2d04bdf628(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v83: u64;
	let mut v34: u64;
	let mut v82: u64;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: bool;
	let mut v61: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v84: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	'b3: {
		v1 = k;
		v18 = i124a139328cf806b(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = i468e3b105240b239(cx, fp.wrapping_add(18944), v1, a0, a3, a4);
			v22 = fla((fp as u64).wrapping_add(15616), 80);
			i0fb6a01d49108bcc(cx, fp.wrapping_add(18944), v1, a0, v21);
			v24 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v1, 80);
			v26 = i2d34457fe18b1ecb(cx, fp.wrapping_add(18944), v1, v22, splat(a4 as u32), splat(v18 as u32));
			v29 = v26;
			break 'b3;
		} else {
			v31 = 0u32;
			'l4: loop {
				'b9: {
					v32 = fla((fp as u64).wrapping_add(7168), 4);
					v83 = (fp as u64).wrapping_add(7168);
					v34 = ((v31 as u64)).wrapping_mul(8u64);
					v82 = v34.wrapping_shl(5u64 as u32);
					v35 = add64(v32, splat64(v82 as u64));
					v36 = 11u32.wrapping_add(v31);
					v37 = i468e3b105240b239(cx, fp.wrapping_add(18944), v1, a0, a3, a4);
					v38 = fla((fp as u64).wrapping_add(15616), 80);
					i0fb6a01d49108bcc(cx, fp.wrapping_add(18944), v1, a0, v37);
					v40 = fla((fp as u64).wrapping_add(27648), 80);
					cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v1, 80);
					v42 = i2d34457fe18b1ecb(cx, fp.wrapping_add(18944), v1, v38, splat(a4 as u32), splat(v36 as u32));
					{ let v: R<2> = v42; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v44 = any(&v1);
					if v44 {
						v61 = v31.wrapping_add(1u32);
						if v44 {
							if ((v61 < 4u32)) {
								v31 = v61;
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
				v53 = fla((fp as u64).wrapping_add(8192), 4);
				v84 = (fp as u64).wrapping_add(8192);
				v54 = i13ba3c06828fbcae(cx, fp.wrapping_add(9216), v1, a0, v52, v83, v84);
				v56 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v57 = and_r(v1, v56);
				v58 = bic_r(v1, v57);
				v59 = any(&v58);
				if v59 {
					v69 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(16 * r))));
					v70 = ib79f82d60b64de57(cx, fp.wrapping_add(9216), v58, a0, v69);
					v71 = fla((fp as u64).wrapping_add(8320), 4);
					v72 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(16 * r))));
					v76 = lda_u32_o(add64(v70, cat_w(add_r(v72, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v58);
					v78 = bsl_w(v58, cat_w(v76, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v29 = v78;
					break 'b3;
				} else {
					v29 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `text_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b5b0cadcb1b46e0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: i32;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = if1a4e5389fb5b75e(cx, fp.wrapping_add(1024), v21, a0, v24, add64(a0, splat64(28u64 as u64)));
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bd03e6dc8484bd4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14080);
		iebc0905816ff92cb(cx, fp.wrapping_add(32256), v3, a0, a1, a2, true);
		v15 = (fp as u64).wrapping_add(51712);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ifb8ac3a607b61b54(cx, fp.wrapping_add(32256), v3, a0, v22);
		v24 = (fp as u64).wrapping_add(22784);
		ib6f89b729b1e0310(cx, fp.wrapping_add(32256), v3, v23, v19);
		v26 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ifb8ac3a607b61b54(cx, fp.wrapping_add(32256), v3, a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = ifb8ac3a607b61b54(cx, fp.wrapping_add(32256), v3, a0, v32);
		v34 = (fp as u64).wrapping_add(32256);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28416);
		i1d79a193ccc6d78c(cx, fp.wrapping_add(32256), v3, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(57856);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v54 = v46.wrapping_mul(v44);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c23f0793024a667(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i349d95a39678c53a(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_held_before`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c8d3bc3cd31c003(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = i2926715df07c514d(cx, fp.wrapping_add(9728), v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c9b21d3b0b41e75(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i33ad5e6031bb01d7(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cb16c497be59a5a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i7896aaca1c2df671(cx, fp.wrapping_add(1536), v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cb7d2bd2cf2efef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cf1883b791cd83f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i068ab20d5c5d433d(cx, fp.wrapping_add(9728), v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `wv_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d224ff4cf197ee6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> R<1> {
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
		v25 = i4902b67cd647967e(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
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
						v57 = idf9cdea9673a6a46(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, splat(a8 as u32), splat(a9 as u32), splat(a10 as u32), sub_r(v40, splat(1u32 as u32)), a11, a12);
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

