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
pub(super) unsafe fn i569067b2fd84fdcb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v41: R<1>;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<2>;
	let mut v103: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v111: u32;
	let mut v115: u64;
	let mut v118: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v136: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v141: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v153: u64;
	let mut v154: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v294: u64;
	let mut v298: u32;
	let mut v303: u64;
	let mut v304: u32;
	let mut v305: u64;
	let mut v308: u32;
	let mut v309: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v316: u32;
	let mut v317: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v324: u32;
	let mut v325: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v340: u32;
	let mut v341: u64;
	let mut v344: u32;
	let mut v345: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v352: u32;
	let mut v353: u64;
	let mut v356: u32;
	let mut v357: u64;
	let mut v360: u32;
	let mut v361: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v368: u32;
	let mut v369: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v380: u32;
	let mut v381: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: u32;
	let mut v393: u64;
	let mut v396: u32;
	let mut v397: u64;
	let mut v400: u32;
	let mut v401: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v412: u32;
	let mut v413: u64;
	let mut v416: u32;
	let mut v417: u64;
	let mut v420: u32;
	let mut v421: u64;
	let mut v424: u32;
	let mut v425: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v432: u32;
	let mut v433: u64;
	let mut v434: u32;
	let mut v435: u64;
	let mut v437: u64;
	let mut v441: u32;
	let mut v446: u64;
	let mut v447: u32;
	let mut v448: u64;
	let mut v451: u32;
	let mut v452: u64;
	let mut v455: u32;
	let mut v456: u64;
	let mut v459: u32;
	let mut v460: u64;
	let mut v463: u32;
	let mut v464: u64;
	let mut v467: u32;
	let mut v468: u64;
	let mut v471: u32;
	let mut v472: u64;
	let mut v475: u32;
	let mut v476: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v487: u32;
	let mut v488: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v495: u32;
	let mut v496: u64;
	let mut v499: u32;
	let mut v500: u64;
	let mut v503: u32;
	let mut v504: u64;
	let mut v507: u32;
	let mut v508: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v515: u32;
	let mut v516: u64;
	let mut v519: u32;
	let mut v520: u64;
	let mut v523: u32;
	let mut v524: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v535: u32;
	let mut v536: u64;
	let mut v539: u32;
	let mut v540: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v547: u32;
	let mut v548: u64;
	let mut v551: u32;
	let mut v552: u64;
	let mut v555: u32;
	let mut v556: u64;
	let mut v559: u32;
	let mut v560: u64;
	let mut v563: u32;
	let mut v564: u64;
	let mut v567: u32;
	let mut v568: u64;
	let mut v571: u32;
	let mut v572: u64;
	let mut v575: u32;
	let mut v576: u64;
	let mut v577: u32;
	let mut v578: u64;
	let mut v580: u64;
	let mut v584: u32;
	let mut v589: u64;
	let mut v590: u32;
	let mut v591: u64;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: u32;
	let mut v599: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v606: u32;
	let mut v607: u64;
	let mut v610: u32;
	let mut v611: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v619: u64;
	let mut v622: u32;
	let mut v623: u64;
	let mut v626: u32;
	let mut v627: u64;
	let mut v630: u32;
	let mut v631: u64;
	let mut v634: u32;
	let mut v635: u64;
	let mut v638: u32;
	let mut v639: u64;
	let mut v642: u32;
	let mut v643: u64;
	let mut v646: u32;
	let mut v647: u64;
	let mut v650: u32;
	let mut v651: u64;
	let mut v654: u32;
	let mut v655: u64;
	let mut v658: u32;
	let mut v659: u64;
	let mut v662: u32;
	let mut v663: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v670: u32;
	let mut v671: u64;
	let mut v674: u32;
	let mut v675: u64;
	let mut v678: u32;
	let mut v679: u64;
	let mut v682: u32;
	let mut v683: u64;
	let mut v686: u32;
	let mut v687: u64;
	let mut v690: u32;
	let mut v691: u64;
	let mut v694: u32;
	let mut v695: u64;
	let mut v698: u32;
	let mut v699: u64;
	let mut v702: u32;
	let mut v703: u64;
	let mut v706: u32;
	let mut v707: u64;
	let mut v710: u32;
	let mut v711: u64;
	let mut v714: u32;
	let mut v715: u64;
	let mut v718: u32;
	let mut v719: u64;
	let mut v720: u32;
	let mut v721: u64;
	let mut v723: u64;
	let mut v727: u32;
	let mut v732: u64;
	let mut v733: u32;
	let mut v734: u64;
	let mut v737: u32;
	let mut v738: u64;
	let mut v741: u32;
	let mut v742: u64;
	let mut v745: u32;
	let mut v746: u64;
	let mut v749: u32;
	let mut v750: u64;
	let mut v753: u32;
	let mut v754: u64;
	let mut v757: u32;
	let mut v758: u64;
	let mut v761: u32;
	let mut v762: u64;
	let mut v765: u32;
	let mut v766: u64;
	let mut v769: u32;
	let mut v770: u64;
	let mut v773: u32;
	let mut v774: u64;
	let mut v777: u32;
	let mut v778: u64;
	let mut v781: u32;
	let mut v782: u64;
	let mut v785: u32;
	let mut v786: u64;
	let mut v789: u32;
	let mut v790: u64;
	let mut v793: u32;
	let mut v794: u64;
	let mut v797: u32;
	let mut v798: u64;
	let mut v801: u32;
	let mut v802: u64;
	let mut v805: u32;
	let mut v806: u64;
	let mut v809: u32;
	let mut v810: u64;
	let mut v813: u32;
	let mut v814: u64;
	let mut v817: u32;
	let mut v818: u64;
	let mut v821: u32;
	let mut v822: u64;
	let mut v825: u32;
	let mut v826: u64;
	let mut v829: u32;
	let mut v830: u64;
	let mut v833: u32;
	let mut v834: u64;
	let mut v837: u32;
	let mut v838: u64;
	let mut v841: u32;
	let mut v842: u64;
	let mut v845: u32;
	let mut v846: u64;
	let mut v849: u32;
	let mut v850: u64;
	let mut v853: u32;
	let mut v854: u64;
	let mut v857: u32;
	let mut v858: u64;
	let mut v861: u32;
	let mut v862: u64;
	let mut v863: u32;
	let mut v864: u64;
	let mut v866: u64;
	let mut v870: u32;
	let mut v875: u64;
	let mut v876: u32;
	let mut v877: u64;
	let mut v880: u32;
	let mut v881: u64;
	let mut v884: u32;
	let mut v885: u64;
	let mut v888: u32;
	let mut v889: u64;
	let mut v892: u32;
	let mut v893: u64;
	let mut v896: u32;
	let mut v897: u64;
	let mut v900: u32;
	let mut v901: u64;
	let mut v904: u32;
	let mut v905: u64;
	let mut v908: u32;
	let mut v909: u64;
	let mut v912: u32;
	let mut v913: u64;
	let mut v916: u32;
	let mut v917: u64;
	let mut v920: u32;
	let mut v921: u64;
	let mut v924: u32;
	let mut v925: u64;
	let mut v928: u32;
	let mut v929: u64;
	let mut v932: u32;
	let mut v933: u64;
	let mut v936: u32;
	let mut v937: u64;
	let mut v940: u32;
	let mut v941: u64;
	let mut v944: u32;
	let mut v945: u64;
	let mut v948: u32;
	let mut v949: u64;
	let mut v952: u32;
	let mut v953: u64;
	let mut v956: u32;
	let mut v957: u64;
	let mut v960: u32;
	let mut v961: u64;
	let mut v964: u32;
	let mut v965: u64;
	let mut v968: u32;
	let mut v969: u64;
	let mut v972: u32;
	let mut v973: u64;
	let mut v976: u32;
	let mut v977: u64;
	let mut v980: u32;
	let mut v981: u64;
	let mut v984: u32;
	let mut v985: u64;
	let mut v988: u32;
	let mut v989: u64;
	let mut v992: u32;
	let mut v993: u64;
	let mut v996: u32;
	let mut v997: u64;
	let mut v1000: u32;
	let mut v1001: u64;
	let mut v1004: u32;
	let mut v1005: u64;
	let mut v1006: u32;
	let mut v1007: u64;
	let mut v1009: u64;
	let mut v1013: u32;
	let mut v1018: u64;
	let mut v1019: u32;
	let mut v1020: u64;
	let mut v1023: u32;
	let mut v1024: u64;
	let mut v1027: u32;
	let mut v1028: u64;
	let mut v1031: u32;
	let mut v1032: u64;
	let mut v1035: u32;
	let mut v1036: u64;
	let mut v1039: u32;
	let mut v1040: u64;
	let mut v1043: u32;
	let mut v1044: u64;
	let mut v1047: u32;
	let mut v1048: u64;
	let mut v1051: u32;
	let mut v1052: u64;
	let mut v1055: u32;
	let mut v1056: u64;
	let mut v1059: u32;
	let mut v1060: u64;
	let mut v1063: u32;
	let mut v1064: u64;
	let mut v1067: u32;
	let mut v1068: u64;
	let mut v1071: u32;
	let mut v1072: u64;
	let mut v1075: u32;
	let mut v1076: u64;
	let mut v1079: u32;
	let mut v1080: u64;
	let mut v1083: u32;
	let mut v1084: u64;
	let mut v1087: u32;
	let mut v1088: u64;
	let mut v1091: u32;
	let mut v1092: u64;
	let mut v1095: u32;
	let mut v1096: u64;
	let mut v1099: u32;
	let mut v1100: u64;
	let mut v1103: u32;
	let mut v1104: u64;
	let mut v1107: u32;
	let mut v1108: u64;
	let mut v1111: u32;
	let mut v1112: u64;
	let mut v1115: u32;
	let mut v1116: u64;
	let mut v1119: u32;
	let mut v1120: u64;
	let mut v1123: u32;
	let mut v1124: u64;
	let mut v1127: u32;
	let mut v1128: u64;
	let mut v1131: u32;
	let mut v1132: u64;
	let mut v1135: u32;
	let mut v1136: u64;
	let mut v1139: u32;
	let mut v1140: u64;
	let mut v1143: u32;
	let mut v1144: u64;
	let mut v1147: u32;
	let mut v1148: u64;
	let mut v1149: u32;
	let mut v1150: u64;
	let mut v1152: u64;
	let mut v1156: u32;
	let mut v1161: u64;
	let mut v1162: u32;
	let mut v1163: u64;
	let mut v1166: u32;
	let mut v1167: u64;
	let mut v1170: u32;
	let mut v1171: u64;
	let mut v1174: u32;
	let mut v1175: u64;
	let mut v1178: u32;
	let mut v1179: u64;
	let mut v1182: u32;
	let mut v1183: u64;
	let mut v1186: u32;
	let mut v1187: u64;
	let mut v1190: u32;
	let mut v1191: u64;
	let mut v1194: u32;
	let mut v1195: u64;
	let mut v1198: u32;
	let mut v1199: u64;
	let mut v1202: u32;
	let mut v1203: u64;
	let mut v1206: u32;
	let mut v1207: u64;
	let mut v1210: u32;
	let mut v1211: u64;
	let mut v1214: u32;
	let mut v1215: u64;
	let mut v1218: u32;
	let mut v1219: u64;
	let mut v1222: u32;
	let mut v1223: u64;
	let mut v1226: u32;
	let mut v1227: u64;
	let mut v1230: u32;
	let mut v1231: u64;
	let mut v1234: u32;
	let mut v1235: u64;
	let mut v1238: u32;
	let mut v1239: u64;
	let mut v1242: u32;
	let mut v1243: u64;
	let mut v1246: u32;
	let mut v1247: u64;
	let mut v1250: u32;
	let mut v1251: u64;
	let mut v1254: u32;
	let mut v1255: u64;
	let mut v1258: u32;
	let mut v1259: u64;
	let mut v1262: u32;
	let mut v1263: u64;
	let mut v1266: u32;
	let mut v1267: u64;
	let mut v1270: u32;
	let mut v1271: u64;
	let mut v1274: u32;
	let mut v1275: u64;
	let mut v1278: u32;
	let mut v1279: u64;
	let mut v1282: u32;
	let mut v1283: u64;
	let mut v1286: u32;
	let mut v1287: u64;
	let mut v1290: u32;
	let mut v1291: u64;
	let mut v1292: u32;
	let mut v1293: u64;
	let mut v1295: u64;
	let mut v1299: u32;
	let mut v1304: u64;
	let mut v1305: u32;
	let mut v1306: u64;
	let mut v1309: u32;
	let mut v1310: u64;
	let mut v1313: u32;
	let mut v1314: u64;
	let mut v1317: u32;
	let mut v1318: u64;
	let mut v1321: u32;
	let mut v1322: u64;
	let mut v1325: u32;
	let mut v1326: u64;
	let mut v1329: u32;
	let mut v1330: u64;
	let mut v1333: u32;
	let mut v1334: u64;
	let mut v1337: u32;
	let mut v1338: u64;
	let mut v1341: u32;
	let mut v1342: u64;
	let mut v1345: u32;
	let mut v1346: u64;
	let mut v1349: u32;
	let mut v1350: u64;
	let mut v1353: u32;
	let mut v1354: u64;
	let mut v1357: u32;
	let mut v1358: u64;
	let mut v1361: u32;
	let mut v1362: u64;
	let mut v1365: u32;
	let mut v1366: u64;
	let mut v1369: u32;
	let mut v1370: u64;
	let mut v1373: u32;
	let mut v1374: u64;
	let mut v1377: u32;
	let mut v1378: u64;
	let mut v1381: u32;
	let mut v1382: u64;
	let mut v1385: u32;
	let mut v1386: u64;
	let mut v1389: u32;
	let mut v1390: u64;
	let mut v1393: u32;
	let mut v1394: u64;
	let mut v1397: u32;
	let mut v1398: u64;
	let mut v1401: u32;
	let mut v1402: u64;
	let mut v1405: u32;
	let mut v1406: u64;
	let mut v1409: u32;
	let mut v1410: u64;
	let mut v1413: u32;
	let mut v1414: u64;
	let mut v1417: u32;
	let mut v1418: u64;
	let mut v1421: u32;
	let mut v1422: u64;
	let mut v1425: u32;
	let mut v1426: u64;
	let mut v1429: u32;
	let mut v1430: u64;
	let mut v1433: u32;
	let mut v1434: u64;
	let mut v1435: u32;
	let mut v1436: u64;
	let mut v1438: u64;
	v41 = k;
	v94 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v97 = (((a3 as u64)) as *const u32).read_unaligned();
	v98 = (fp as u64).wrapping_add(7936);
	v99 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v41, v98.wrapping_sub(v99));
	v102 = fla((fp as u64).wrapping_add(7936), 176);
	v103 = (l64(v102)[first(&v41) & 15] as u64);
	core::ptr::copy((v103 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v106 = (((v98.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v107 = if762121b01fc084b(cx, fp.wrapping_add(20480), v41, a27);
	if ((v107 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v111 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v41, v107);
			v115 = a1.wrapping_add((((v107.wrapping_mul(v94) as u64)).wrapping_mul(4u64)));
			v118 = a2.wrapping_add(((v107.wrapping_mul(v96) as u64)));
			v124 = ((v107.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v125 = a4.wrapping_add(v124);
			v126 = a5.wrapping_add(v124);
			v128 = (((v126.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v129 = (v128 != 0u32);
			if v129 {
				v136 = v129;
				break 'b5;
			} else {
				v133 = (((v126.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v134 = (v133 != 0u32);
				v136 = v134;
				break 'b5;
			}
		}
		if v136 {
			return ;
		} else {
			v141 = add_r(splat(a27.wrapping_sub(v111).wrapping_mul(16u32) as u32), a28);
			v146 = (((v125.wrapping_add((((0u32.wrapping_add(v97) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v148 = cge_r(v141, splat(v146 as u32));
			v149 = and_r(v41, v148);
			v150 = bic_r(v41, v149);
			v151 = any(&v150);
			if v151 {
				'b12: {
					v153 = v118.wrapping_add(16u64);
					v154 = (((v153 as u64)) as *const u32).read_unaligned();
					if ((((v154.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v160 = v115.wrapping_add(16u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v161);
						(((v162.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v165 = (((v160 as u64)) as *const u32).read_unaligned();
						v166 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v165);
						(((v166.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v169 = (((v160 as u64)) as *const u32).read_unaligned();
						v170 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v169);
						(((v170.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v173 = (((v160 as u64)) as *const u32).read_unaligned();
						v174 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v173);
						(((v174.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v177 = (((v160 as u64)) as *const u32).read_unaligned();
						v178 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v177);
						(((v178.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v181 = (((v160 as u64)) as *const u32).read_unaligned();
						v182 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v181);
						(((v182.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v185 = (((v160 as u64)) as *const u32).read_unaligned();
						v186 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v185);
						(((v186.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v189 = (((v160 as u64)) as *const u32).read_unaligned();
						v190 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v189);
						(((v190.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v193 = (((v160 as u64)) as *const u32).read_unaligned();
						v194 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v193);
						(((v194.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v197 = (((v160 as u64)) as *const u32).read_unaligned();
						v198 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v197);
						(((v198.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v201 = (((v160 as u64)) as *const u32).read_unaligned();
						v202 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v201);
						(((v202.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v205 = (((v160 as u64)) as *const u32).read_unaligned();
						v206 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v205);
						(((v206.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v209 = (((v160 as u64)) as *const u32).read_unaligned();
						v210 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v209);
						(((v210.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v213 = (((v160 as u64)) as *const u32).read_unaligned();
						v214 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v213);
						(((v214.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v217 = (((v160 as u64)) as *const u32).read_unaligned();
						v218 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v217);
						(((v218.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v221 = (((v160 as u64)) as *const u32).read_unaligned();
						v222 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v221);
						(((v222.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v225 = (((v160 as u64)) as *const u32).read_unaligned();
						v226 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v225);
						(((v226.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v229 = (((v160 as u64)) as *const u32).read_unaligned();
						v230 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v229);
						(((v230.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v233 = (((v160 as u64)) as *const u32).read_unaligned();
						v234 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v233);
						(((v234.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v237 = (((v160 as u64)) as *const u32).read_unaligned();
						v238 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v237);
						(((v238.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v241 = (((v160 as u64)) as *const u32).read_unaligned();
						v242 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v241);
						(((v242.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v245 = (((v160 as u64)) as *const u32).read_unaligned();
						v246 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v245);
						(((v246.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v249 = (((v160 as u64)) as *const u32).read_unaligned();
						v250 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v249);
						(((v250.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v253 = (((v160 as u64)) as *const u32).read_unaligned();
						v254 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v253);
						(((v254.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v257 = (((v160 as u64)) as *const u32).read_unaligned();
						v258 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v257);
						(((v258.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v261 = (((v160 as u64)) as *const u32).read_unaligned();
						v262 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v261);
						(((v262.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v265 = (((v160 as u64)) as *const u32).read_unaligned();
						v266 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v265);
						(((v266.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v269 = (((v160 as u64)) as *const u32).read_unaligned();
						v270 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v269);
						(((v270.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v273 = (((v160 as u64)) as *const u32).read_unaligned();
						v274 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v273);
						(((v274.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v277 = (((v160 as u64)) as *const u32).read_unaligned();
						v278 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v277);
						(((v278.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v281 = (((v160 as u64)) as *const u32).read_unaligned();
						v282 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v281);
						(((v282.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v285 = (((v160 as u64)) as *const u32).read_unaligned();
						v286 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v285);
						(((v286.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v289 = (((v160 as u64)) as *const u32).read_unaligned();
						v290 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v289);
						v291 = (((v160 as u64)) as *const u32).read_unaligned();
						v292 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v150, v106, v291);
						v294 = (((v292.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v150, v290, v294);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v298 = (((v153 as u64)) as *const u32).read_unaligned();
					if ((((v298.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v303 = v115.wrapping_add(20u64);
						v304 = (((v303 as u64)) as *const u32).read_unaligned();
						v305 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v304);
						(((v305.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v308 = (((v303 as u64)) as *const u32).read_unaligned();
						v309 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v308);
						(((v309.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v312 = (((v303 as u64)) as *const u32).read_unaligned();
						v313 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v312);
						(((v313.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v316 = (((v303 as u64)) as *const u32).read_unaligned();
						v317 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v316);
						(((v317.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v320 = (((v303 as u64)) as *const u32).read_unaligned();
						v321 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v320);
						(((v321.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v324 = (((v303 as u64)) as *const u32).read_unaligned();
						v325 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v324);
						(((v325.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v328 = (((v303 as u64)) as *const u32).read_unaligned();
						v329 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v328);
						(((v329.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v332 = (((v303 as u64)) as *const u32).read_unaligned();
						v333 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v332);
						(((v333.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v336 = (((v303 as u64)) as *const u32).read_unaligned();
						v337 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v336);
						(((v337.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v340 = (((v303 as u64)) as *const u32).read_unaligned();
						v341 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v340);
						(((v341.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v344 = (((v303 as u64)) as *const u32).read_unaligned();
						v345 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v344);
						(((v345.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v348 = (((v303 as u64)) as *const u32).read_unaligned();
						v349 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v348);
						(((v349.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v352 = (((v303 as u64)) as *const u32).read_unaligned();
						v353 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v352);
						(((v353.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v356 = (((v303 as u64)) as *const u32).read_unaligned();
						v357 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v356);
						(((v357.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v360 = (((v303 as u64)) as *const u32).read_unaligned();
						v361 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v360);
						(((v361.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v364 = (((v303 as u64)) as *const u32).read_unaligned();
						v365 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v364);
						(((v365.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v368 = (((v303 as u64)) as *const u32).read_unaligned();
						v369 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v368);
						(((v369.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v372 = (((v303 as u64)) as *const u32).read_unaligned();
						v373 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v372);
						(((v373.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v376 = (((v303 as u64)) as *const u32).read_unaligned();
						v377 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v376);
						(((v377.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v380 = (((v303 as u64)) as *const u32).read_unaligned();
						v381 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v380);
						(((v381.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v384 = (((v303 as u64)) as *const u32).read_unaligned();
						v385 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v384);
						(((v385.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v388 = (((v303 as u64)) as *const u32).read_unaligned();
						v389 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v388);
						(((v389.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v392 = (((v303 as u64)) as *const u32).read_unaligned();
						v393 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v392);
						(((v393.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v396 = (((v303 as u64)) as *const u32).read_unaligned();
						v397 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v396);
						(((v397.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v400 = (((v303 as u64)) as *const u32).read_unaligned();
						v401 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v400);
						(((v401.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v404 = (((v303 as u64)) as *const u32).read_unaligned();
						v405 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v404);
						(((v405.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v408 = (((v303 as u64)) as *const u32).read_unaligned();
						v409 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v408);
						(((v409.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v412 = (((v303 as u64)) as *const u32).read_unaligned();
						v413 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v412);
						(((v413.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v416 = (((v303 as u64)) as *const u32).read_unaligned();
						v417 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v416);
						(((v417.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v420 = (((v303 as u64)) as *const u32).read_unaligned();
						v421 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v420);
						(((v421.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v424 = (((v303 as u64)) as *const u32).read_unaligned();
						v425 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v424);
						(((v425.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v428 = (((v303 as u64)) as *const u32).read_unaligned();
						v429 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v428);
						(((v429.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v432 = (((v303 as u64)) as *const u32).read_unaligned();
						v433 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v432);
						v434 = (((v303 as u64)) as *const u32).read_unaligned();
						v435 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v150, v106, v434);
						v437 = (((v435.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v150, v433, v437);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v441 = (((v153 as u64)) as *const u32).read_unaligned();
					if ((((v441.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v446 = v115.wrapping_add(24u64);
						v447 = (((v446 as u64)) as *const u32).read_unaligned();
						v448 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v447);
						(((v448.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v451 = (((v446 as u64)) as *const u32).read_unaligned();
						v452 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v451);
						(((v452.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v455 = (((v446 as u64)) as *const u32).read_unaligned();
						v456 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v455);
						(((v456.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v459 = (((v446 as u64)) as *const u32).read_unaligned();
						v460 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v459);
						(((v460.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v463 = (((v446 as u64)) as *const u32).read_unaligned();
						v464 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v463);
						(((v464.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v467 = (((v446 as u64)) as *const u32).read_unaligned();
						v468 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v467);
						(((v468.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v471 = (((v446 as u64)) as *const u32).read_unaligned();
						v472 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v471);
						(((v472.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v475 = (((v446 as u64)) as *const u32).read_unaligned();
						v476 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v475);
						(((v476.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v479 = (((v446 as u64)) as *const u32).read_unaligned();
						v480 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v479);
						(((v480.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v483 = (((v446 as u64)) as *const u32).read_unaligned();
						v484 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v483);
						(((v484.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v487 = (((v446 as u64)) as *const u32).read_unaligned();
						v488 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v487);
						(((v488.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v491 = (((v446 as u64)) as *const u32).read_unaligned();
						v492 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v491);
						(((v492.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v495 = (((v446 as u64)) as *const u32).read_unaligned();
						v496 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v495);
						(((v496.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v499 = (((v446 as u64)) as *const u32).read_unaligned();
						v500 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v499);
						(((v500.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v503 = (((v446 as u64)) as *const u32).read_unaligned();
						v504 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v503);
						(((v504.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v507 = (((v446 as u64)) as *const u32).read_unaligned();
						v508 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v507);
						(((v508.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v511 = (((v446 as u64)) as *const u32).read_unaligned();
						v512 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v511);
						(((v512.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v515 = (((v446 as u64)) as *const u32).read_unaligned();
						v516 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v515);
						(((v516.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v519 = (((v446 as u64)) as *const u32).read_unaligned();
						v520 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v519);
						(((v520.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v523 = (((v446 as u64)) as *const u32).read_unaligned();
						v524 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v523);
						(((v524.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v527 = (((v446 as u64)) as *const u32).read_unaligned();
						v528 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v527);
						(((v528.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v531 = (((v446 as u64)) as *const u32).read_unaligned();
						v532 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v531);
						(((v532.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v535 = (((v446 as u64)) as *const u32).read_unaligned();
						v536 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v535);
						(((v536.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v539 = (((v446 as u64)) as *const u32).read_unaligned();
						v540 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v539);
						(((v540.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v543 = (((v446 as u64)) as *const u32).read_unaligned();
						v544 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v543);
						(((v544.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v547 = (((v446 as u64)) as *const u32).read_unaligned();
						v548 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v547);
						(((v548.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v551 = (((v446 as u64)) as *const u32).read_unaligned();
						v552 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v551);
						(((v552.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v555 = (((v446 as u64)) as *const u32).read_unaligned();
						v556 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v555);
						(((v556.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v559 = (((v446 as u64)) as *const u32).read_unaligned();
						v560 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v559);
						(((v560.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v563 = (((v446 as u64)) as *const u32).read_unaligned();
						v564 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v563);
						(((v564.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v567 = (((v446 as u64)) as *const u32).read_unaligned();
						v568 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v567);
						(((v568.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v571 = (((v446 as u64)) as *const u32).read_unaligned();
						v572 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v571);
						(((v572.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v575 = (((v446 as u64)) as *const u32).read_unaligned();
						v576 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v575);
						v577 = (((v446 as u64)) as *const u32).read_unaligned();
						v578 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v150, v106, v577);
						v580 = (((v578.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v150, v576, v580);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v584 = (((v153 as u64)) as *const u32).read_unaligned();
					if ((((v584.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v589 = v115.wrapping_add(28u64);
						v590 = (((v589 as u64)) as *const u32).read_unaligned();
						v591 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v590);
						(((v591.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v594 = (((v589 as u64)) as *const u32).read_unaligned();
						v595 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v594);
						(((v595.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v598 = (((v589 as u64)) as *const u32).read_unaligned();
						v599 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v598);
						(((v599.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v602 = (((v589 as u64)) as *const u32).read_unaligned();
						v603 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v602);
						(((v603.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v606 = (((v589 as u64)) as *const u32).read_unaligned();
						v607 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v606);
						(((v607.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v610 = (((v589 as u64)) as *const u32).read_unaligned();
						v611 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v610);
						(((v611.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v614 = (((v589 as u64)) as *const u32).read_unaligned();
						v615 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v614);
						(((v615.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v618 = (((v589 as u64)) as *const u32).read_unaligned();
						v619 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v618);
						(((v619.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v622 = (((v589 as u64)) as *const u32).read_unaligned();
						v623 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v622);
						(((v623.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v626 = (((v589 as u64)) as *const u32).read_unaligned();
						v627 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v626);
						(((v627.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v630 = (((v589 as u64)) as *const u32).read_unaligned();
						v631 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v630);
						(((v631.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v634 = (((v589 as u64)) as *const u32).read_unaligned();
						v635 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v634);
						(((v635.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v638 = (((v589 as u64)) as *const u32).read_unaligned();
						v639 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v638);
						(((v639.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v642 = (((v589 as u64)) as *const u32).read_unaligned();
						v643 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v642);
						(((v643.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v646 = (((v589 as u64)) as *const u32).read_unaligned();
						v647 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v646);
						(((v647.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v650 = (((v589 as u64)) as *const u32).read_unaligned();
						v651 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v650);
						(((v651.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v654 = (((v589 as u64)) as *const u32).read_unaligned();
						v655 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v654);
						(((v655.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v658 = (((v589 as u64)) as *const u32).read_unaligned();
						v659 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v658);
						(((v659.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v662 = (((v589 as u64)) as *const u32).read_unaligned();
						v663 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v662);
						(((v663.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v666 = (((v589 as u64)) as *const u32).read_unaligned();
						v667 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v666);
						(((v667.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v670 = (((v589 as u64)) as *const u32).read_unaligned();
						v671 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v670);
						(((v671.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v674 = (((v589 as u64)) as *const u32).read_unaligned();
						v675 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v674);
						(((v675.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v678 = (((v589 as u64)) as *const u32).read_unaligned();
						v679 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v678);
						(((v679.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v682 = (((v589 as u64)) as *const u32).read_unaligned();
						v683 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v682);
						(((v683.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v686 = (((v589 as u64)) as *const u32).read_unaligned();
						v687 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v686);
						(((v687.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v690 = (((v589 as u64)) as *const u32).read_unaligned();
						v691 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v690);
						(((v691.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v694 = (((v589 as u64)) as *const u32).read_unaligned();
						v695 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v694);
						(((v695.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v698 = (((v589 as u64)) as *const u32).read_unaligned();
						v699 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v698);
						(((v699.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v702 = (((v589 as u64)) as *const u32).read_unaligned();
						v703 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v702);
						(((v703.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v706 = (((v589 as u64)) as *const u32).read_unaligned();
						v707 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v706);
						(((v707.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v710 = (((v589 as u64)) as *const u32).read_unaligned();
						v711 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v710);
						(((v711.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v714 = (((v589 as u64)) as *const u32).read_unaligned();
						v715 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v714);
						(((v715.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v718 = (((v589 as u64)) as *const u32).read_unaligned();
						v719 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v718);
						v720 = (((v589 as u64)) as *const u32).read_unaligned();
						v721 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v150, v106, v720);
						v723 = (((v721.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v150, v719, v723);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v727 = (((v153 as u64)) as *const u32).read_unaligned();
					if ((((v727.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v732 = v115.wrapping_add(32u64);
						v733 = (((v732 as u64)) as *const u32).read_unaligned();
						v734 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v733);
						(((v734.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v737 = (((v732 as u64)) as *const u32).read_unaligned();
						v738 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v737);
						(((v738.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v741 = (((v732 as u64)) as *const u32).read_unaligned();
						v742 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v741);
						(((v742.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v745 = (((v732 as u64)) as *const u32).read_unaligned();
						v746 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v745);
						(((v746.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v749 = (((v732 as u64)) as *const u32).read_unaligned();
						v750 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v749);
						(((v750.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v753 = (((v732 as u64)) as *const u32).read_unaligned();
						v754 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v753);
						(((v754.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v757 = (((v732 as u64)) as *const u32).read_unaligned();
						v758 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v757);
						(((v758.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v761 = (((v732 as u64)) as *const u32).read_unaligned();
						v762 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v761);
						(((v762.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v765 = (((v732 as u64)) as *const u32).read_unaligned();
						v766 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v765);
						(((v766.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v769 = (((v732 as u64)) as *const u32).read_unaligned();
						v770 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v769);
						(((v770.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v773 = (((v732 as u64)) as *const u32).read_unaligned();
						v774 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v773);
						(((v774.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v777 = (((v732 as u64)) as *const u32).read_unaligned();
						v778 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v777);
						(((v778.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v781 = (((v732 as u64)) as *const u32).read_unaligned();
						v782 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v781);
						(((v782.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v785 = (((v732 as u64)) as *const u32).read_unaligned();
						v786 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v785);
						(((v786.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v789 = (((v732 as u64)) as *const u32).read_unaligned();
						v790 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v789);
						(((v790.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v793 = (((v732 as u64)) as *const u32).read_unaligned();
						v794 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v793);
						(((v794.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v797 = (((v732 as u64)) as *const u32).read_unaligned();
						v798 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v797);
						(((v798.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v801 = (((v732 as u64)) as *const u32).read_unaligned();
						v802 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v801);
						(((v802.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v805 = (((v732 as u64)) as *const u32).read_unaligned();
						v806 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v805);
						(((v806.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v809 = (((v732 as u64)) as *const u32).read_unaligned();
						v810 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v809);
						(((v810.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v813 = (((v732 as u64)) as *const u32).read_unaligned();
						v814 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v813);
						(((v814.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v817 = (((v732 as u64)) as *const u32).read_unaligned();
						v818 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v817);
						(((v818.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v821 = (((v732 as u64)) as *const u32).read_unaligned();
						v822 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v821);
						(((v822.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v825 = (((v732 as u64)) as *const u32).read_unaligned();
						v826 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v825);
						(((v826.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v829 = (((v732 as u64)) as *const u32).read_unaligned();
						v830 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v829);
						(((v830.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v833 = (((v732 as u64)) as *const u32).read_unaligned();
						v834 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v833);
						(((v834.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v837 = (((v732 as u64)) as *const u32).read_unaligned();
						v838 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v837);
						(((v838.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v841 = (((v732 as u64)) as *const u32).read_unaligned();
						v842 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v841);
						(((v842.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v845 = (((v732 as u64)) as *const u32).read_unaligned();
						v846 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v845);
						(((v846.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v849 = (((v732 as u64)) as *const u32).read_unaligned();
						v850 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v849);
						(((v850.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v853 = (((v732 as u64)) as *const u32).read_unaligned();
						v854 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v853);
						(((v854.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v857 = (((v732 as u64)) as *const u32).read_unaligned();
						v858 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v857);
						(((v858.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v861 = (((v732 as u64)) as *const u32).read_unaligned();
						v862 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v861);
						v863 = (((v732 as u64)) as *const u32).read_unaligned();
						v864 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v150, v106, v863);
						v866 = (((v864.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v150, v862, v866);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v870 = (((v153 as u64)) as *const u32).read_unaligned();
					if ((((v870.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v875 = v115.wrapping_add(36u64);
						v876 = (((v875 as u64)) as *const u32).read_unaligned();
						v877 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v876);
						(((v877.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v880 = (((v875 as u64)) as *const u32).read_unaligned();
						v881 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v880);
						(((v881.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v884 = (((v875 as u64)) as *const u32).read_unaligned();
						v885 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v884);
						(((v885.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v888 = (((v875 as u64)) as *const u32).read_unaligned();
						v889 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v888);
						(((v889.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v892 = (((v875 as u64)) as *const u32).read_unaligned();
						v893 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v892);
						(((v893.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v896 = (((v875 as u64)) as *const u32).read_unaligned();
						v897 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v896);
						(((v897.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v900 = (((v875 as u64)) as *const u32).read_unaligned();
						v901 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v900);
						(((v901.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v904 = (((v875 as u64)) as *const u32).read_unaligned();
						v905 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v904);
						(((v905.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v908 = (((v875 as u64)) as *const u32).read_unaligned();
						v909 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v908);
						(((v909.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v912 = (((v875 as u64)) as *const u32).read_unaligned();
						v913 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v912);
						(((v913.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v916 = (((v875 as u64)) as *const u32).read_unaligned();
						v917 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v916);
						(((v917.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v920 = (((v875 as u64)) as *const u32).read_unaligned();
						v921 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v920);
						(((v921.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v924 = (((v875 as u64)) as *const u32).read_unaligned();
						v925 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v924);
						(((v925.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v928 = (((v875 as u64)) as *const u32).read_unaligned();
						v929 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v928);
						(((v929.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v932 = (((v875 as u64)) as *const u32).read_unaligned();
						v933 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v932);
						(((v933.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v936 = (((v875 as u64)) as *const u32).read_unaligned();
						v937 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v936);
						(((v937.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v940 = (((v875 as u64)) as *const u32).read_unaligned();
						v941 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v940);
						(((v941.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v944 = (((v875 as u64)) as *const u32).read_unaligned();
						v945 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v944);
						(((v945.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v948 = (((v875 as u64)) as *const u32).read_unaligned();
						v949 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v948);
						(((v949.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v952 = (((v875 as u64)) as *const u32).read_unaligned();
						v953 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v952);
						(((v953.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v956 = (((v875 as u64)) as *const u32).read_unaligned();
						v957 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v956);
						(((v957.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v960 = (((v875 as u64)) as *const u32).read_unaligned();
						v961 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v960);
						(((v961.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v964 = (((v875 as u64)) as *const u32).read_unaligned();
						v965 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v964);
						(((v965.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v968 = (((v875 as u64)) as *const u32).read_unaligned();
						v969 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v968);
						(((v969.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v972 = (((v875 as u64)) as *const u32).read_unaligned();
						v973 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v972);
						(((v973.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v976 = (((v875 as u64)) as *const u32).read_unaligned();
						v977 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v976);
						(((v977.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v980 = (((v875 as u64)) as *const u32).read_unaligned();
						v981 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v980);
						(((v981.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v984 = (((v875 as u64)) as *const u32).read_unaligned();
						v985 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v984);
						(((v985.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v988 = (((v875 as u64)) as *const u32).read_unaligned();
						v989 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v988);
						(((v989.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v992 = (((v875 as u64)) as *const u32).read_unaligned();
						v993 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v992);
						(((v993.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v996 = (((v875 as u64)) as *const u32).read_unaligned();
						v997 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v996);
						(((v997.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1000 = (((v875 as u64)) as *const u32).read_unaligned();
						v1001 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1000);
						(((v1001.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1004 = (((v875 as u64)) as *const u32).read_unaligned();
						v1005 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1004);
						v1006 = (((v875 as u64)) as *const u32).read_unaligned();
						v1007 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v150, v106, v1006);
						v1009 = (((v1007.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v150, v1005, v1009);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1013 = (((v153 as u64)) as *const u32).read_unaligned();
					if ((((v1013.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1018 = v115.wrapping_add(40u64);
						v1019 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1020 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1019);
						(((v1020.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1023 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1024 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1023);
						(((v1024.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1027 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1028 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1027);
						(((v1028.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1031 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1032 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1031);
						(((v1032.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1035 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1036 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1035);
						(((v1036.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1039 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1040 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1039);
						(((v1040.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1043 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1044 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1043);
						(((v1044.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1047 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1048 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1047);
						(((v1048.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1051 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1052 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1051);
						(((v1052.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1055 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1056 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1055);
						(((v1056.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1059 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1060 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1059);
						(((v1060.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1063 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1064 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1063);
						(((v1064.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1067 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1068 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1067);
						(((v1068.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1071 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1072 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1071);
						(((v1072.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1075 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1076 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1075);
						(((v1076.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1079 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1080 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1079);
						(((v1080.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1083 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1084 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1083);
						(((v1084.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1087 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1088 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1087);
						(((v1088.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1091 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1092 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1091);
						(((v1092.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1095 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1096 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1095);
						(((v1096.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1099 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1100 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1099);
						(((v1100.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1103 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1104 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1103);
						(((v1104.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1107 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1108 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1107);
						(((v1108.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1111 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1112 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1111);
						(((v1112.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1115 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1116 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1115);
						(((v1116.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1119 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1120 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1119);
						(((v1120.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1123 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1124 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1123);
						(((v1124.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1127 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1128 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1127);
						(((v1128.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1131 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1132 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1131);
						(((v1132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1135 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1136 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1135);
						(((v1136.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1139 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1140 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1139);
						(((v1140.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1143 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1144 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1143);
						(((v1144.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1147 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1148 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1147);
						v1149 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1150 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v150, v106, v1149);
						v1152 = (((v1150.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v150, v1148, v1152);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b33: {
					v1156 = (((v153 as u64)) as *const u32).read_unaligned();
					if ((((v1156.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
						v1161 = v115.wrapping_add(44u64);
						v1162 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1163 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1162);
						(((v1163.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1166 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1167 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1166);
						(((v1167.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1170 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1171 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1170);
						(((v1171.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1174 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1175 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1174);
						(((v1175.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1178 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1179 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1178);
						(((v1179.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1182 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1183 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1182);
						(((v1183.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1186 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1187 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1186);
						(((v1187.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1190 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1191 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1190);
						(((v1191.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1194 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1195 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1194);
						(((v1195.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1198 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1199 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1198);
						(((v1199.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1202 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1203 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1202);
						(((v1203.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1206 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1207 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1206);
						(((v1207.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1210 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1211 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1210);
						(((v1211.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1214 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1215 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1214);
						(((v1215.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1218 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1219 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1218);
						(((v1219.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1222 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1223 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1222);
						(((v1223.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1226 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1227 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1226);
						(((v1227.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1230 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1231 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1230);
						(((v1231.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1234 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1235 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1234);
						(((v1235.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1238 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1239 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1238);
						(((v1239.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1242 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1243 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1242);
						(((v1243.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1246 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1247 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1246);
						(((v1247.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1250 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1251 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1250);
						(((v1251.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1254 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1255 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1254);
						(((v1255.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1258 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1259 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1258);
						(((v1259.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1262 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1263 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1262);
						(((v1263.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1266 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1267 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1266);
						(((v1267.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1270 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1271 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1270);
						(((v1271.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1274 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1275 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1274);
						(((v1275.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1278 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1279 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1278);
						(((v1279.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1282 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1283 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1282);
						(((v1283.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1286 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1287 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1286);
						(((v1287.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1290 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1291 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1290);
						v1292 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1293 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v150, v106, v1292);
						v1295 = (((v1293.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v150, v1291, v1295);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1299 = (((v153 as u64)) as *const u32).read_unaligned();
				if ((((v1299.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
					v1304 = v115.wrapping_add(48u64);
					v1305 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1306 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1305);
					(((v1306.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v1309 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1310 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1309);
					(((v1310.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1313 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1314 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1313);
					(((v1314.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1317 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1318 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1317);
					(((v1318.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1321 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1322 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1321);
					(((v1322.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1325 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1326 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1325);
					(((v1326.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1329 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1330 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1329);
					(((v1330.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1333 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1334 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1333);
					(((v1334.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1337 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1338 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1337);
					(((v1338.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1341 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1342 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1341);
					(((v1342.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1345 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1346 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1345);
					(((v1346.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1349 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1350 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1349);
					(((v1350.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1353 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1354 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1353);
					(((v1354.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v1357 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1358 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1357);
					(((v1358.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v1361 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1362 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1361);
					(((v1362.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1365 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1366 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1365);
					(((v1366.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1369 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1370 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1369);
					(((v1370.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1373 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1374 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1373);
					(((v1374.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1377 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1378 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1377);
					(((v1378.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1381 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1382 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1381);
					(((v1382.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1385 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1386 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1385);
					(((v1386.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1389 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1390 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1389);
					(((v1390.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1393 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1394 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1393);
					(((v1394.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1397 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1398 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1397);
					(((v1398.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1401 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1402 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1401);
					(((v1402.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1405 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1406 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1405);
					(((v1406.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1409 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1410 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1409);
					(((v1410.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1413 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1414 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1413);
					(((v1414.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1417 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1418 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1417);
					(((v1418.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1421 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1422 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1421);
					(((v1422.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1425 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1426 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1425);
					(((v1426.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1429 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1430 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1429);
					(((v1430.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1433 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1434 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v150, v98, v1433);
					v1435 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1436 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v150, v106, v1435);
					v1438 = (((v1436.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v150, v1434, v1438);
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

/// `house_adds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i569a6dffeb882f0f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v96: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v102: bool;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v91: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: bool;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v83: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v176: R<1>;
	let mut v144: i64;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v170: u32;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v210: bool;
	let mut v162: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v232: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v267: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b21: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b21;
									} else {
										v78 = v42;
										break 'b21;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b14: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
				'l13: loop {
					'b24: {
						v102 = any(&v98);
						if v102 {
							v110 = clt_r(splat(v99 as u32), a3);
							v111 = and_r(v98, v110);
							v112 = any(&v111);
							if v112 {
								'b34: {
									v116 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v122 = (((a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v123 = (v122 > (0i64 as i32));
									if v112 {
										(v126, v127, v128) = (v111, splat(if v123 { u32::MAX } else { 0 }), 0u32);
										'l33: loop {
											'b45: {
												v129 = v127;
												v130 = and_r(v126, v129);
												v131 = any(&v130);
												if v131 {
													v144 = ib5053ce2072de78e(cx, fp.wrapping_add(31744), v130, a2, v99, v128);
													v146 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v147 = 8u32.wrapping_mul(v128);
													v148 = add_r(v146, splat(v147 as u32));
													v151 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v148), 1);
													v154 = bsl_r(v130, eq64(splat64(v144 as u64), v151), v127);
													v157 = v154;
													break 'b45;
												} else {
													v157 = v127;
													break 'b45;
												}
											}
											v158 = bsl_r(v126, v157, v127);
											v159 = bic_r(v126, v100);
											v160 = any(&v159);
											if v160 {
												v162 = v128.wrapping_add(1u32);
												if v160 {
													if ((v162 < 4u32)) {
														(v126, v127, v128) = (v159, v158, v162);
														continue 'l33;
													} else {
														v133 = v158;
														break 'b34;
													}
												} else {
													v133 = v158;
													break 'b34;
												}
											} else {
												v133 = v158;
												break 'b34;
											}
										}
									} else {
										v133 = splat(if v123 { u32::MAX } else { 0 });
										break 'b34;
									}
								}
								v134 = bic_r(v111, v100);
								v135 = v133;
								v136 = and_r(v134, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v101);
								v138 = orr_r(v100, v136);
								v139 = bic_r(v111, v138);
								v140 = any(&v139);
								if v140 {
									v170 = v99.wrapping_add(1u32);
									(v98, v99, v100, v101) = (v139, v170, v138, v137);
									continue 'l13;
								} else {
									(v104, v105) = (v138, v137);
									break 'b24;
								}
							} else {
								(v104, v105) = (v100, v101);
								break 'b24;
							}
						} else {
							(v104, v105) = (v100, v101);
							break 'b24;
						}
					}
					v106 = bic_r(v30, v104);
					v107 = any(&v106);
					if v107 {
						if ((a4 == 4294967295u32)) {
							v176 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v105);
							v96 = v176;
							break 'b14;
						} else {
							if v107 {
								v179 = fla((fp as u64).wrapping_add(6912), 368);
								v181 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v182 = add_r(v181, splat(0u32 as u32));
								v185 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v182), 1);
								v186 = v185;
								v187 = (fp as u64).wrapping_add(38144);
								v188 = (fp as u64).wrapping_add(91648);
								i3ca1345d6d0bad49(cx, fp.wrapping_add(73728), v106, a0, a4, v187.wrapping_sub(v188));
								v191 = fla((fp as u64).wrapping_add(38448), 368);
								stj_u32(v106, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
								v193 = fla((fp as u64).wrapping_add(38424), 368);
								stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
								v195 = fla((fp as u64).wrapping_add(38408), 368);
								stj_u64(v106, v186, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
								v197 = fla((fp as u64).wrapping_add(38144), 368);
								v198 = fla((fp as u64).wrapping_add(61952), 4);
								v200 = fla((fp as u64).wrapping_add(18688), 4);
								cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(38144), &v106, 368);
								v203 = i6762f5695dc5b91b(cx, fp.wrapping_add(31744), v106, v179);
								(v206, v207, v208, v209) = (v106, v203, v104, v105);
								'l46: loop {
									'b55: {
										v210 = any(&v206);
										if v210 {
											v218 = cne_r(v207, splat(4294967295u32 as u32));
											v219 = and_r(v206, v218);
											v220 = any(&v219);
											if v220 {
												'b61: {
													if v220 {
														(v225, v226, v227) = (v219, splat(if true { u32::MAX } else { 0 }), 1u32);
														'l60: loop {
															'b66: {
																v228 = v226;
																v229 = and_r(v225, v228);
																v230 = any(&v229);
																if v230 {
																	v243 = i93d4b83cbc554c13(cx, fp.wrapping_add(31744), v229, a0, a4, v207, v227);
																	v244 = 8u32.wrapping_mul(v227);
																	v245 = add_r(v181, splat(v244 as u32));
																	v248 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v229, v245), 1);
																	v251 = bsl_r(v229, eq64(v243, v248), v226);
																	v254 = v251;
																	break 'b66;
																} else {
																	v254 = v226;
																	break 'b66;
																}
															}
															v255 = bsl_r(v225, v254, v226);
															v256 = bic_r(v225, v208);
															v257 = any(&v256);
															if v257 {
																v259 = v227.wrapping_add(1u32);
																if v257 {
																	if ((v259 < 4u32)) {
																		(v225, v226, v227) = (v256, v255, v259);
																		continue 'l60;
																	} else {
																		v232 = v255;
																		break 'b61;
																	}
																} else {
																	v232 = v255;
																	break 'b61;
																}
															} else {
																v232 = v255;
																break 'b61;
															}
														}
													} else {
														v232 = splat(if true { u32::MAX } else { 0 });
														break 'b61;
													}
												}
												v233 = bic_r(v219, v208);
												v234 = v232;
												v235 = and_r(v233, v234);
												v236 = bsl_r(v235, splat(if false { u32::MAX } else { 0 }), v209);
												v237 = orr_r(v208, v235);
												v238 = bic_r(v219, v237);
												v239 = any(&v238);
												if v239 {
													v267 = i6762f5695dc5b91b(cx, fp.wrapping_add(31744), v238, v179);
													(v206, v207, v208, v209) = (v238, v267, v237, v236);
													continue 'l46;
												} else {
													(v212, v213) = (v237, v236);
													break 'b55;
												}
											} else {
												(v212, v213) = (v208, v209);
												break 'b55;
											}
										} else {
											(v212, v213) = (v208, v209);
											break 'b55;
										}
									}
									v214 = bic_r(v106, v212);
									v215 = bsl_r(v214, splat(if true { u32::MAX } else { 0 }), v213);
									v96 = v215;
									break 'b14;
								}
							} else {
								v96 = v105;
								break 'b14;
							}
						}
					} else {
						v96 = v105;
						break 'b14;
					}
				}
			} else {
				v96 = v29;
				break 'b14;
			}
		}
		return v96;
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i569a7bd6448ccb4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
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
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i7ac01739066d12aa(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i690f5e3bb68405e0(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = iff8aaf5e1644254b(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = ie708bbf586f20446(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = i70938f3604bd8b54(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `ord_a0`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i572424a6c4b87f35(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v18: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `rr_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57350167462309ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: u64) {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	v1 = k;
	v11 = fla((fp as u64).wrapping_add(1792), 176);
	stj_u64(v1, add64(a0, a1), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 176)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 176);
	stj_u64(v1, add64(a2, a3), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 176)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 176);
	stj_u64(v1, a5, |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 176)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 176);
	stj_u64(v1, a6, |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 176)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 176)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 176);
	i2331cefc9fb9aaf0(cx, fp.wrapping_add(13312), v1, v25, a4, add64(v11, splat64(40u64 as u64)));
	v28 = fla((fp as u64).wrapping_add(7680), 176);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 176);
	return ;
}

/// `order_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5757e87405b1e1ae(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v156: u64;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: u64;
	let mut v163: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v192: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(51712);
	ic086693179f2f1dc(cx, fp.wrapping_add(34816), v5, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v5) & 15] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = if762121b01fc084b(cx, fp.wrapping_add(34816), v5, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = id2ad57e00e046617(cx, fp.wrapping_add(34816), v5, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v52) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(16u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				v107 = (fp as u64).wrapping_add(19968);
				v108 = (fp as u64).wrapping_add(49152);
				v109 = v107.wrapping_sub(v108);
				i3cf4d3fbc43d0be4(cx, fp.wrapping_add(34816), v104, v54, v69, v72, v109);
				v112 = (((v69.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v113 = icf4e1a1928d3c175(cx, fp.wrapping_add(34816), v104, v54, v112);
				v114 = fla((fp as u64).wrapping_add(20100), 144);
				v115 = ld_u32(((fp as u64).wrapping_add(20100)) as *const u8, iota(0), 144);
				v116 = fla((fp as u64).wrapping_add(20076), 144);
				v117 = ld_u32(((fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
				v119 = add_r(v115, mul_r(splat(4u32 as u32), v117));
				v120 = i502cb522647f96a2(cx, fp.wrapping_add(34816), v104, v113);
				v123 = i8cbe686790887801(cx, fp.wrapping_add(34816), v104, v80, 1u32, cat_w(add_r(v119, splat(v120 as u32)), R([vdupq_n_u32(0); 1])));
				v125 = ceq_r(v123, R([vdupq_n_u32(0); 1]));
				v126 = and_r(v104, v125);
				v127 = orr_r(v103, v126);
				v128 = bic_r(v104, v127);
				v129 = any(&v128);
				if v129 {
					'b15: {
						i986af74e700dd554(cx, fp.wrapping_add(34816), v128, v113);
						i3cf4d3fbc43d0be4(cx, fp.wrapping_add(34816), v128, v54, v69, v72, v109);
						v134 = fla((fp as u64).wrapping_add(20084), 144);
						v135 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
						v137 = add64(splat64(v113 as u64), cat_w(v135, R([vdupq_n_u32(0); 1])));
						v138 = fla((fp as u64).wrapping_add(20072), 144);
						v139 = ld_u32(((fp as u64).wrapping_add(20072)) as *const u8, iota(0), 144);
						stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v135, 1, v128, v139);
						v141 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
						v142 = add_r(v141, splat(4u32 as u32));
						v144 = add64(splat64(v113 as u64), cat_w(v142, R([vdupq_n_u32(0); 1])));
						v145 = fla((fp as u64).wrapping_add(20064), 144);
						v146 = ld_u32(((fp as u64).wrapping_add(20064)) as *const u8, iota(0), 144);
						stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v142, 1, v128, v146);
						if v129 {
							v150 = 0u32;
							'l14: loop {
								v151 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
								v154 = add64(add64(splat64(v113 as u64), cat_w(v151, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v156 = (2u32.wrapping_mul(v150) as u64);
								v157 = add64(v154, splat64(v156 as u64));
								v158 = fla((fp as u64).wrapping_add(19968), 144);
								v159 = add64(v158, splat64(80u64 as u64));
								v161 = ((v150 as u64)).wrapping_mul(4u64);
								v163 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(80u64).wrapping_add((v161 as u64))) as *const u8, iota(0), 144);
								{ let i = words1(v151); stj_u16(v128, and_r(v163, splat(0xffff)), |j| ((0u64.wrapping_add((v113 as u64)).wrapping_add(8u64).wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v129 {
									v192 = v150.wrapping_add(1u32);
									if v129 {
										if ((v192 < 4u32)) {
											v150 = v192;
											continue 'l14;
										} else {
											break 'b15;
										}
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							}
						} else {
							break 'b15;
						}
					}
					v167 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v168 = add_r(v167, splat(24u32 as u32));
					v170 = add64(splat64(v113 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
					v171 = ld_u32(((fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v168, 1, v128, v171);
					v173 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v174 = add_r(v173, splat(28u32 as u32));
					v176 = add64(splat64(v113 as u64), cat_w(v174, R([vdupq_n_u32(0); 1])));
					v177 = fla((fp as u64).wrapping_add(20080), 144);
					v178 = ld_u32(((fp as u64).wrapping_add(20080)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v174, 1, v128, v178);
					v180 = fla((fp as u64).wrapping_add(20096), 144);
					v181 = ld_u32(((fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v181, 1, v128, splat(64u32 as u32));
					v185 = add_r(v181, splat(4u32 as u32));
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v185, 1, v128, splat(0u32 as u32));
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

/// `ch_item_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5759589b4c7557a8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v56: u32;
	let mut v61: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v23 = (((a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39) = (v29, v14, 0u32, v18);
			'l3: loop {
				'b10: {
					'b9: {
						v43 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v43 == a3)) {
							v56 = (((a0.wrapping_add(((v36.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v56 & 255u32)) == 255u32)) {
								v61 = orr_r(v37, v3);
								(v73, v74, v75) = (v61, v36, true);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v67 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v71 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
					(v73, v74, v75) = (v37, v71, v39);
					break 'b10;
				}
				v76 = bic_r(v3, v73);
				v77 = any(&v76);
				if v77 {
					v79 = v38.wrapping_add(1u32);
					if v77 {
						if ((v79 < v33)) {
							(v36, v37, v38, v39) = (v74, v73, v79, v75);
							continue 'l3;
						} else {
							(v46, v47) = (v73, v75);
							break 'b4;
						}
					} else {
						(v46, v47) = (v73, v75);
						break 'b4;
					}
				} else {
					(v46, v47) = (v73, v75);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v14, v18);
			break 'b4;
		}
	}
	v48 = bic_r(v3, v46);
	return (if any(&v48) { false } else { v47 });
}

