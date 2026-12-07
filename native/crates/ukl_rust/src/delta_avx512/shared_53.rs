//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia081073c42c5bece(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v25: R<1>;
	let mut v56: R<1>;
	let mut v69: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: R<2>;
	let mut v97: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: u64;
	let mut v198: R<1>;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v195: u32;
	let mut v262: u64;
	let mut v263: bool;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v213: bool;
	let mut v219: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v216: R<1>;
	let mut v220: R<2>;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: bool;
	let mut v275: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v282: u64;
	let mut v283: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v291: bool;
	let mut v250: u32;
	let mut v293: R<1>;
	let mut v294: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v298: u32;
	let mut v300: u32;
	let mut v306: u32;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v799: R<1>;
	let mut v800: u32;
	let mut v801: R<2>;
	let mut v804: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v323: bool;
	let mut v802: bool;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v325: R<1>;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v364: R<1>;
	let mut v819: R<1>;
	let mut v343: u32;
	let mut v338: u32;
	let mut v340: R<1>;
	let mut v353: u32;
	let mut v354: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v810: R<1>;
	let mut v811: u32;
	let mut v812: R<1>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v980: R<1>;
	let mut v355: u32;
	let mut v361: u32;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v427: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v873: u32;
	let mut v874: u64;
	let mut v875: u32;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v883: R<2>;
	let mut v975: u32;
	let mut v976: R<1>;
	let mut v402: R<1>;
	let mut v432: bool;
	let mut v428: R<1>;
	let mut v833: u32;
	let mut v840: u32;
	let mut v843: R<1>;
	let mut v846: R<1>;
	let mut v884: bool;
	let mut v977: u32;
	let mut v381: u32;
	let mut v387: u32;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: bool;
	let mut v886: u32;
	let mut v887: R<1>;
	let mut v888: R<2>;
	let mut v965: u32;
	let mut v987: bool;
	let mut v1004: R<1>;
	let mut v1071: u32;
	let mut v1072: R<2>;
	let mut v1074: R<2>;
	let mut v396: u32;
	let mut v397: u64;
	let mut v416: u32;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v440: u32;
	let mut v442: u32;
	let mut v443: u32;
	let mut v444: bool;
	let mut v851: u32;
	let mut v852: u32;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v991: u32;
	let mut v997: u64;
	let mut v1001: R<1>;
	let mut v1005: R<2>;
	let mut v1006: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: bool;
	let mut v412: u32;
	let mut v405: u64;
	let mut v406: u64;
	let mut v410: u32;
	let mut v419: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v900: u32;
	let mut v907: u32;
	let mut v910: R<1>;
	let mut v913: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<2>;
	let mut v1016: R<1>;
	let mut v1019: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1027: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v1044: R<1>;
	let mut v1093: R<1>;
	let mut v1351: u64;
	let mut v1352: u64;
	let mut v414: R<1>;
	let mut v458: R<1>;
	let mut v459: u32;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v861: u32;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1050: R<1>;
	let mut v1052: R<2>;
	let mut v1056: R<1>;
	let mut v1078: u32;
	let mut v1079: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: bool;
	let mut v462: u32;
	let mut v464: u32;
	let mut v469: u32;
	let mut v473: u32;
	let mut v474: bool;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v918: u32;
	let mut v919: u32;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v1059: u32;
	let mut v1080: R<2>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<2>;
	let mut v1086: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: bool;
	let mut v1172: u32;
	let mut v1173: u64;
	let mut v1174: u32;
	let mut v1175: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1182: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v1106: R<2>;
	let mut v1107: R<1>;
	let mut v1108: R<2>;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<1>;
	let mut v1115: R<1>;
	let mut v1118: R<1>;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v934: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v944: R<1>;
	let mut v945: R<2>;
	let mut v1119: u32;
	let mut v1184: u32;
	let mut v1185: R<1>;
	let mut v1186: R<2>;
	let mut v1343: u32;
	let mut v490: u32;
	let mut v566: u32;
	let mut v592: u64;
	let mut v593: bool;
	let mut v947: u32;
	let mut v948: u32;
	let mut v950: R<1>;
	let mut v951: u32;
	let mut v954: R<2>;
	let mut v1125: bool;
	let mut v1187: R<2>;
	let mut v1188: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: bool;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v509: bool;
	let mut v597: R<1>;
	let mut v957: u32;
	let mut v1129: R<1>;
	let mut v1132: R<1>;
	let mut v1122: u32;
	let mut v1199: R<2>;
	let mut v1200: R<1>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: bool;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1210: R<2>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v513: bool;
	let mut v600: u32;
	let mut v601: u64;
	let mut v604: R<1>;
	let mut v605: u32;
	let mut v1134: R<1>;
	let mut v1136: u32;
	let mut v1143: u32;
	let mut v1144: u32;
	let mut v1148: u32;
	let mut v1149: bool;
	let mut v1215: R<2>;
	let mut v1216: R<1>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1220: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<1>;
	let mut v1225: R<1>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1213: bool;
	let mut v558: u32;
	let mut v521: u32;
	let mut v522: u64;
	let mut v524: u32;
	let mut v606: bool;
	let mut v1160: u32;
	let mut v1154: u32;
	let mut v1226: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: bool;
	let mut v1252: u32;
	let mut v1256: R<1>;
	let mut v1257: R<2>;
	let mut v529: u32;
	let mut v532: u32;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v1155: u32;
	let mut v1156: u32;
	let mut v1157: u32;
	let mut v1158: R<1>;
	let mut v1232: R<1>;
	let mut v1233: R<2>;
	let mut v1234: R<1>;
	let mut v1237: R<1>;
	let mut v1239: R<2>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1246: R<1>;
	let mut v1249: R<2>;
	let mut v1259: R<1>;
	let mut v1261: u32;
	let mut v1268: u32;
	let mut v1269: u32;
	let mut v1273: u32;
	let mut v1274: bool;
	let mut v1277: u32;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v1282: u32;
	let mut v1335: u32;
	let mut v536: bool;
	let mut v629: u32;
	let mut v1283: u32;
	let mut v1284: u32;
	let mut v1285: u32;
	let mut v1288: u32;
	let mut v1294: u64;
	let mut v1298: R<1>;
	let mut v1299: R<1>;
	let mut v1301: R<1>;
	let mut v1304: R<2>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v632: R<1>;
	let mut v633: u32;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v1307: u32;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v544: R<1>;
	let mut v636: u32;
	let mut v638: u32;
	let mut v643: u32;
	let mut v647: u32;
	let mut v648: bool;
	let mut v1312: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v658: R<1>;
	let mut v659: u32;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v1317: u32;
	let mut v1323: u64;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v1330: R<1>;
	let mut v1332: R<2>;
	let mut v662: u32;
	let mut v786: u32;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v681: bool;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v685: bool;
	let mut v778: u32;
	let mut v687: u32;
	let mut v688: u32;
	let mut v690: R<1>;
	let mut v695: u32;
	let mut v696: u64;
	let mut v698: u32;
	let mut v703: u32;
	let mut v706: u32;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v717: R<1>;
	let mut v719: R<2>;
	let mut v722: R<1>;
	let mut v726: R<1>;
	let mut v730: R<1>;
	let mut v732: R<2>;
	let mut v749: R<1>;
	let mut v750: u32;
	let mut v751: bool;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v766: u32;
	let mut v767: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v756: R<1>;
	let mut v758: R<1>;
	let mut v775: u32;
	v25 = k;
	v56 = R([vdupq_n_u32(0); 1]);
	v69 = 0u32;
	v88 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3 as u64)) as *const u32).read_unaligned();
	v92 = (fp as u64).wrapping_add(7936);
	v93 = (fp as u64).wrapping_add(49664);
	i9698089b3dd3cd53(cx, fp.wrapping_add(32768), v25, v92.wrapping_sub(v93));
	v96 = fla((fp as u64).wrapping_add(7936), 176);
	v97 = (l64(v96)[first(&v25) & 15] as u64);
	core::ptr::copy((v97 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	v99 = iaa5f307f01ec3341(cx, fp.wrapping_add(32768), v25, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v103 = id1ba8af78dbc54b1(cx, fp.wrapping_add(32768), v25, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v88) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v90) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v119 = v118.wrapping_add(360u64);
			v120 = (((v119 as u64)) as *const u32).read_unaligned();
			v121 = (v120 != 0u32);
			if v121 {
				v128 = v121;
				break 'b5;
			} else {
				v125 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v126 = (v125 != 0u32);
				v128 = v126;
				break 'b5;
			}
		}
		if v128 {
			return ;
		} else {
			v133 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(16u32) as u32), a28);
			v138 = (((v117.wrapping_add((((0u32.wrapping_add(v91) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v140 = cge_r(v133, splat(v138 as u32));
			v141 = and_r(v25, v140);
			v142 = bic_r(v25, v141);
			v143 = any(&v142);
			if v143 {
				v146 = cne_r(v133, splat(0u32 as u32));
				v147 = and_r(v142, v146);
				v148 = orr_r(v141, v147);
				v149 = bic_r(v142, v148);
				v150 = any(&v149);
				if v150 {
					'b16: {
						v154 = (((v107.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v155 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v154);
						v157 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v158 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v157);
						v160 = (((v107.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v161 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v160);
						v163 = (((v107.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v164 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v163);
						v166 = (((v107.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v167 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v166);
						v169 = (((v107.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v170 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v169);
						v171 = (((v110 as u64)) as *const u32).read_unaligned();
						v173 = (((v110.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v175 = (((v110.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v177 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v178 = v107.wrapping_add(56u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v179);
						v181 = v107.wrapping_add(60u64);
						v182 = (((v181 as u64)) as *const u32).read_unaligned();
						v183 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v182);
						v185 = (((v107.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v186 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v185);
						v187 = (fp as u64).wrapping_add(22784);
						v188 = (fp as u64).wrapping_add(36352);
						ibad9249afcfc8cc0(cx, fp.wrapping_add(32768), v149, v107, v180, v183, 5u32, v173, 2u32, v186, v187.wrapping_sub(v188));
						if v150 {
							if ((0u32 < v177)) {
								(v193, v194) = (0u32, splat(0u32 as u32));
								'l17: loop {
									'b25: {
										v195 = i795a44bcf06fb38c(cx, fp.wrapping_add(32768), v149, v155, v164, v167, v193, v171, v173);
										if ((v195 != 4294967295u32)) {
											v213 = i616a8e30c11d728b(cx, fp.wrapping_add(32768), v149, v155, v164, v167, v193, v171);
											if v213 {
												v216 = add_r(v194, splat(1u32 as u32));
												v219 = v216;
												break 'b25;
											} else {
												v219 = v194;
												break 'b25;
											}
										} else {
											v219 = v194;
											break 'b25;
										}
									}
									'b32: {
										v220 = fla((fp as u64).wrapping_add(26880), 24);
										v221 = (l64(v220)[first(&v149) & 15] as u64);
										v222 = ic0f6d0d8f002732a(cx, fp.wrapping_add(32768), v149, v92, v155, v158, v161, v164, v187, v167, v170, v193, v171, v173, v221);
										v223 = (v222 != 4294967295u32);
										if v223 {
											v225 = fla((fp as u64).wrapping_add(26884), 24);
											v226 = ld_u32(((fp as u64).wrapping_add(26884)) as *const u8, iota(0), 24);
											v227 = (((fp as u64).wrapping_add(26884).wrapping_add(first(&v149) as u64 * 24)) as *const u32).read_unaligned();
											v228 = fla((fp as u64).wrapping_add(33792), 1);
											v229 = fla((fp as u64).wrapping_add(34560), 8);
											v230 = fla((fp as u64).wrapping_add(34048), 1);
											v231 = fla((fp as u64).wrapping_add(34816), 8);
											v232 = fla((fp as u64).wrapping_add(34304), 1);
											v233 = (l64(v228)[first(&v149) & 15] as u64);
											v234 = (l64(v229)[first(&v149) & 15] as u64);
											v235 = (l64(v230)[first(&v149) & 15] as u64);
											v236 = (l64(v231)[first(&v149) & 15] as u64);
											v237 = (l64(v232)[first(&v149) & 15] as u64);
											v238 = i8b079109e1c547f1(cx, fp.wrapping_add(35840), v149, v170, v222, v227, v175, v233, v234, v235, v236, v237);
											v239 = cne_r(ld_u8(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
											v240 = ((((fp as u64).wrapping_add(34304).wrapping_add(first(&v149) as u64 * 1)) as *const u8).read_unaligned() != 0);
											v241 = bsl_r(v149, splat(if v240 { u32::MAX } else { 0 }), splat(if v223 { u32::MAX } else { 0 }));
											v244 = v241;
											break 'b32;
										} else {
											v244 = splat(if v223 { u32::MAX } else { 0 });
											break 'b32;
										}
									}
									v245 = v244;
									v246 = and_r(v149, v245);
									v248 = bsl_r(v246, add_r(v219, splat(1u32 as u32)), v219);
									if v150 {
										v250 = v193.wrapping_add(1u32);
										if v150 {
											if ((v250 < v177)) {
												(v193, v194) = (v250, v248);
												continue 'l17;
											} else {
												v198 = v248;
												break 'b16;
											}
										} else {
											v198 = v248;
											break 'b16;
										}
									} else {
										v198 = v248;
										break 'b16;
									}
								}
							} else {
								v198 = splat(0u32 as u32);
								break 'b16;
							}
						} else {
							v198 = splat(0u32 as u32);
							break 'b16;
						}
					}
					'b22: {
						v199 = (((v178 as u64)) as *const u32).read_unaligned();
						v200 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v149, v92, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = cgt_r(v198, splat(0u32 as u32));
						v204 = v203;
						v205 = and_r(v149, v204);
						v206 = any(&v205);
						if v206 {
							v262 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v202 as u32), v198))), R([vdupq_n_u32(0); 1])))[first(&v205) & 15] as u64);
							v263 = i5f240ef7425503f3(cx, fp.wrapping_add(32768), v205, v118, 14u32, v262);
							v265 = bsl_r(v205, splat(if ((!v263)) { u32::MAX } else { 0 }), v203);
							v268 = v265;
							break 'b22;
						} else {
							v268 = v203;
							break 'b22;
						}
					}
					v269 = v268;
					v270 = and_r(v149, v269);
					v271 = orr_r(v148, v270);
					v272 = bic_r(v149, v271);
					v273 = any(&v272);
					if v273 {
						'b35: {
							v275 = (((v178 as u64)) as *const u32).read_unaligned();
							v276 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v272, v92, v275);
							v278 = (((v276.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							if ((v278 != 0u32)) {
								v282 = v276.wrapping_add(360u64);
								v283 = (((v282 as u64)) as *const u32).read_unaligned();
								if ((v283 == 0u32)) {
									'b45: {
										if v273 {
											(v293, v294, v295, v296) = (v272, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l44: loop {
												'b56: {
													v298 = v173.wrapping_mul(8u32).wrapping_add(v294);
													v300 = (((base_on(&v293, (v164.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v306 = (((base_on(&v293, (v164.wrapping_add(((v300.wrapping_add(128u32.wrapping_mul(v298)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													if ((!((v306 != 0u32)))) {
														(v317, v318) = (v295, v296);
														break 'b56;
													} else {
														v323 = any(&v293);
														if v323 {
															v325 = bsl_r(v293, splat(if true { u32::MAX } else { 0 }), v295);
															v330 = (((v107.wrapping_add((((5u32.wrapping_add(v294) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v331 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v293, v92, v330);
															v333 = (((v331.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
															if ((v333 == 810440018u32)) {
																v338 = (((v331.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																v340 = bsl_r(v293, add_r(v296, splat(v338 as u32)), v296);
																(v317, v318) = (v325, v340);
																break 'b56;
															} else {
																(v317, v318) = (v325, v296);
																break 'b56;
															}
														} else {
															(v317, v318) = (v295, v296);
															break 'b56;
														}
													}
												}
												v319 = bic_r(v293, v271);
												v320 = any(&v319);
												if v320 {
													v343 = v294.wrapping_add(1u32);
													if v320 {
														if ((v343 < 8u32)) {
															(v293, v294, v295, v296) = (v319, v343, v317, v318);
															continue 'l44;
														} else {
															(v310, v311) = (v318, v317);
															break 'b45;
														}
													} else {
														(v310, v311) = (v318, v317);
														break 'b45;
													}
												} else {
													(v310, v311) = (v318, v317);
													break 'b45;
												}
											}
										} else {
											(v310, v311) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b45;
										}
									}
									v312 = bic_r(v272, v271);
									v313 = any(&v312);
									if v313 {
										'b71: {
											if v313 {
												v369 = v164.wrapping_add(320u64);
												v370 = (((v369 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v370)) {
													(v353, v354) = (0u32, v310);
													'l79: loop {
														'b104: {
															v355 = 8u32.wrapping_mul(v353);
															v361 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v355.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															if ((v361 != 4294967295u32)) {
																if ((v361.checked_div(8u32).unwrap_or(0) == v173)) {
																	v381 = (((v164.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																	v387 = (((v164.wrapping_add(((v381.wrapping_add(128u32.wrapping_mul(v361)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v387 != 0u32)) {
																		'b150: {
																			v396 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v355.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v397 = (fp as u64).wrapping_add(32768);
																			core::ptr::copy((v92 as u64) as *const u8, (v397 as u64) as *mut u8, 176);
																			if ((v396 == 4294967295u32)) {
																				v412 = 0u32;
																				break 'b150;
																			} else {
																				v405 = (fp as u64).wrapping_add(38656);
																				v406 = (fp as u64).wrapping_add(50688);
																				icdb6baaa31da4b6c(cx, fp.wrapping_add(41984), v312, v397, v396, v405.wrapping_sub(v406));
																				v410 = (((v405.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v412 = v410;
																				break 'b150;
																			}
																		}
																		v414 = bsl_r(v312, add_r(v354, splat(v412 as u32)), v354);
																		v402 = v414;
																		break 'b104;
																	} else {
																		v402 = v354;
																		break 'b104;
																	}
																} else {
																	v402 = v354;
																	break 'b104;
																}
															} else {
																v402 = v354;
																break 'b104;
															}
														}
														if v313 {
															v416 = v353.wrapping_add(1u32);
															if v313 {
																v419 = (((v369 as u64)) as *const u32).read_unaligned();
																if ((v416 < v419)) {
																	(v353, v354) = (v416, v402);
																	continue 'l79;
																} else {
																	v364 = v402;
																	break 'b71;
																}
															} else {
																v364 = v402;
																break 'b71;
															}
														} else {
															v364 = v402;
															break 'b71;
														}
													}
												} else {
													v364 = v310;
													break 'b71;
												}
											} else {
												v364 = v310;
												break 'b71;
											}
										}
										'b93: {
											v365 = v311;
											v366 = and_r(v312, v365);
											v367 = any(&v366);
											if v367 {
												(v430, v431) = (v366, splat(16u32 as u32));
												'l92: loop {
													'b122: {
														v432 = any(&v430);
														if v432 {
															v448 = clt_r(v431, mul_r(splat(2u32 as u32), v364));
															v449 = and_r(v430, v448);
															v450 = any(&v449);
															if v450 {
																v454 = bsl_r(v449, mul_r(v431, splat(2u32 as u32)), v431);
																v455 = bic_r(v449, v271);
																(v430, v431) = (v455, v454);
																continue 'l92;
															} else {
																break 'b122;
															}
														} else {
															break 'b122;
														}
													}
													'b155: {
														v434 = bic_r(v366, v271);
														v436 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v431));
														v437 = add_r(v436, splat(4u32 as u32));
														v438 = add_r(v437, splat(160u32 as u32));
														v440 = (((base_on(&v434, (v155.wrapping_add(552u64) as u64)) as u64)) as *const u32).read_unaligned();
														v442 = (((base_on(&v434, (v155.wrapping_add(560u64) as u64)) as u64)) as *const u32).read_unaligned();
														v443 = v440.wrapping_add(v442);
														v444 = any(&v434);
														if v444 {
															if ((0u32 < v443)) {
																(v458, v459, v460, v461) = (v434, 0u32, splat(0u32 as u32), v438);
																'l165: loop {
																	'b193: {
																		v462 = i3205a95d7a7f3750(cx, fp.wrapping_add(32768), v458, v155, v459);
																		v464 = (((base_on(&v458, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
																		v469 = (((base_on(&v458, (v155.wrapping_add(((v464.wrapping_add(4u32.wrapping_mul(v462)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v473 = (((base_on(&v458, (v155.wrapping_add(((v469.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v474 = any(&v458);
																		if v474 {
																			if ((1u32 < v473)) {
																				(v486, v487, v488, v489) = (v458, 1u32, v460, v461);
																				'l204: loop {
																					'b232: {
																						v490 = i0b65e27b818a9121(cx, fp.wrapping_add(32768), v486, v155, v164, v173, v459, v487);
																						if ((v490 == 0u32)) {
																							(v503, v504) = (v488, v489);
																							break 'b232;
																						} else {
																							v509 = i5769bf6f2593d533(cx, fp.wrapping_add(32768), v486, v155, v164, v173, v459, v487, v490);
																							if ((!v509)) {
																								(v503, v504) = (v488, v489);
																								break 'b232;
																							} else {
																								v513 = any(&v486);
																								if v513 {
																									'b277: {
																										v521 = (((v107.wrapping_add((((5u32.wrapping_add(((v490.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v522 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v486, v92, v521);
																										v524 = (((v522.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v524 == 810440018u32)) {
																											v529 = (((v522.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v532 = v529;
																											break 'b277;
																										} else {
																											v532 = 0u32;
																											break 'b277;
																										}
																									}
																									(v534, v535) = (v486, splat(16u32 as u32));
																									'l288: loop {
																										'b309: {
																											v536 = any(&v534);
																											if v536 {
																												v548 = clt_r(v535, splat(2u32.wrapping_mul(v532) as u32));
																												v549 = and_r(v534, v548);
																												v550 = any(&v549);
																												if v550 {
																													v554 = bsl_r(v549, mul_r(v535, splat(2u32 as u32)), v535);
																													v555 = bic_r(v549, v271);
																													(v534, v535) = (v555, v554);
																													continue 'l288;
																												} else {
																													break 'b309;
																												}
																											} else {
																												break 'b309;
																											}
																										}
																										v538 = bic_r(v486, v271);
																										v540 = bsl_r(v538, add_r(v488, splat(1u32 as u32)), v488);
																										v544 = bsl_r(v538, add_r(v489, mul_r(splat(4u32 as u32), add_r(v535, splat(v532 as u32)))), v489);
																										(v503, v504) = (v540, v544);
																										break 'b232;
																									}
																								} else {
																									(v503, v504) = (v488, v489);
																									break 'b232;
																								}
																							}
																						}
																					}
																					v505 = bic_r(v486, v271);
																					v506 = any(&v505);
																					if v506 {
																						v558 = v487.wrapping_add(1u32);
																						if v506 {
																							if ((v558 < v473)) {
																								(v486, v487, v488, v489) = (v505, v558, v503, v504);
																								continue 'l204;
																							} else {
																								(v493, v494) = (v503, v504);
																								break 'b193;
																							}
																						} else {
																							(v493, v494) = (v503, v504);
																							break 'b193;
																						}
																					} else {
																						(v493, v494) = (v503, v504);
																						break 'b193;
																					}
																				}
																			} else {
																				(v493, v494) = (v460, v461);
																				break 'b193;
																			}
																		} else {
																			(v493, v494) = (v460, v461);
																			break 'b193;
																		}
																	}
																	v495 = bic_r(v458, v271);
																	v496 = any(&v495);
																	if v496 {
																		v566 = v459.wrapping_add(1u32);
																		if v496 {
																			if ((v566 < v443)) {
																				(v458, v459, v460, v461) = (v495, v566, v493, v494);
																				continue 'l165;
																			} else {
																				(v476, v477) = (v493, v494);
																				break 'b155;
																			}
																		} else {
																			(v476, v477) = (v493, v494);
																			break 'b155;
																		}
																	} else {
																		(v476, v477) = (v493, v494);
																		break 'b155;
																	}
																}
															} else {
																(v476, v477) = (splat(0u32 as u32), v438);
																break 'b155;
															}
														} else {
															(v476, v477) = (splat(0u32 as u32), v438);
															break 'b155;
														}
													}
													v478 = bic_r(v434, v271);
													v479 = any(&v478);
													if v479 {
														'b194: {
															v575 = cgt_r(v476, splat(8u32 as u32));
															v576 = and_r(v478, v575);
															v577 = any(&v576);
															if v577 {
																{ let mut b = bits(&v576); if b != 0 { let a = [(v276.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																(((v119 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v584 = orr_r(v271, v576);
																v587 = v584;
																break 'b194;
															} else {
																v587 = v271;
																break 'b194;
															}
														}
														v588 = bic_r(v478, v587);
														v589 = any(&v588);
														if v589 {
															v592 = (l64(cat_w(v477, R([vdupq_n_u32(0); 1])))[first(&v588) & 15] as u64);
															v593 = i5f240ef7425503f3(cx, fp.wrapping_add(32768), v588, v118, 15u32, v592);
															if ((!v593)) {
																v597 = orr_r(v587, v588);
																v427 = v597;
																break 'b93;
															} else {
																if v589 {
																	v600 = (((v181 as u64)) as *const u32).read_unaligned();
																	v601 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v588, v92, v600);
																	(v604, v605) = (v588, 0u32);
																	'l251: loop {
																		'b280: {
																			v606 = any(&v604);
																			if v606 {
																				v615 = clt_r(splat(v605 as u32), v431);
																				v616 = and_r(v604, v615);
																				v617 = any(&v616);
																				if v617 {
																					(((v601.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v605)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v625 = bic_r(v616, v587);
																					v626 = any(&v625);
																					if v626 {
																						v629 = v605.wrapping_add(1u32);
																						(v604, v605) = (v625, v629);
																						continue 'l251;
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
																		'b302: {
																			(((v601.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v431)[last(&v588)] as u32));
																			stg_u32_o((0u64.wrapping_add((v601 as u64))) as *mut u8, v436, 1, v588, v476);
																			if v589 {
																				if ((0u32 < v443)) {
																					(v632, v633, v634, v635) = (v588, 0u32, splat(0u32 as u32), v438);
																					'l310: loop {
																						'b321: {
																							v636 = i3205a95d7a7f3750(cx, fp.wrapping_add(32768), v632, v155, v633);
																							v638 = (((base_on(&v632, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
																							v643 = (((base_on(&v632, (v155.wrapping_add(((v638.wrapping_add(4u32.wrapping_mul(v636)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																							v647 = (((base_on(&v632, (v155.wrapping_add(((v643.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																							v648 = any(&v632);
																							if v648 {
																								if ((1u32 < v647)) {
																									(v658, v659, v660, v661) = (v632, 1u32, v634, v635);
																									'l324: loop {
																										'b331: {
																											v662 = i0b65e27b818a9121(cx, fp.wrapping_add(32768), v658, v155, v164, v173, v633, v659);
																											if ((v662 == 0u32)) {
																												(v675, v676) = (v660, v661);
																												break 'b331;
																											} else {
																												v681 = i5769bf6f2593d533(cx, fp.wrapping_add(32768), v658, v155, v164, v173, v633, v659, v662);
																												if ((!v681)) {
																													(v675, v676) = (v660, v661);
																													break 'b331;
																												} else {
																													v685 = any(&v658);
																													if v685 {
																														'b346: {
																															v687 = v662.wrapping_sub(1u32);
																															v688 = (v687 & 255u32);
																															v690 = add_r(v437, mul_r(splat(20u32 as u32), v660));
																															v695 = (((v107.wrapping_add((((5u32.wrapping_add(v688) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v696 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v658, v92, v695);
																															v698 = (((v696.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															if ((v698 == 810440018u32)) {
																																v703 = (((v696.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v706 = v703;
																																break 'b346;
																															} else {
																																v706 = 0u32;
																																break 'b346;
																															}
																														}
																														(v708, v709) = (v658, splat(16u32 as u32));
																														'l347: loop {
																															'b352: {
																																v710 = any(&v708);
																																if v710 {
																																	v739 = clt_r(v709, splat(2u32.wrapping_mul(v706) as u32));
																																	v740 = and_r(v708, v739);
																																	v741 = any(&v740);
																																	if v741 {
																																		v745 = bsl_r(v740, mul_r(v709, splat(2u32 as u32)), v709);
																																		v746 = bic_r(v740, v587);
																																		(v708, v709) = (v746, v745);
																																		continue 'l347;
																																	} else {
																																		break 'b352;
																																	}
																																} else {
																																	break 'b352;
																																}
																															}
																															v712 = bic_r(v658, v587);
																															v713 = add_r(v690, splat(0u32 as u32));
																															{ let i = words1(v713); stj_u32(v712, splat(v688 as u32), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v717 = add_r(v690, splat(4u32 as u32));
																															v719 = add64(splat64(v601 as u64), cat_w(v717, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v717); stj_u32(v712, splat(v687.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v722 = add_r(v690, splat(8u32 as u32));
																															{ let i = words1(v722); stj_u32(v712, v709, |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v726 = add_r(v690, splat(12u32 as u32));
																															{ let i = words1(v726); stj_u32(v712, v661, |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v730 = add_r(v690, splat(16u32 as u32));
																															v732 = add64(splat64(v601 as u64), cat_w(v730, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v730); stj_u32(v712, add_r(v661, mul_r(splat(4u32 as u32), v709)), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v749, v750) = (v712, 0u32);
																															'l353: loop {
																																'b358: {
																																	v751 = any(&v749);
																																	if v751 {
																																		v761 = clt_r(splat(v750 as u32), v709);
																																		v762 = and_r(v749, v761);
																																		v763 = any(&v762);
																																		if v763 {
																																			v766 = 4u32.wrapping_mul(v750);
																																			v767 = add_r(v661, splat(v766 as u32));
																																			{ let i = words1(v767); stj_u32(v762, splat(0u32 as u32), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v771 = bic_r(v762, v587);
																																			v772 = any(&v771);
																																			if v772 {
																																				v775 = v750.wrapping_add(1u32);
																																				(v749, v750) = (v771, v775);
																																				continue 'l353;
																																			} else {
																																				break 'b358;
																																			}
																																		} else {
																																			break 'b358;
																																		}
																																	} else {
																																		break 'b358;
																																	}
																																}
																																v756 = bsl_r(v712, add_r(v661, mul_r(splat(4u32 as u32), add_r(v709, splat(v706 as u32)))), v661);
																																v758 = bsl_r(v712, add_r(v660, splat(1u32 as u32)), v660);
																																(v675, v676) = (v758, v756);
																																break 'b331;
																															}
																														}
																													} else {
																														(v675, v676) = (v660, v661);
																														break 'b331;
																													}
																												}
																											}
																										}
																										v677 = bic_r(v658, v587);
																										v678 = any(&v677);
																										if v678 {
																											v778 = v659.wrapping_add(1u32);
																											if v678 {
																												if ((v778 < v647)) {
																													(v658, v659, v660, v661) = (v677, v778, v675, v676);
																													continue 'l324;
																												} else {
																													(v665, v666) = (v675, v676);
																													break 'b321;
																												}
																											} else {
																												(v665, v666) = (v675, v676);
																												break 'b321;
																											}
																										} else {
																											(v665, v666) = (v675, v676);
																											break 'b321;
																										}
																									}
																								} else {
																									(v665, v666) = (v634, v635);
																									break 'b321;
																								}
																							} else {
																								(v665, v666) = (v634, v635);
																								break 'b321;
																							}
																						}
																						v667 = bic_r(v632, v587);
																						v668 = any(&v667);
																						if v668 {
																							v786 = v633.wrapping_add(1u32);
																							if v668 {
																								if ((v786 < v443)) {
																									(v632, v633, v634, v635) = (v667, v786, v665, v666);
																									continue 'l310;
																								} else {
																									break 'b302;
																								}
																							} else {
																								break 'b302;
																							}
																						} else {
																							break 'b302;
																						}
																					}
																				} else {
																					break 'b302;
																				}
																			} else {
																				break 'b302;
																			}
																		}
																		v650 = bic_r(v588, v587);
																		v651 = any(&v650);
																		if v651 {
																			(((v282 as u64)) as *mut u32).write_unaligned((words1(v431)[last(&v650)] as u32));
																			v427 = v587;
																			break 'b93;
																		} else {
																			v427 = v587;
																			break 'b93;
																		}
																	}
																} else {
																	v427 = v587;
																	break 'b93;
																}
															}
														} else {
															v427 = v587;
															break 'b93;
														}
													} else {
														v427 = v271;
														break 'b93;
													}
												}
											} else {
												v427 = v271;
												break 'b93;
											}
										}
										v428 = bic_r(v312, v427);
										(v289, v290) = (v428, v427);
										break 'b35;
									} else {
										(v289, v290) = (v312, v271);
										break 'b35;
									}
								} else {
									(v289, v290) = (v272, v271);
									break 'b35;
								}
							} else {
								(v289, v290) = (v272, v271);
								break 'b35;
							}
						}
						v291 = any(&v289);
						if v291 {
							'b55: {
								if v291 {
									(v799, v800, v801) = (v289, 0u32, splat64(0u64 as u64));
									'l54: loop {
										'b74: {
											v802 = any(&v799);
											if v802 {
												if ((0u32 < v177)) {
													(v810, v811, v812) = (v799, 0u32, splat(0u32 as u32));
													'l82: loop {
														'b107: {
															v813 = ifb7ae3e9d69f5f02(cx, fp.wrapping_add(32768), v810, v92, v155, v158, v161, v164, v187, v167, v170, v811, v171, v173);
															v814 = cne_r(v813, splat(4294967295u32 as u32));
															v815 = v814;
															v816 = and_r(v810, v815);
															v817 = any(&v816);
															if v817 {
																v833 = i0d002e70103d940f(cx, fp.wrapping_add(34816), v816, v155, v164, v167, v811, v171);
																v840 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v833).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v843 = bsl_r(v816, splat(if ((v840.checked_rem(8u32).unwrap_or(0) == v800)) { u32::MAX } else { 0 }), v814);
																v846 = v843;
																break 'b107;
															} else {
																v846 = v814;
																break 'b107;
															}
														}
														'b139: {
															v847 = v846;
															v848 = and_r(v810, v847);
															v849 = any(&v848);
															if v849 {
																v851 = (words1(v813)[first(&v848) & 15] as u32);
																v852 = i4aa08574dad442eb(cx, fp.wrapping_add(32768), v848, v170, v851);
																v854 = bsl_r(v848, add_r(v812, splat(v852 as u32)), v812);
																v857 = v854;
																break 'b139;
															} else {
																v857 = v812;
																break 'b139;
															}
														}
														v858 = bic_r(v810, v290);
														v859 = any(&v858);
														if v859 {
															v861 = v811.wrapping_add(1u32);
															if v859 {
																if ((v861 < v177)) {
																	(v810, v811, v812) = (v858, v861, v857);
																	continue 'l82;
																} else {
																	v819 = v857;
																	break 'b74;
																}
															} else {
																v819 = v857;
																break 'b74;
															}
														} else {
															v819 = v857;
															break 'b74;
														}
													}
												} else {
													v819 = splat(0u32 as u32);
													break 'b74;
												}
											} else {
												v819 = splat(0u32 as u32);
												break 'b74;
											}
										}
										'b98: {
											v820 = bic_r(v799, v290);
											v822 = ceq_r(v819, splat(0u32 as u32));
											v823 = and_r(v820, v822);
											v824 = bic_r(v820, v823);
											v825 = bic_r(v824, v290);
											v826 = any(&v825);
											if v826 {
												v873 = (((v107.wrapping_add((((5u32.wrapping_add(v800) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v874 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v825, v92, v873);
												v875 = (words1(v819)[first(&v825) & 15] as u32);
												v876 = i097d2297fb74646d(cx, fp.wrapping_add(32768), v825, v874, v875);
												v878 = ceq_r(v876, splat(4294967295u32 as u32));
												v879 = bic_r(v825, v878);
												v880 = bsl_r(v879, v876, splat(268435455u32 as u32));
												if v826 {
													if ((0u32 < v177)) {
														(v886, v887, v888) = (0u32, v880, v801);
														'l125: loop {
															'b158: {
																v889 = ifb7ae3e9d69f5f02(cx, fp.wrapping_add(32768), v825, v92, v155, v158, v161, v164, v187, v167, v170, v886, v171, v173);
																v890 = ceq_r(v889, splat(4294967295u32 as u32));
																v891 = v890;
																v892 = bic_r(v825, v891);
																v893 = any(&v892);
																if v893 {
																	v900 = i0d002e70103d940f(cx, fp.wrapping_add(34816), v892, v155, v164, v167, v886, v171);
																	v907 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v900).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v910 = bsl_r(v892, splat(if ((v907.checked_rem(8u32).unwrap_or(0) != v800)) { u32::MAX } else { 0 }), v890);
																	v913 = v910;
																	break 'b158;
																} else {
																	v913 = v890;
																	break 'b158;
																}
															}
															'b183: {
																v914 = v913;
																v915 = bic_r(v825, v914);
																v916 = any(&v915);
																if v916 {
																	v918 = (words1(v889)[first(&v915) & 15] as u32);
																	v919 = i4aa08574dad442eb(cx, fp.wrapping_add(32768), v915, v170, v918);
																	v921 = bsl_r(v915, splat(if ((v919 == 0u32)) { u32::MAX } else { 0 }), v913);
																	v924 = v921;
																	break 'b183;
																} else {
																	v924 = v913;
																	break 'b183;
																}
															}
															'b211: {
																v925 = v924;
																v926 = and_r(v825, v925);
																v927 = bic_r(v825, v926);
																v928 = bic_r(v927, v290);
																v929 = any(&v928);
																if v929 {
																	v934 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v889), splat(3u32 as u32))));
																	{ let i = words1(v934); stj_u32(v928, v887, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v939 = cne_r(v887, splat(268435455u32 as u32));
																	v940 = and_r(v928, v939);
																	v941 = any(&v940);
																	if v941 {
																		v947 = (words1(v889)[first(&v940) & 15] as u32);
																		v948 = i4aa08574dad442eb(cx, fp.wrapping_add(32768), v940, v170, v947);
																		v950 = bsl_r(v940, add_r(v887, splat(v948 as u32)), v887);
																		v951 = i4aa08574dad442eb(cx, fp.wrapping_add(32768), v940, v170, v947);
																		v954 = bsl_w(v940, add64(v888, splat64(((v951 as u64)) as u64)), v888);
																		(v944, v945) = (v950, v954);
																		break 'b211;
																	} else {
																		(v944, v945) = (v887, v888);
																		break 'b211;
																	}
																} else {
																	(v944, v945) = (v887, v888);
																	break 'b211;
																}
															}
															if v826 {
																v957 = v886.wrapping_add(1u32);
																if v826 {
																	if ((v957 < v177)) {
																		(v886, v887, v888) = (v957, v944, v945);
																		continue 'l125;
																	} else {
																		v883 = v945;
																		break 'b98;
																	}
																} else {
																	v883 = v945;
																	break 'b98;
																}
															} else {
																v883 = v945;
																break 'b98;
															}
														}
													} else {
														v883 = v801;
														break 'b98;
													}
												} else {
													v883 = v801;
													break 'b98;
												}
											} else {
												v883 = v801;
												break 'b98;
											}
										}
										v884 = any(&v820);
										if v884 {
											v965 = v800.wrapping_add(1u32);
											if v884 {
												if ((v965 < 8u32)) {
													(v799, v800, v801) = (v820, v965, v883);
													continue 'l54;
												} else {
													v804 = v883;
													break 'b55;
												}
											} else {
												v804 = v883;
												break 'b55;
											}
										} else {
											v804 = v883;
											break 'b55;
										}
									}
								} else {
									v804 = splat64(0u64 as u64);
									break 'b55;
								}
							}
							v805 = bic_r(v289, v290);
							v806 = any(&v805);
							if v806 {
								'b87: {
									if v806 {
										if ((0u32 < v177)) {
											(v975, v976) = (0u32, splat(v202 as u32));
											'l99: loop {
												'b130: {
													v977 = i795a44bcf06fb38c(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v975, v171, v173);
													if ((v977 != 4294967295u32)) {
														v987 = i616a8e30c11d728b(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v975, v171);
														if v987 {
															v991 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v997 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v991.wrapping_mul(v975).wrapping_add(3u32))) as u64)));
															(((v997 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v976))[last(&v805)] as u32));
															v1001 = bsl_r(v805, add_r(v976, splat(1u32 as u32)), v976);
															v1004 = v1001;
															break 'b130;
														} else {
															v1004 = v976;
															break 'b130;
														}
													} else {
														v1004 = v976;
														break 'b130;
													}
												}
												'b161: {
													v1005 = fla((fp as u64).wrapping_add(27392), 24);
													v1006 = i122b1e93dcb0c15b(cx, fp.wrapping_add(32768), v805, splat64(v92 as u64), splat64(v155 as u64), splat64(v158 as u64), splat64(v161 as u64), splat64(v164 as u64), splat64(v187 as u64), splat64(v167 as u64), splat64(v170 as u64), splat(v975 as u32), v171, v173, v1005);
													v1008 = ceq_r(v1006, splat(4294967295u32 as u32));
													v1009 = and_r(v805, v1008);
													v1010 = bic_r(v805, v1009);
													v1011 = bic_r(v1010, v290);
													v1012 = any(&v1011);
													if v1012 {
														v1014 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(32768), v1011, splat64(v170 as u64), v1006);
														v1015 = fla((fp as u64).wrapping_add(27396), 24);
														v1016 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
														v1019 = add_r(v1014, mul_r(splat(8u32 as u32), add_r(v1016, splat(9u32 as u32))));
														{ let i = words1(v1019); stj_u64(v1011, splat64((268435455i64 as i64) as u64), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1023 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(32768), v1011, splat64(v170 as u64), v1006);
														v1024 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
														v1027 = add_r(v1023, mul_r(splat(8u32 as u32), add_r(v1024, splat(10u32 as u32))));
														{ let i = words1(v1027); stj_u64(v1011, splat64((268435455i64 as i64) as u64), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1031 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
														v1032 = fla((fp as u64).wrapping_add(33792), 1);
														v1033 = fla((fp as u64).wrapping_add(34560), 8);
														v1034 = fla((fp as u64).wrapping_add(34048), 1);
														v1035 = fla((fp as u64).wrapping_add(34816), 8);
														v1036 = fla((fp as u64).wrapping_add(34304), 1);
														v1037 = ide5408ac4a26facc(cx, fp.wrapping_add(35840), v1011, splat64(v170 as u64), v1006, v1031, v175, v1032, v1033, v1034, v1035, v1036);
														v1038 = cne_r(ld_u8(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
														v1039 = v1038;
														v1040 = and_r(v1011, v1039);
														v1041 = any(&v1040);
														if v1041 {
															v1046 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(32768), v1040, splat64(v170 as u64), v1006);
															v1047 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
															v1050 = add_r(v1046, mul_r(splat(8u32 as u32), add_r(v1047, splat(10u32 as u32))));
															v1052 = add64(splat64(v170 as u64), cat_w(v1050, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v1050); stj_u64(v1040, cat_w(v1004, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1056 = bsl_r(v1040, add_r(v1004, splat(1u32 as u32)), v1004);
															v1044 = v1056;
															break 'b161;
														} else {
															v1044 = v1004;
															break 'b161;
														}
													} else {
														v1044 = v1004;
														break 'b161;
													}
												}
												if v806 {
													v1059 = v975.wrapping_add(1u32);
													if v806 {
														if ((v1059 < v177)) {
															(v975, v976) = (v1059, v1044);
															continue 'l99;
														} else {
															v980 = v1044;
															break 'b87;
														}
													} else {
														v980 = v1044;
														break 'b87;
													}
												} else {
													v980 = v1044;
													break 'b87;
												}
											}
										} else {
											v980 = splat(v202 as u32);
											break 'b87;
										}
									} else {
										v980 = splat(v202 as u32);
										break 'b87;
									}
								}
								if v806 {
									'b132: {
										(((v276.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v980)[last(&v805)] as u32));
										if v806 {
											(v1071, v1072) = (0u32, v804);
											'l131: loop {
												'b164: {
													if v806 {
														if ((0u32 < v177)) {
															(v1078, v1079) = (0u32, splat(0u32 as u32));
															'l174: loop {
																'b199: {
																	v1080 = fla((fp as u64).wrapping_add(27904), 24);
																	v1081 = i122b1e93dcb0c15b(cx, fp.wrapping_add(32768), v805, splat64(v92 as u64), splat64(v155 as u64), splat64(v158 as u64), splat64(v161 as u64), splat64(v164 as u64), splat64(v187 as u64), splat64(v167 as u64), splat64(v170 as u64), splat(v1078 as u32), v171, v173, v1080);
																	v1082 = cne_r(v1081, splat(4294967295u32 as u32));
																	v1083 = v1082;
																	v1084 = and_r(v805, v1083);
																	v1085 = fla((fp as u64).wrapping_add(27920), 24);
																	v1086 = ld_u32(((fp as u64).wrapping_add(27920)) as *const u8, iota(0), 24);
																	v1089 = and_r(v1082, ceq_r(v1086, splat(v1071 as u32)));
																	v1090 = and_r(v805, v1089);
																	v1091 = any(&v1090);
																	if v1091 {
																		v1106 = fla((fp as u64).wrapping_add(27908), 24);
																		v1107 = ld_u32(((fp as u64).wrapping_add(27908)) as *const u8, iota(0), 24);
																		v1108 = fla((fp as u64).wrapping_add(33792), 1);
																		v1109 = fla((fp as u64).wrapping_add(34560), 8);
																		v1110 = fla((fp as u64).wrapping_add(34048), 1);
																		v1111 = fla((fp as u64).wrapping_add(34816), 8);
																		v1112 = fla((fp as u64).wrapping_add(34304), 1);
																		v1113 = ide5408ac4a26facc(cx, fp.wrapping_add(35840), v1090, splat64(v170 as u64), v1081, v1107, v175, v1108, v1109, v1110, v1111, v1112);
																		v1115 = bsl_r(v1090, add_r(v1079, v1113), v1079);
																		v1118 = v1115;
																		break 'b199;
																	} else {
																		v1118 = v1079;
																		break 'b199;
																	}
																}
																'b241: {
																	'b227: {
																		v1119 = i795a44bcf06fb38c(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v1078, v171, v173);
																		if ((v1119 == v1071)) {
																			v1125 = i616a8e30c11d728b(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v1078, v171);
																			if ((!v1125)) {
																				v1129 = add_r(v1118, splat(1u32 as u32));
																				v1132 = v1129;
																				break 'b241;
																			} else {
																				break 'b227;
																			}
																		} else {
																			break 'b227;
																		}
																	}
																	v1122 = i43c47242fa340221(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v1078, v171, v173);
																	if ((v1122 == v1071)) {
																		'b269: {
																			v1134 = i8b71345a4d15628a(cx, fp.wrapping_add(32768), v805, v92, v155, v158, v161, v164, v187, v167, v170, v1078, v171, v173);
																			v1136 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																			v1143 = (((v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1136.wrapping_mul(v1078).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v1144 = i09f775682f7a3f4e(cx, fp.wrapping_add(32768), v805, v155, v1143, v171);
																			v1148 = (((v155.wrapping_add(((v1144.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v1149 = i47366063480644b9(cx, fp.wrapping_add(33792), v805, v155, v1144);
																			if v1149 {
																				v1154 = 1u32;
																				break 'b269;
																			} else {
																				v1154 = 0u32;
																				break 'b269;
																			}
																		}
																		v1155 = v1148.wrapping_sub(v1154);
																		v1156 = (words1(v1134)[first(&v805) & 15] as u32);
																		v1157 = i620458f73b5a1d84(cx, fp.wrapping_add(32768), v805, v170, v167, v1078, v1156, v1155);
																		v1158 = add_r(v1118, splat(v1157 as u32));
																		v1132 = v1158;
																		break 'b241;
																	} else {
																		v1132 = v1118;
																		break 'b241;
																	}
																}
																if v806 {
																	v1160 = v1078.wrapping_add(1u32);
																	if v806 {
																		if ((v1160 < v177)) {
																			(v1078, v1079) = (v1160, v1132);
																			continue 'l174;
																		} else {
																			v1093 = v1132;
																			break 'b164;
																		}
																	} else {
																		v1093 = v1132;
																		break 'b164;
																	}
																} else {
																	v1093 = v1132;
																	break 'b164;
																}
															}
														} else {
															v1093 = splat(0u32 as u32);
															break 'b164;
														}
													} else {
														v1093 = splat(0u32 as u32);
														break 'b164;
													}
												}
												'b190: {
													v1095 = ceq_r(v1093, splat(0u32 as u32));
													v1096 = and_r(v805, v1095);
													v1097 = bic_r(v805, v1096);
													v1098 = bic_r(v1097, v290);
													v1099 = any(&v1098);
													if v1099 {
														v1172 = (((v107.wrapping_add((((5u32.wrapping_add(v1071) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v1173 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v1098, v92, v1172);
														v1174 = (words1(v1093)[first(&v1098) & 15] as u32);
														v1175 = i097d2297fb74646d(cx, fp.wrapping_add(32768), v1098, v1173, v1174);
														v1177 = ceq_r(v1175, splat(4294967295u32 as u32));
														v1178 = bic_r(v1098, v1177);
														v1179 = bsl_r(v1178, v1175, splat(268435455u32 as u32));
														if v1099 {
															if ((0u32 < v177)) {
																(v1184, v1185, v1186) = (0u32, v1179, v1072);
																'l214: loop {
																	'b246: {
																		v1187 = fla((fp as u64).wrapping_add(28416), 24);
																		v1188 = i122b1e93dcb0c15b(cx, fp.wrapping_add(32768), v1098, splat64(v92 as u64), splat64(v155 as u64), splat64(v158 as u64), splat64(v161 as u64), splat64(v164 as u64), splat64(v187 as u64), splat64(v167 as u64), splat64(v170 as u64), splat(v1184 as u32), v171, v173, v1187);
																		v1190 = cne_r(v1188, splat(4294967295u32 as u32));
																		v1191 = and_r(v1098, v1190);
																		v1192 = any(&v1191);
																		if v1192 {
																			'b258: {
																				v1199 = fla((fp as u64).wrapping_add(28432), 24);
																				v1200 = ld_u32(((fp as u64).wrapping_add(28432)) as *const u8, iota(0), 24);
																				v1202 = ceq_r(v1200, splat(v1071 as u32));
																				v1203 = and_r(v1191, v1202);
																				v1204 = bic_r(v1191, v1202);
																				v1205 = any(&v1203);
																				if v1205 {
																					v1215 = fla((fp as u64).wrapping_add(28420), 24);
																					v1216 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 24);
																					v1217 = fla((fp as u64).wrapping_add(33792), 1);
																					v1218 = fla((fp as u64).wrapping_add(34560), 8);
																					v1219 = fla((fp as u64).wrapping_add(34048), 1);
																					v1220 = fla((fp as u64).wrapping_add(34816), 8);
																					v1221 = fla((fp as u64).wrapping_add(34304), 1);
																					v1222 = ide5408ac4a26facc(cx, fp.wrapping_add(35840), v1203, splat64(v170 as u64), v1188, v1216, v175, v1217, v1218, v1219, v1220, v1221);
																					v1225 = v1222;
																					break 'b258;
																				} else {
																					v1225 = splat(v69 as u32);
																					break 'b258;
																				}
																			}
																			v1226 = bsl_r(v1204, splat(0u32 as u32), v1225);
																			v1228 = cgt_r(v1226, splat(0u32 as u32));
																			v1229 = and_r(v1191, v1228);
																			v1230 = any(&v1229);
																			if v1230 {
																				v1232 = ibd0ec1d426aaae9f(cx, fp.wrapping_add(32768), v1229, splat64(v170 as u64), v1188);
																				v1233 = fla((fp as u64).wrapping_add(28420), 24);
																				v1234 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 24);
																				v1237 = add_r(v1232, mul_r(splat(8u32 as u32), add_r(v1234, splat(9u32 as u32))));
																				v1239 = add64(splat64(v170 as u64), cat_w(v1237, R([vdupq_n_u32(0); 1])));
																				{ let i = words1(v1237); stj_u64(v1229, cat_w(v1185, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1243 = cne_r(v1185, splat(268435455u32 as u32));
																				v1244 = and_r(v1229, v1243);
																				v1246 = bsl_r(v1244, add_r(v1185, v1226), v1185);
																				v1249 = bsl_w(v1244, add64(v1186, cat_w(v1226, R([vdupq_n_u32(0); 1]))), v1186);
																				(v1208, v1209, v1210) = (v1191, v1246, v1249);
																				break 'b246;
																			} else {
																				(v1208, v1209, v1210) = (v1191, v1185, v1186);
																				break 'b246;
																			}
																		} else {
																			(v1208, v1209, v1210) = (v56, v1185, v1186);
																			break 'b246;
																		}
																	}
																	'b274: {
																		v1211 = bic_r(v1098, v1208);
																		v1212 = bic_r(v1211, v290);
																		v1213 = any(&v1212);
																		if v1213 {
																			'b285: {
																				v1252 = i43c47242fa340221(cx, fp.wrapping_add(32768), v1212, v155, v164, v167, v1184, v171, v173);
																				if ((v1252 == v1071)) {
																					'b293: {
																						v1259 = i8b71345a4d15628a(cx, fp.wrapping_add(32768), v1212, v92, v155, v158, v161, v164, v187, v167, v170, v1184, v171, v173);
																						v1261 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1268 = (((v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1261.wrapping_mul(v1184).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v1269 = i09f775682f7a3f4e(cx, fp.wrapping_add(32768), v1212, v155, v1268, v171);
																						v1273 = (((v155.wrapping_add(((v1269.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v1274 = i47366063480644b9(cx, fp.wrapping_add(33792), v1212, v155, v1269);
																						if v1274 {
																							v1282 = 1u32;
																							break 'b293;
																						} else {
																							v1282 = 0u32;
																							break 'b293;
																						}
																					}
																					v1283 = v1273.wrapping_sub(v1282);
																					v1284 = (words1(v1259)[first(&v1212) & 15] as u32);
																					v1285 = i620458f73b5a1d84(cx, fp.wrapping_add(32768), v1212, v170, v167, v1184, v1284, v1283);
																					v1277 = v1285;
																					break 'b285;
																				} else {
																					v1277 = 0u32;
																					break 'b285;
																				}
																			}
																			if ((v1277 > 0u32)) {
																				v1288 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1294 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1288.wrapping_mul(v1184).wrapping_add(3u32))) as u64)));
																				(((v1294 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1209))[last(&v1212)] as u32));
																				v1298 = cne_r(v1209, splat(268435455u32 as u32));
																				v1299 = and_r(v1212, v1298);
																				v1301 = bsl_r(v1299, add_r(v1209, splat(v1277 as u32)), v1209);
																				v1304 = bsl_w(v1299, add64(v1210, splat64(((v1277 as u64)) as u64)), v1210);
																				(v1256, v1257) = (v1301, v1304);
																				break 'b274;
																			} else {
																				if v1213 {
																					v1307 = i795a44bcf06fb38c(cx, fp.wrapping_add(32768), v1212, v155, v164, v167, v1184, v171, v173);
																					if ((v1307 != v1071)) {
																						(v1256, v1257) = (v1209, v1210);
																						break 'b274;
																					} else {
																						v1312 = i616a8e30c11d728b(cx, fp.wrapping_add(32768), v1212, v155, v164, v167, v1184, v171);
																						if v1312 {
																							(v1256, v1257) = (v1209, v1210);
																							break 'b274;
																						} else {
																							if v1213 {
																								v1317 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																								v1323 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1317.wrapping_mul(v1184).wrapping_add(3u32))) as u64)));
																								(((v1323 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1209))[last(&v1212)] as u32));
																								v1327 = cne_r(v1209, splat(268435455u32 as u32));
																								v1328 = and_r(v1212, v1327);
																								v1330 = bsl_r(v1328, add_r(v1209, splat(1u32 as u32)), v1209);
																								v1332 = bsl_w(v1328, add64(v1210, splat64(1u64 as u64)), v1210);
																								(v1256, v1257) = (v1330, v1332);
																								break 'b274;
																							} else {
																								(v1256, v1257) = (v1209, v1210);
																								break 'b274;
																							}
																						}
																					}
																				} else {
																					(v1256, v1257) = (v1209, v1210);
																					break 'b274;
																				}
																			}
																		} else {
																			(v1256, v1257) = (v1209, v1210);
																			break 'b274;
																		}
																	}
																	if v1099 {
																		v1335 = v1184.wrapping_add(1u32);
																		if v1099 {
																			if ((v1335 < v177)) {
																				(v1184, v1185, v1186) = (v1335, v1256, v1257);
																				continue 'l214;
																			} else {
																				v1182 = v1257;
																				break 'b190;
																			}
																		} else {
																			v1182 = v1257;
																			break 'b190;
																		}
																	} else {
																		v1182 = v1257;
																		break 'b190;
																	}
																}
															} else {
																v1182 = v1072;
																break 'b190;
															}
														} else {
															v1182 = v1072;
															break 'b190;
														}
													} else {
														v1182 = v1072;
														break 'b190;
													}
												}
												if v806 {
													v1343 = v1071.wrapping_add(1u32);
													if v806 {
														if ((v1343 < 8u32)) {
															(v1071, v1072) = (v1343, v1182);
															continue 'l131;
														} else {
															v1074 = v1182;
															break 'b132;
														}
													} else {
														v1074 = v1182;
														break 'b132;
													}
												} else {
													v1074 = v1182;
													break 'b132;
												}
											}
										} else {
											v1074 = v804;
											break 'b132;
										}
									}
									if v806 {
										v1351 = v276.wrapping_add(344u64);
										v1352 = (((v1351 as u64)) as *const u64).read_unaligned();
										(((v1351 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1352 as u64), v1074))[last(&v805)] as u64));
										return ;
									} else {
										return ;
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
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia08660afe796e413(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	'b4: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
			(v19, v20, v21) = (v1, splat(0u32 as u32), v13);
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(v20, v21);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v32 = add_r(v20, R([{ let r = 0usize; vshlq_u32(sub_r(v21, v20).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
						v33 = i967bbf95e6d103a5(cx, fp.wrapping_add(2048), v26, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v26, v35);
						v37 = bic_r(v26, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v20);
						v40 = bsl_r(v37, v32, v21);
						(v19, v20, v21) = (v26, v39, v40);
						continue 'l3;
					} else {
						v17 = v20;
						break 'b4;
					}
				} else {
					v17 = v20;
					break 'b4;
				}
			}
		} else {
			v15 = i561951090b7aba8b(cx, fp.wrapping_add(0), v1, v6, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0b5c9a6aacae364(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `rows_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia105cace2fd77174(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words1(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words1(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v39 = add_r(a1, splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v39, 1, v0, splat(a5 as u32));
	v43 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v0, splat(a4 as u32));
	i3443460591542a2b(cx, fp.wrapping_add(2560), v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia111c7e5c54e48b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v23: u64;
	let mut v28: u32;
	let mut v29: i64;
	let mut v35: i64;
	let mut v32: u64;
	let mut v33: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0u32)) {
			v23 = a0.wrapping_add(32u64);
			v28 = (((v15.wrapping_add(((v17.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = iec43c42eaf92390b(cx, fp.wrapping_add(9216), v0, v23, v28, a2);
			v35 = v29;
			break 'b3;
		} else {
			v32 = i84a132d2d98250bd(cx, fp.wrapping_add(10752), v0, v18, v20.wrapping_add(40u32), a1, a2);
			v33 = (v32 as i64);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia13f7dd018e3dd72(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v18 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = mul_r(splat(4u32 as u32), a2);
		v32 = add_r(splat(v20 as u32), v31);
		v35 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ic1afed779898b603(cx, fp.wrapping_add(10752), v2, a0, v22, v35);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let mut b = bits(&v45); if b != 0 { let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let mut b = bits(&v56); if b != 0 { let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v64 = and_r(v52, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
		v65 = v64;
		v66 = and_r(v2, v65);
		v68 = (((base_on(&v66, (v28.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
		v70 = and_r(v64, splat(if ((v68 != 0u32)) { u32::MAX } else { 0 }));
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i0b319a187e16494e(cx, fp.wrapping_add(10752), v72, a0, a1, a2);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 1])), v70);
			v80 = v77;
			break 'b9;
		} else {
			v80 = v70;
			break 'b9;
		}
	}
	'b12: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			{ let mut b = bits(&v82); if b != 0 { let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	stg_u32_o((0u64.wrapping_add((v18 as u64))) as *mut u8, v89, 1, v2, bsl_r(v93, splat(4294967295u32 as u32), v36));
	return ;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia173afab937641a2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v50: u32;
	let mut v54: R<1>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v40: R<1>;
	let mut v78: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v80: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v115: u32;
	let mut v118: i64;
	let mut v119: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v130: R<2>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v151: u32;
	let mut v147: R<2>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v166: u32;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v143: i64;
	let mut v145: R<2>;
	let mut v157: u32;
	let mut v160: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v22 = false;
	v23 = i7a377461558249a5(cx, fp.wrapping_add(4096), v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	v28 = cgt_r(v26, splat(4u32 as u32));
	v29 = and_r(v8, v28);
	v30 = bsl_r(v29, splat(4u32 as u32), v26);
	(v32, v33, v34, v35) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v36 = any(&v32);
			if v36 {
				v44 = clt_r(splat(v33 as u32), v30);
				v45 = and_r(v32, v44);
				v46 = any(&v45);
				if v46 {
					v50 = 64u32.wrapping_add(v33.wrapping_mul(16u32));
					v54 = lda_u32(add64(v24, splat64(((v50.wrapping_add(4u32) as u64)) as u64)), v45);
					v59 = lda_u64(add64(v23, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v33)) as u64)) as u64)), v45);
					v62 = lda_u32(add64(v24, splat64(((v50 as u64)) as u64)), v45);
					v64 = cne_r(and_r(v62, splat(16u32 as u32)), splat(0u32 as u32));
					v65 = v64;
					v66 = and_r(v45, v65);
					v67 = a0.wrapping_add(304u64);
					v68 = (((base_on(&v66, (v67 as u64)) as u64)) as *const u32).read_unaligned();
					v70 = and_r(v64, ceq_r(v54, splat(v68 as u32)));
					v72 = and_r(v70, ne64(v59, splat64(0u64 as u64)));
					(v75, v76, v77) = (v45, 0u32, v72);
					'l7: loop {
						'b12: {
							v78 = any(&v75);
							if v78 {
								v91 = and_r(clt_r(splat(v76 as u32), v54), v77);
								v92 = and_r(v75, v91);
								v93 = any(&v92);
								if v93 {
									v100 = lda_u8(add64(v24, splat64(((v50.wrapping_add(8u32).wrapping_add(v76) as u64)) as u64)), v92);
									v101 = v100;
									v103 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v110 = bsl_r(v92, ceq_r(v101, splat(((((v103.wrapping_shr(((4u32.wrapping_mul(v76) as u64)) as u32) as u32)) & 15u32)) as u32)), v77);
									v111 = bic_r(v92, v34);
									v112 = any(&v111);
									if v112 {
										v115 = v76.wrapping_add(1u32);
										(v75, v76, v77) = (v111, v115, v110);
										continue 'l7;
									} else {
										v80 = v110;
										break 'b12;
									}
								} else {
									v80 = v77;
									break 'b12;
								}
							} else {
								v80 = v77;
								break 'b12;
							}
						}
						'b19: {
							v81 = bic_r(v45, v34);
							v83 = ceq_r(v80, R([vdupq_n_u32(0); 1]));
							v84 = and_r(v81, v83);
							v85 = bic_r(v81, v84);
							v86 = bic_r(v85, v34);
							v87 = any(&v86);
							if v87 {
								'b22: {
									v118 = ibccc90ca85e88690(cx, fp.wrapping_add(4096), v86, a0, 0u32);
									v119 = (((v67 as u64)) as *const u32).read_unaligned();
									if ((v119 > 1u32)) {
										'b27: {
											if v87 {
												v151 = (((v67 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v151)) {
													(v141, v142) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v143 = ibccc90ca85e88690(cx, fp.wrapping_add(4096), v86, a0, v142);
														v145 = i0440b4cae300dcbd(cx, fp.wrapping_add(4096), v86, 0u64, 0u32, v141, ((v143 as u64)));
														if v87 {
															v157 = v142.wrapping_add(1u32);
															if v87 {
																v160 = (((v67 as u64)) as *const u32).read_unaligned();
																if ((v157 < v160)) {
																	(v141, v142) = (v145, v157);
																	continue 'l28;
																} else {
																	v147 = v145;
																	break 'b27;
																}
															} else {
																v147 = v145;
																break 'b27;
															}
														} else {
															v147 = v145;
															break 'b27;
														}
													}
												} else {
													v147 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v147 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v148 = i0440b4cae300dcbd(cx, fp.wrapping_add(4096), v86, 0u64, 0u32, v147, 24301u64);
										v149 = v148;
										v130 = v149;
										break 'b22;
									} else {
										v130 = splat64(v118 as u64);
										break 'b22;
									}
								}
								v131 = lo::<1, 2>(v59);
								v133 = i2c64bfe8a08053a5(cx, fp.wrapping_add(4096), v86, 0u64, 0u32, v130);
								v134 = i3a413a61fbfa76f3(cx, fp.wrapping_add(4096), v86, v23, v131, v133);
								v136 = ceq_r(v134, splat(0u32 as u32));
								v137 = and_r(v86, v136);
								v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v35);
								v139 = orr_r(v34, v137);
								(v123, v124) = (v139, v138);
								break 'b19;
							} else {
								(v123, v124) = (v34, v35);
								break 'b19;
							}
						}
						v125 = bic_r(v45, v123);
						v126 = any(&v125);
						if v126 {
							v166 = v33.wrapping_add(1u32);
							(v32, v33, v34, v35) = (v125, v166, v123, v124);
							continue 'l1;
						} else {
							(v38, v39) = (v123, v124);
							break 'b6;
						}
					}
				} else {
					(v38, v39) = (v34, v35);
					break 'b6;
				}
			} else {
				(v38, v39) = (v34, v35);
				break 'b6;
			}
		}
		v40 = bic_r(v8, v38);
		return bsl_r(v40, splat(if true { u32::MAX } else { 0 }), v39);
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia17eb669dc7af478(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32, a4: u64) {
	let mut v2: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v48 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v49 = bic_r(v43, v48);
			v51 = bsl_r(v43, bsl_r(v49, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		if v44 {
			v58 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v59 = bic_r(v43, v58);
			v60 = sub_r(a1, splat(v30 as u32));
			v63 = bsl_r(v43, bsl_r(v59, sub_r(v60, splat(v32 as u32)), v60), splat(0u32 as u32));
			v66 = v63;
			break 'b6;
		} else {
			v66 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v67 = (v34 == 2u32);
		if v67 {
			v69 = a3.wrapping_shl(12u32 as u32);
			v72 = v69;
			break 'b9;
		} else {
			v72 = 0u32;
			break 'b9;
		}
	}
	'b14: {
		if v67 {
			v74 = v36.wrapping_sub(v72);
			if ((4096u32 < v74)) {
				v78 = 4096u32;
				break 'b14;
			} else {
				v78 = v74;
				break 'b14;
			}
		} else {
			v78 = v36;
			break 'b14;
		}
	}
	v79 = v72.checked_div(128u32).unwrap_or(0);
	v85 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), splat(v79 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v86 = fla((fp as u64).wrapping_add(5120), 32);
	v87 = add64(splat64(a4 as u64), v86);
	stj_u32(v2, v54, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v66, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v72 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v78 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v85, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `text_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1a113204630caa9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v108: u32;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v175: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v153: bool;
	let mut v157: bool;
	let mut v165: bool;
	let mut v161: bool;
	let mut v169: bool;
	let mut v173: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	'b5: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v22 = lda_u32(a1, v5);
		v23 = add64(a0, splat64(12u64 as u64));
		v24 = lda_u32(v23, v5);
		v26 = cge_r(v22, v24);
		v27 = and_r(v5, v26);
		v28 = bic_r(v5, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u64(a0, v28);
				v32 = lda_u32(a1, v28);
				sta_u32(a1, v28, add_r(v32, splat(1u32 as u32)));
				v37 = lda_u8_o(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 1]))), v28);
				v38 = v37;
				v40 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v28), R([vdupq_n_u32(0); 1]));
				v41 = ceq_r(v40, R([vdupq_n_u32(0); 1]));
				v44 = orr_r(v41, cne_r(v38, splat(92u32 as u32)));
				v45 = and_r(v28, v44);
				v46 = any(&v45);
				if v46 {
					v52 = clt_r(v38, splat(128u32 as u32));
					v53 = bic_r(v45, v52);
					v55 = clt_r(v38, splat(224u32 as u32));
					v56 = bic_r(v53, v55);
					v58 = clt_r(v38, splat(240u32 as u32));
					v59 = bic_r(v56, v58);
					v62 = bsl_r(v53, bsl_r(v56, bsl_r(v59, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
					sta_u32(a2, v45, v38);
					(v71, v72) = (v45, 1u32);
					'l6: loop {
						'b14: {
							v73 = any(&v71);
							if v73 {
								v79 = clt_r(splat(v72 as u32), v62);
								v80 = v79;
								v81 = and_r(v71, v80);
								v82 = lda_u32(a1, v81);
								v83 = lda_u32(v23, v81);
								v86 = and_r(v79, clt_r(v82, v83));
								v87 = and_r(v71, v86);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(a0, v87);
									v92 = lda_u32(a1, v87);
									sta_u32(a1, v87, add_r(v92, splat(1u32 as u32)));
									v97 = lda_u8(add64(v91, cat_w(v92, R([vdupq_n_u32(0); 1]))), v87);
									v98 = v97;
									v99 = 8u32.wrapping_mul(v72);
									v100 = R([{ let r = 0usize; vshlq_u32(v98.0[r], vdupq_n_s32((((v99 as u32) % 32) as i32))) }]);
									v101 = lda_u32(a2, v87);
									sta_u32(a2, v87, orr_r(v101, v100));
									v104 = bic_r(v87, v27);
									v105 = any(&v104);
									if v105 {
										v108 = v72.wrapping_add(1u32);
										(v71, v72) = (v104, v108);
										continue 'l6;
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						}
						v75 = bic_r(v45, v27);
						v76 = bsl_r(v75, v62, splat(0u32 as u32));
						v77 = orr_r(v27, v75);
						(v66, v67) = (v77, v76);
						break 'b7;
					}
				} else {
					(v66, v67) = (v27, splat(0u32 as u32));
					break 'b7;
				}
			}
			v68 = bic_r(v28, v66);
			v69 = any(&v68);
			if v69 {
				'b19: {
					v111 = lda_u32(a1, v68);
					v112 = lda_u32(v23, v68);
					v114 = cge_r(v111, v112);
					v115 = and_r(v68, v114);
					v116 = any(&v115);
					if v116 {
						v119 = if4be7cb57b7b2dca(cx, fp.wrapping_add(2560), v115, splat(92u32 as u32), a2);
						v120 = bsl_r(v115, v119, v67);
						v121 = orr_r(v66, v115);
						(v124, v125) = (v121, v120);
						break 'b19;
					} else {
						(v124, v125) = (v66, v67);
						break 'b19;
					}
				}
				v126 = bic_r(v68, v124);
				v127 = any(&v126);
				if v127 {
					v129 = lda_u64(a0, v126);
					v130 = lda_u32(a1, v126);
					sta_u32(a1, v126, add_r(v130, splat(1u32 as u32)));
					v135 = lda_u8_o(add64(v129, cat_w(v130, R([vdupq_n_u32(0); 1]))), v126);
					v136 = v135;
					(v139, v140, v141) = (v126, v126, v125);
					'l22: loop {
						v142 = any(&v139);
						if v142 {
							'b39: {
								'b38: {
									'b36: {
										'b37: {
											'b35: {
												'b34: {
													v144 = (words1(v136)[first(&v139) & 15] as u32);
													v146 = ceq_r(v136, splat(v144 as u32));
													v147 = and_r(v139, v146);
													v148 = bic_r(v139, v147);
													match v144 {
														34u32 => {
															v175 = any(&v147);
															if v175 {
																v183 = if4be7cb57b7b2dca(cx, fp.wrapping_add(2560), v147, splat(34u32 as u32), a2);
																v184 = bsl_r(v147, v183, v141);
																(v151, v152) = (v10, v184);
																break 'b34;
															} else {
																(v139, v140, v141) = (v148, v147, v141);
																continue 'l22;
															}
														}
														92u32 => {
															(v151, v152) = (v147, v141);
															break 'b34;
														}
														110u32 => {
															(v155, v156) = (v147, v141);
															break 'b35;
														}
														114u32 => {
															(v163, v164) = (v147, v141);
															break 'b36;
														}
														116u32 => {
															(v159, v160) = (v147, v141);
															break 'b37;
														}
														117u32 => {
															(v167, v168) = (v147, v141);
															break 'b38;
														}
														_ => {
															(v171, v172) = (v147, v141);
															break 'b39;
														}
													}
												}
												v153 = any(&v151);
												if v153 {
													v187 = if4be7cb57b7b2dca(cx, fp.wrapping_add(2560), v151, splat(92u32 as u32), a2);
													v188 = bsl_r(v151, v187, v152);
													(v155, v156) = (v10, v188);
													break 'b35;
												} else {
													(v139, v140, v141) = (v148, v151, v152);
													continue 'l22;
												}
											}
											v157 = any(&v155);
											if v157 {
												v191 = if4be7cb57b7b2dca(cx, fp.wrapping_add(2560), v155, splat(10u32 as u32), a2);
												v192 = bsl_r(v155, v191, v156);
												(v159, v160) = (v10, v192);
												break 'b37;
											} else {
												(v139, v140, v141) = (v148, v155, v156);
												continue 'l22;
											}
										}
										v161 = any(&v159);
										if v161 {
											v195 = if4be7cb57b7b2dca(cx, fp.wrapping_add(2560), v159, splat(9u32 as u32), a2);
											v196 = bsl_r(v159, v195, v160);
											(v163, v164) = (v10, v196);
											break 'b36;
										} else {
											(v139, v140, v141) = (v148, v159, v160);
											continue 'l22;
										}
									}
									v165 = any(&v163);
									if v165 {
										v199 = if4be7cb57b7b2dca(cx, fp.wrapping_add(2560), v163, splat(13u32 as u32), a2);
										v200 = bsl_r(v163, v199, v164);
										(v167, v168) = (v10, v200);
										break 'b38;
									} else {
										(v139, v140, v141) = (v148, v163, v164);
										continue 'l22;
									}
								}
								v169 = any(&v167);
								if v169 {
									'b54: {
										v203 = i9b41d26905b5b16c(cx, fp.wrapping_add(2560), v167, a0, a1);
										v205 = ceq_r(v203, splat(4294967295u32 as u32));
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											v210 = if4be7cb57b7b2dca(cx, fp.wrapping_add(2560), v206, v203, a2);
											v211 = bsl_r(v206, v210, splat(4294967295u32 as u32));
											v214 = v211;
											break 'b54;
										} else {
											v214 = splat(4294967295u32 as u32);
											break 'b54;
										}
									}
									v215 = bsl_r(v167, v214, v168);
									(v171, v172) = (v10, v215);
									break 'b39;
								} else {
									(v139, v140, v141) = (v148, v167, v168);
									continue 'l22;
								}
							}
							v173 = any(&v171);
							if v173 {
								v217 = lda_u32(a1, v171);
								sta_u32(a1, v171, sub_r(v217, splat(1u32 as u32)));
								v220 = if4be7cb57b7b2dca(cx, fp.wrapping_add(2560), v171, splat(92u32 as u32), a2);
								v221 = bsl_r(v171, v220, v172);
								(v139, v140, v141) = (v148, v10, v221);
								continue 'l22;
							} else {
								(v139, v140, v141) = (v148, v171, v172);
								continue 'l22;
							}
						} else {
							v49 = v141;
							break 'b5;
						}
					}
				} else {
					v49 = v125;
					break 'b5;
				}
			} else {
				v49 = v67;
				break 'b5;
			}
		} else {
			v49 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v49;
}

