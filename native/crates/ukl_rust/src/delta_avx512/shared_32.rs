//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i701fa9927f58d275(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v41, v98.wrapping_sub(v99));
	v102 = fla((fp as u64).wrapping_add(7936), 176);
	v103 = (l64(v102)[first(&v41) & 15] as u64);
	core::ptr::copy((v103 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v106 = (((v98.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v107 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v41, a27);
	if ((v107 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v111 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v41, v107);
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
						v162 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v161);
						(((v162.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v165 = (((v160 as u64)) as *const u32).read_unaligned();
						v166 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v165);
						(((v166.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v169 = (((v160 as u64)) as *const u32).read_unaligned();
						v170 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v169);
						(((v170.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v173 = (((v160 as u64)) as *const u32).read_unaligned();
						v174 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v173);
						(((v174.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v177 = (((v160 as u64)) as *const u32).read_unaligned();
						v178 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v177);
						(((v178.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v181 = (((v160 as u64)) as *const u32).read_unaligned();
						v182 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v181);
						(((v182.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v185 = (((v160 as u64)) as *const u32).read_unaligned();
						v186 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v185);
						(((v186.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v189 = (((v160 as u64)) as *const u32).read_unaligned();
						v190 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v189);
						(((v190.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v193 = (((v160 as u64)) as *const u32).read_unaligned();
						v194 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v193);
						(((v194.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v197 = (((v160 as u64)) as *const u32).read_unaligned();
						v198 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v197);
						(((v198.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v201 = (((v160 as u64)) as *const u32).read_unaligned();
						v202 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v201);
						(((v202.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v205 = (((v160 as u64)) as *const u32).read_unaligned();
						v206 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v205);
						(((v206.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v209 = (((v160 as u64)) as *const u32).read_unaligned();
						v210 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v209);
						(((v210.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v213 = (((v160 as u64)) as *const u32).read_unaligned();
						v214 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v213);
						(((v214.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v217 = (((v160 as u64)) as *const u32).read_unaligned();
						v218 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v217);
						(((v218.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v221 = (((v160 as u64)) as *const u32).read_unaligned();
						v222 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v221);
						(((v222.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v225 = (((v160 as u64)) as *const u32).read_unaligned();
						v226 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v225);
						(((v226.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v229 = (((v160 as u64)) as *const u32).read_unaligned();
						v230 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v229);
						(((v230.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v233 = (((v160 as u64)) as *const u32).read_unaligned();
						v234 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v233);
						(((v234.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v237 = (((v160 as u64)) as *const u32).read_unaligned();
						v238 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v237);
						(((v238.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v241 = (((v160 as u64)) as *const u32).read_unaligned();
						v242 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v241);
						(((v242.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v245 = (((v160 as u64)) as *const u32).read_unaligned();
						v246 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v245);
						(((v246.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v249 = (((v160 as u64)) as *const u32).read_unaligned();
						v250 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v249);
						(((v250.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v253 = (((v160 as u64)) as *const u32).read_unaligned();
						v254 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v253);
						(((v254.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v257 = (((v160 as u64)) as *const u32).read_unaligned();
						v258 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v257);
						(((v258.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v261 = (((v160 as u64)) as *const u32).read_unaligned();
						v262 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v261);
						(((v262.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v265 = (((v160 as u64)) as *const u32).read_unaligned();
						v266 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v265);
						(((v266.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v269 = (((v160 as u64)) as *const u32).read_unaligned();
						v270 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v269);
						(((v270.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v273 = (((v160 as u64)) as *const u32).read_unaligned();
						v274 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v273);
						(((v274.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v277 = (((v160 as u64)) as *const u32).read_unaligned();
						v278 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v277);
						(((v278.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v281 = (((v160 as u64)) as *const u32).read_unaligned();
						v282 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v281);
						(((v282.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v285 = (((v160 as u64)) as *const u32).read_unaligned();
						v286 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v285);
						(((v286.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v289 = (((v160 as u64)) as *const u32).read_unaligned();
						v290 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v289);
						v291 = (((v160 as u64)) as *const u32).read_unaligned();
						v292 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v150, v106, v291);
						v294 = (((v292.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v150, v290, v294);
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
						v305 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v304);
						(((v305.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v308 = (((v303 as u64)) as *const u32).read_unaligned();
						v309 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v308);
						(((v309.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v312 = (((v303 as u64)) as *const u32).read_unaligned();
						v313 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v312);
						(((v313.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v316 = (((v303 as u64)) as *const u32).read_unaligned();
						v317 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v316);
						(((v317.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v320 = (((v303 as u64)) as *const u32).read_unaligned();
						v321 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v320);
						(((v321.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v324 = (((v303 as u64)) as *const u32).read_unaligned();
						v325 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v324);
						(((v325.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v328 = (((v303 as u64)) as *const u32).read_unaligned();
						v329 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v328);
						(((v329.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v332 = (((v303 as u64)) as *const u32).read_unaligned();
						v333 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v332);
						(((v333.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v336 = (((v303 as u64)) as *const u32).read_unaligned();
						v337 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v336);
						(((v337.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v340 = (((v303 as u64)) as *const u32).read_unaligned();
						v341 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v340);
						(((v341.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v344 = (((v303 as u64)) as *const u32).read_unaligned();
						v345 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v344);
						(((v345.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v348 = (((v303 as u64)) as *const u32).read_unaligned();
						v349 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v348);
						(((v349.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v352 = (((v303 as u64)) as *const u32).read_unaligned();
						v353 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v352);
						(((v353.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v356 = (((v303 as u64)) as *const u32).read_unaligned();
						v357 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v356);
						(((v357.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v360 = (((v303 as u64)) as *const u32).read_unaligned();
						v361 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v360);
						(((v361.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v364 = (((v303 as u64)) as *const u32).read_unaligned();
						v365 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v364);
						(((v365.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v368 = (((v303 as u64)) as *const u32).read_unaligned();
						v369 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v368);
						(((v369.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v372 = (((v303 as u64)) as *const u32).read_unaligned();
						v373 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v372);
						(((v373.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v376 = (((v303 as u64)) as *const u32).read_unaligned();
						v377 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v376);
						(((v377.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v380 = (((v303 as u64)) as *const u32).read_unaligned();
						v381 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v380);
						(((v381.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v384 = (((v303 as u64)) as *const u32).read_unaligned();
						v385 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v384);
						(((v385.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v388 = (((v303 as u64)) as *const u32).read_unaligned();
						v389 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v388);
						(((v389.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v392 = (((v303 as u64)) as *const u32).read_unaligned();
						v393 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v392);
						(((v393.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v396 = (((v303 as u64)) as *const u32).read_unaligned();
						v397 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v396);
						(((v397.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v400 = (((v303 as u64)) as *const u32).read_unaligned();
						v401 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v400);
						(((v401.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v404 = (((v303 as u64)) as *const u32).read_unaligned();
						v405 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v404);
						(((v405.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v408 = (((v303 as u64)) as *const u32).read_unaligned();
						v409 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v408);
						(((v409.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v412 = (((v303 as u64)) as *const u32).read_unaligned();
						v413 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v412);
						(((v413.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v416 = (((v303 as u64)) as *const u32).read_unaligned();
						v417 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v416);
						(((v417.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v420 = (((v303 as u64)) as *const u32).read_unaligned();
						v421 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v420);
						(((v421.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v424 = (((v303 as u64)) as *const u32).read_unaligned();
						v425 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v424);
						(((v425.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v428 = (((v303 as u64)) as *const u32).read_unaligned();
						v429 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v428);
						(((v429.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v432 = (((v303 as u64)) as *const u32).read_unaligned();
						v433 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v432);
						v434 = (((v303 as u64)) as *const u32).read_unaligned();
						v435 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v150, v106, v434);
						v437 = (((v435.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v150, v433, v437);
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
						v448 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v447);
						(((v448.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v451 = (((v446 as u64)) as *const u32).read_unaligned();
						v452 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v451);
						(((v452.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v455 = (((v446 as u64)) as *const u32).read_unaligned();
						v456 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v455);
						(((v456.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v459 = (((v446 as u64)) as *const u32).read_unaligned();
						v460 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v459);
						(((v460.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v463 = (((v446 as u64)) as *const u32).read_unaligned();
						v464 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v463);
						(((v464.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v467 = (((v446 as u64)) as *const u32).read_unaligned();
						v468 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v467);
						(((v468.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v471 = (((v446 as u64)) as *const u32).read_unaligned();
						v472 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v471);
						(((v472.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v475 = (((v446 as u64)) as *const u32).read_unaligned();
						v476 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v475);
						(((v476.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v479 = (((v446 as u64)) as *const u32).read_unaligned();
						v480 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v479);
						(((v480.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v483 = (((v446 as u64)) as *const u32).read_unaligned();
						v484 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v483);
						(((v484.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v487 = (((v446 as u64)) as *const u32).read_unaligned();
						v488 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v487);
						(((v488.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v491 = (((v446 as u64)) as *const u32).read_unaligned();
						v492 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v491);
						(((v492.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v495 = (((v446 as u64)) as *const u32).read_unaligned();
						v496 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v495);
						(((v496.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v499 = (((v446 as u64)) as *const u32).read_unaligned();
						v500 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v499);
						(((v500.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v503 = (((v446 as u64)) as *const u32).read_unaligned();
						v504 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v503);
						(((v504.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v507 = (((v446 as u64)) as *const u32).read_unaligned();
						v508 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v507);
						(((v508.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v511 = (((v446 as u64)) as *const u32).read_unaligned();
						v512 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v511);
						(((v512.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v515 = (((v446 as u64)) as *const u32).read_unaligned();
						v516 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v515);
						(((v516.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v519 = (((v446 as u64)) as *const u32).read_unaligned();
						v520 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v519);
						(((v520.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v523 = (((v446 as u64)) as *const u32).read_unaligned();
						v524 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v523);
						(((v524.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v527 = (((v446 as u64)) as *const u32).read_unaligned();
						v528 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v527);
						(((v528.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v531 = (((v446 as u64)) as *const u32).read_unaligned();
						v532 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v531);
						(((v532.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v535 = (((v446 as u64)) as *const u32).read_unaligned();
						v536 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v535);
						(((v536.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v539 = (((v446 as u64)) as *const u32).read_unaligned();
						v540 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v539);
						(((v540.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v543 = (((v446 as u64)) as *const u32).read_unaligned();
						v544 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v543);
						(((v544.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v547 = (((v446 as u64)) as *const u32).read_unaligned();
						v548 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v547);
						(((v548.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v551 = (((v446 as u64)) as *const u32).read_unaligned();
						v552 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v551);
						(((v552.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v555 = (((v446 as u64)) as *const u32).read_unaligned();
						v556 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v555);
						(((v556.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v559 = (((v446 as u64)) as *const u32).read_unaligned();
						v560 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v559);
						(((v560.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v563 = (((v446 as u64)) as *const u32).read_unaligned();
						v564 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v563);
						(((v564.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v567 = (((v446 as u64)) as *const u32).read_unaligned();
						v568 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v567);
						(((v568.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v571 = (((v446 as u64)) as *const u32).read_unaligned();
						v572 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v571);
						(((v572.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v575 = (((v446 as u64)) as *const u32).read_unaligned();
						v576 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v575);
						v577 = (((v446 as u64)) as *const u32).read_unaligned();
						v578 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v150, v106, v577);
						v580 = (((v578.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v150, v576, v580);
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
						v591 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v590);
						(((v591.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v594 = (((v589 as u64)) as *const u32).read_unaligned();
						v595 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v594);
						(((v595.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v598 = (((v589 as u64)) as *const u32).read_unaligned();
						v599 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v598);
						(((v599.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v602 = (((v589 as u64)) as *const u32).read_unaligned();
						v603 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v602);
						(((v603.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v606 = (((v589 as u64)) as *const u32).read_unaligned();
						v607 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v606);
						(((v607.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v610 = (((v589 as u64)) as *const u32).read_unaligned();
						v611 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v610);
						(((v611.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v614 = (((v589 as u64)) as *const u32).read_unaligned();
						v615 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v614);
						(((v615.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v618 = (((v589 as u64)) as *const u32).read_unaligned();
						v619 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v618);
						(((v619.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v622 = (((v589 as u64)) as *const u32).read_unaligned();
						v623 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v622);
						(((v623.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v626 = (((v589 as u64)) as *const u32).read_unaligned();
						v627 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v626);
						(((v627.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v630 = (((v589 as u64)) as *const u32).read_unaligned();
						v631 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v630);
						(((v631.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v634 = (((v589 as u64)) as *const u32).read_unaligned();
						v635 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v634);
						(((v635.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v638 = (((v589 as u64)) as *const u32).read_unaligned();
						v639 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v638);
						(((v639.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v642 = (((v589 as u64)) as *const u32).read_unaligned();
						v643 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v642);
						(((v643.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v646 = (((v589 as u64)) as *const u32).read_unaligned();
						v647 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v646);
						(((v647.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v650 = (((v589 as u64)) as *const u32).read_unaligned();
						v651 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v650);
						(((v651.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v654 = (((v589 as u64)) as *const u32).read_unaligned();
						v655 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v654);
						(((v655.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v658 = (((v589 as u64)) as *const u32).read_unaligned();
						v659 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v658);
						(((v659.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v662 = (((v589 as u64)) as *const u32).read_unaligned();
						v663 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v662);
						(((v663.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v666 = (((v589 as u64)) as *const u32).read_unaligned();
						v667 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v666);
						(((v667.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v670 = (((v589 as u64)) as *const u32).read_unaligned();
						v671 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v670);
						(((v671.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v674 = (((v589 as u64)) as *const u32).read_unaligned();
						v675 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v674);
						(((v675.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v678 = (((v589 as u64)) as *const u32).read_unaligned();
						v679 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v678);
						(((v679.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v682 = (((v589 as u64)) as *const u32).read_unaligned();
						v683 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v682);
						(((v683.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v686 = (((v589 as u64)) as *const u32).read_unaligned();
						v687 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v686);
						(((v687.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v690 = (((v589 as u64)) as *const u32).read_unaligned();
						v691 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v690);
						(((v691.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v694 = (((v589 as u64)) as *const u32).read_unaligned();
						v695 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v694);
						(((v695.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v698 = (((v589 as u64)) as *const u32).read_unaligned();
						v699 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v698);
						(((v699.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v702 = (((v589 as u64)) as *const u32).read_unaligned();
						v703 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v702);
						(((v703.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v706 = (((v589 as u64)) as *const u32).read_unaligned();
						v707 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v706);
						(((v707.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v710 = (((v589 as u64)) as *const u32).read_unaligned();
						v711 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v710);
						(((v711.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v714 = (((v589 as u64)) as *const u32).read_unaligned();
						v715 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v714);
						(((v715.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v718 = (((v589 as u64)) as *const u32).read_unaligned();
						v719 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v718);
						v720 = (((v589 as u64)) as *const u32).read_unaligned();
						v721 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v150, v106, v720);
						v723 = (((v721.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v150, v719, v723);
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
						v734 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v733);
						(((v734.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v737 = (((v732 as u64)) as *const u32).read_unaligned();
						v738 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v737);
						(((v738.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v741 = (((v732 as u64)) as *const u32).read_unaligned();
						v742 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v741);
						(((v742.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v745 = (((v732 as u64)) as *const u32).read_unaligned();
						v746 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v745);
						(((v746.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v749 = (((v732 as u64)) as *const u32).read_unaligned();
						v750 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v749);
						(((v750.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v753 = (((v732 as u64)) as *const u32).read_unaligned();
						v754 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v753);
						(((v754.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v757 = (((v732 as u64)) as *const u32).read_unaligned();
						v758 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v757);
						(((v758.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v761 = (((v732 as u64)) as *const u32).read_unaligned();
						v762 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v761);
						(((v762.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v765 = (((v732 as u64)) as *const u32).read_unaligned();
						v766 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v765);
						(((v766.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v769 = (((v732 as u64)) as *const u32).read_unaligned();
						v770 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v769);
						(((v770.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v773 = (((v732 as u64)) as *const u32).read_unaligned();
						v774 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v773);
						(((v774.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v777 = (((v732 as u64)) as *const u32).read_unaligned();
						v778 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v777);
						(((v778.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v781 = (((v732 as u64)) as *const u32).read_unaligned();
						v782 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v781);
						(((v782.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v785 = (((v732 as u64)) as *const u32).read_unaligned();
						v786 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v785);
						(((v786.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v789 = (((v732 as u64)) as *const u32).read_unaligned();
						v790 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v789);
						(((v790.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v793 = (((v732 as u64)) as *const u32).read_unaligned();
						v794 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v793);
						(((v794.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v797 = (((v732 as u64)) as *const u32).read_unaligned();
						v798 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v797);
						(((v798.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v801 = (((v732 as u64)) as *const u32).read_unaligned();
						v802 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v801);
						(((v802.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v805 = (((v732 as u64)) as *const u32).read_unaligned();
						v806 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v805);
						(((v806.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v809 = (((v732 as u64)) as *const u32).read_unaligned();
						v810 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v809);
						(((v810.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v813 = (((v732 as u64)) as *const u32).read_unaligned();
						v814 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v813);
						(((v814.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v817 = (((v732 as u64)) as *const u32).read_unaligned();
						v818 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v817);
						(((v818.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v821 = (((v732 as u64)) as *const u32).read_unaligned();
						v822 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v821);
						(((v822.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v825 = (((v732 as u64)) as *const u32).read_unaligned();
						v826 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v825);
						(((v826.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v829 = (((v732 as u64)) as *const u32).read_unaligned();
						v830 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v829);
						(((v830.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v833 = (((v732 as u64)) as *const u32).read_unaligned();
						v834 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v833);
						(((v834.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v837 = (((v732 as u64)) as *const u32).read_unaligned();
						v838 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v837);
						(((v838.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v841 = (((v732 as u64)) as *const u32).read_unaligned();
						v842 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v841);
						(((v842.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v845 = (((v732 as u64)) as *const u32).read_unaligned();
						v846 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v845);
						(((v846.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v849 = (((v732 as u64)) as *const u32).read_unaligned();
						v850 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v849);
						(((v850.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v853 = (((v732 as u64)) as *const u32).read_unaligned();
						v854 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v853);
						(((v854.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v857 = (((v732 as u64)) as *const u32).read_unaligned();
						v858 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v857);
						(((v858.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v861 = (((v732 as u64)) as *const u32).read_unaligned();
						v862 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v861);
						v863 = (((v732 as u64)) as *const u32).read_unaligned();
						v864 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v150, v106, v863);
						v866 = (((v864.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v150, v862, v866);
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
						v877 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v876);
						(((v877.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v880 = (((v875 as u64)) as *const u32).read_unaligned();
						v881 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v880);
						(((v881.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v884 = (((v875 as u64)) as *const u32).read_unaligned();
						v885 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v884);
						(((v885.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v888 = (((v875 as u64)) as *const u32).read_unaligned();
						v889 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v888);
						(((v889.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v892 = (((v875 as u64)) as *const u32).read_unaligned();
						v893 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v892);
						(((v893.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v896 = (((v875 as u64)) as *const u32).read_unaligned();
						v897 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v896);
						(((v897.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v900 = (((v875 as u64)) as *const u32).read_unaligned();
						v901 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v900);
						(((v901.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v904 = (((v875 as u64)) as *const u32).read_unaligned();
						v905 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v904);
						(((v905.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v908 = (((v875 as u64)) as *const u32).read_unaligned();
						v909 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v908);
						(((v909.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v912 = (((v875 as u64)) as *const u32).read_unaligned();
						v913 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v912);
						(((v913.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v916 = (((v875 as u64)) as *const u32).read_unaligned();
						v917 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v916);
						(((v917.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v920 = (((v875 as u64)) as *const u32).read_unaligned();
						v921 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v920);
						(((v921.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v924 = (((v875 as u64)) as *const u32).read_unaligned();
						v925 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v924);
						(((v925.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v928 = (((v875 as u64)) as *const u32).read_unaligned();
						v929 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v928);
						(((v929.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v932 = (((v875 as u64)) as *const u32).read_unaligned();
						v933 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v932);
						(((v933.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v936 = (((v875 as u64)) as *const u32).read_unaligned();
						v937 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v936);
						(((v937.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v940 = (((v875 as u64)) as *const u32).read_unaligned();
						v941 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v940);
						(((v941.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v944 = (((v875 as u64)) as *const u32).read_unaligned();
						v945 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v944);
						(((v945.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v948 = (((v875 as u64)) as *const u32).read_unaligned();
						v949 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v948);
						(((v949.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v952 = (((v875 as u64)) as *const u32).read_unaligned();
						v953 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v952);
						(((v953.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v956 = (((v875 as u64)) as *const u32).read_unaligned();
						v957 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v956);
						(((v957.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v960 = (((v875 as u64)) as *const u32).read_unaligned();
						v961 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v960);
						(((v961.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v964 = (((v875 as u64)) as *const u32).read_unaligned();
						v965 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v964);
						(((v965.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v968 = (((v875 as u64)) as *const u32).read_unaligned();
						v969 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v968);
						(((v969.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v972 = (((v875 as u64)) as *const u32).read_unaligned();
						v973 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v972);
						(((v973.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v976 = (((v875 as u64)) as *const u32).read_unaligned();
						v977 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v976);
						(((v977.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v980 = (((v875 as u64)) as *const u32).read_unaligned();
						v981 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v980);
						(((v981.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v984 = (((v875 as u64)) as *const u32).read_unaligned();
						v985 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v984);
						(((v985.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v988 = (((v875 as u64)) as *const u32).read_unaligned();
						v989 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v988);
						(((v989.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v992 = (((v875 as u64)) as *const u32).read_unaligned();
						v993 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v992);
						(((v993.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v996 = (((v875 as u64)) as *const u32).read_unaligned();
						v997 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v996);
						(((v997.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1000 = (((v875 as u64)) as *const u32).read_unaligned();
						v1001 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1000);
						(((v1001.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1004 = (((v875 as u64)) as *const u32).read_unaligned();
						v1005 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1004);
						v1006 = (((v875 as u64)) as *const u32).read_unaligned();
						v1007 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v150, v106, v1006);
						v1009 = (((v1007.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v150, v1005, v1009);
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
						v1020 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1019);
						(((v1020.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1023 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1024 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1023);
						(((v1024.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1027 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1028 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1027);
						(((v1028.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1031 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1032 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1031);
						(((v1032.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1035 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1036 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1035);
						(((v1036.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1039 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1040 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1039);
						(((v1040.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1043 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1044 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1043);
						(((v1044.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1047 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1048 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1047);
						(((v1048.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1051 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1052 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1051);
						(((v1052.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1055 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1056 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1055);
						(((v1056.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1059 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1060 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1059);
						(((v1060.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1063 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1064 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1063);
						(((v1064.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1067 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1068 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1067);
						(((v1068.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1071 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1072 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1071);
						(((v1072.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1075 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1076 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1075);
						(((v1076.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1079 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1080 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1079);
						(((v1080.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1083 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1084 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1083);
						(((v1084.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1087 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1088 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1087);
						(((v1088.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1091 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1092 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1091);
						(((v1092.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1095 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1096 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1095);
						(((v1096.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1099 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1100 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1099);
						(((v1100.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1103 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1104 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1103);
						(((v1104.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1107 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1108 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1107);
						(((v1108.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1111 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1112 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1111);
						(((v1112.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1115 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1116 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1115);
						(((v1116.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1119 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1120 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1119);
						(((v1120.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1123 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1124 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1123);
						(((v1124.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1127 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1128 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1127);
						(((v1128.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1131 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1132 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1131);
						(((v1132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1135 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1136 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1135);
						(((v1136.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1139 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1140 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1139);
						(((v1140.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1143 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1144 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1143);
						(((v1144.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1147 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1148 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1147);
						v1149 = (((v1018 as u64)) as *const u32).read_unaligned();
						v1150 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v150, v106, v1149);
						v1152 = (((v1150.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v150, v1148, v1152);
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
						v1163 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1162);
						(((v1163.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1166 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1167 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1166);
						(((v1167.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1170 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1171 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1170);
						(((v1171.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1174 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1175 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1174);
						(((v1175.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1178 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1179 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1178);
						(((v1179.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1182 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1183 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1182);
						(((v1183.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1186 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1187 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1186);
						(((v1187.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1190 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1191 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1190);
						(((v1191.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1194 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1195 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1194);
						(((v1195.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1198 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1199 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1198);
						(((v1199.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1202 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1203 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1202);
						(((v1203.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1206 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1207 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1206);
						(((v1207.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1210 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1211 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1210);
						(((v1211.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1214 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1215 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1214);
						(((v1215.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1218 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1219 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1218);
						(((v1219.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1222 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1223 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1222);
						(((v1223.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1226 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1227 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1226);
						(((v1227.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1230 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1231 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1230);
						(((v1231.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1234 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1235 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1234);
						(((v1235.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1238 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1239 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1238);
						(((v1239.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1242 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1243 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1242);
						(((v1243.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1246 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1247 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1246);
						(((v1247.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1250 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1251 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1250);
						(((v1251.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1254 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1255 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1254);
						(((v1255.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1258 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1259 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1258);
						(((v1259.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1262 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1263 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1262);
						(((v1263.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1266 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1267 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1266);
						(((v1267.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1270 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1271 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1270);
						(((v1271.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1274 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1275 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1274);
						(((v1275.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1278 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1279 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1278);
						(((v1279.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1282 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1283 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1282);
						(((v1283.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1286 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1287 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1286);
						(((v1287.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1290 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1291 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1290);
						v1292 = (((v1161 as u64)) as *const u32).read_unaligned();
						v1293 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v150, v106, v1292);
						v1295 = (((v1293.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v150, v1291, v1295);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1299 = (((v153 as u64)) as *const u32).read_unaligned();
				if ((((v1299.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
					v1304 = v115.wrapping_add(48u64);
					v1305 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1306 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1305);
					(((v1306.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v1309 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1310 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1309);
					(((v1310.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1313 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1314 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1313);
					(((v1314.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1317 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1318 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1317);
					(((v1318.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1321 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1322 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1321);
					(((v1322.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1325 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1326 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1325);
					(((v1326.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1329 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1330 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1329);
					(((v1330.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1333 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1334 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1333);
					(((v1334.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1337 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1338 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1337);
					(((v1338.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1341 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1342 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1341);
					(((v1342.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1345 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1346 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1345);
					(((v1346.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1349 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1350 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1349);
					(((v1350.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1353 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1354 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1353);
					(((v1354.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v1357 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1358 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1357);
					(((v1358.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v1361 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1362 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1361);
					(((v1362.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1365 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1366 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1365);
					(((v1366.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1369 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1370 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1369);
					(((v1370.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1373 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1374 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1373);
					(((v1374.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1377 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1378 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1377);
					(((v1378.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1381 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1382 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1381);
					(((v1382.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1385 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1386 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1385);
					(((v1386.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1389 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1390 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1389);
					(((v1390.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1393 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1394 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1393);
					(((v1394.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1397 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1398 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1397);
					(((v1398.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1401 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1402 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1401);
					(((v1402.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1405 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1406 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1405);
					(((v1406.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1409 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1410 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1409);
					(((v1410.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1413 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1414 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1413);
					(((v1414.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1417 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1418 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1417);
					(((v1418.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1421 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1422 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1421);
					(((v1422.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1425 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1426 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1425);
					(((v1426.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1429 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1430 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1429);
					(((v1430.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1433 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1434 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v150, v98, v1433);
					v1435 = (((v1304 as u64)) as *const u32).read_unaligned();
					v1436 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v150, v106, v1435);
					v1438 = (((v1436.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v150, v1434, v1438);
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

/// `chains_names_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70247ad9e0d36eca(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v26: R<1>;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v145: u64;
	let mut v147: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u64;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v162: u32;
	let mut v166: u64;
	let mut v174: u32;
	let mut v185: u32;
	let mut v177: u32;
	let mut v197: u32;
	let mut v230: u32;
	let mut v201: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: u32;
	let mut v231: u64;
	let mut v232: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v237: u64;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v246: u64;
	let mut v209: u32;
	let mut v213: u32;
	let mut v211: u32;
	let mut v222: u32;
	let mut v287: u32;
	let mut v214: u64;
	let mut v215: u64;
	let mut v218: R<2>;
	let mut v219: u64;
	let mut v220: u32;
	let mut v290: u32;
	let mut v291: u32;
	let mut v295: u64;
	let mut v297: u32;
	let mut v298: u32;
	let mut v300: u32;
	let mut v302: u32;
	let mut v308: u32;
	let mut v310: u32;
	let mut v312: u32;
	let mut v319: u32;
	let mut v324: u32;
	let mut v332: u32;
	v26 = k;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (fp as u64).wrapping_add(7936);
	v76 = (fp as u64).wrapping_add(41472);
	i9698089b3dd3cd53(cx, fp.wrapping_add(24576), v26, v75.wrapping_sub(v76));
	v79 = fla((fp as u64).wrapping_add(7936), 176);
	v80 = (l64(v79)[first(&v26) & 15] as u64);
	core::ptr::copy((v80 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v82 = iaa5f307f01ec3341(cx, fp.wrapping_add(24576), v26, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = id1ba8af78dbc54b1(cx, fp.wrapping_add(24576), v26, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v96 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v100 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v101 = (v100 != 0u32);
			if v101 {
				v108 = v101;
				break 'b5;
			} else {
				v105 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v106 = (v105 != 0u32);
				v108 = v106;
				break 'b5;
			}
		}
		if v108 {
			return ;
		} else {
			v113 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(16u32) as u32), a28);
			v118 = (((v97.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v26, v120);
			v122 = bic_r(v26, v121);
			v123 = any(&v122);
			if v123 {
				v126 = cne_r(v113, splat(0u32 as u32));
				v127 = and_r(v122, v126);
				v128 = orr_r(v121, v127);
				v129 = bic_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					'b15: {
						v134 = (((v90.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v135 = i69bb0c54529c180e(cx, fp.wrapping_add(24576), v129, v75, v134);
						v137 = (((v90.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v138 = i69bb0c54529c180e(cx, fp.wrapping_add(24576), v129, v75, v137);
						v140 = (((v90.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v141 = i69bb0c54529c180e(cx, fp.wrapping_add(24576), v129, v75, v140);
						v142 = (fp as u64).wrapping_add(20480);
						core::ptr::write_bytes((v142 as u64) as *mut u8, 0, 16);
						(((v142 as u64)) as *mut u64).write_unaligned(v141);
						v145 = (fp as u64).wrapping_add(20488);
						v147 = (((v141.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v145 as u64)) as *mut u32).write_unaligned(v147);
						if v130 {
							v151 = 0u32;
							'l14: loop {
								'b20: {
									v153 = (((v138.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
									v155 = v153.wrapping_sub(31u32).wrapping_add(v151);
									v156 = (fp as u64).wrapping_add(21760);
									v157 = (fp as u64).wrapping_add(27136);
									i1c48e47bb0dfd42e(cx, fp.wrapping_add(24576), v129, v138, v155, v156.wrapping_sub(v157));
									v160 = i9dca1f2c3efc2d4f(cx, fp.wrapping_add(24576), v129, splat64(v156 as u64));
									v161 = (l64(v160)[first(&v129) & 15] as u64);
									v162 = i7d569c552c034827(cx, fp.wrapping_add(24576), v129, v142, v156, v161);
									v166 = v135.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v151)) as u64)));
									if ((v162 == 4294967295u32)) {
										v174 = 0u32;
										break 'b20;
									} else {
										v174 = v162;
										break 'b20;
									}
								}
								(((v166 as u64)) as *mut u32).write_unaligned(v174);
								if v130 {
									v177 = v151.wrapping_add(1u32);
									if v130 {
										if ((v177 < 31u32)) {
											v151 = v177;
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
					'b22: {
						if v130 {
							v185 = 0u32;
							'l21: loop {
								'b33: {
									if ((v185 != 0u32)) {
										if ((v185 != 111u32)) {
											'b44: {
												if ((v185 < 111u32)) {
													v209 = v185.wrapping_sub(1u32);
													v213 = v209;
													break 'b44;
												} else {
													v211 = v185.wrapping_sub(2u32);
													v213 = v211;
													break 'b44;
												}
											}
											v214 = (fp as u64).wrapping_add(22016);
											v215 = (fp as u64).wrapping_add(27136);
											i1c48e47bb0dfd42e(cx, fp.wrapping_add(24576), v129, v138, v213, v214.wrapping_sub(v215));
											v218 = i9dca1f2c3efc2d4f(cx, fp.wrapping_add(24576), v129, splat64(v214 as u64));
											v219 = (l64(v218)[first(&v129) & 15] as u64);
											v220 = i7d569c552c034827(cx, fp.wrapping_add(24576), v129, v142, v214, v219);
											v197 = v220;
											break 'b33;
										} else {
											v197 = 4294967295u32;
											break 'b33;
										}
									} else {
										v197 = 4294967295u32;
										break 'b33;
									}
								}
								v201 = v135.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v185)) as u64)));
								v203 = splat(if ((v197 == 4294967295u32)) { u32::MAX } else { 0 });
								v204 = bic_r(v129, v203);
								v206 = (words1(bsl_r(v204, splat(v197 as u32), splat(0u32 as u32)))[first(&v129) & 15] as u32);
								(((v201 as u64)) as *mut u32).write_unaligned(v206);
								if v130 {
									v222 = v185.wrapping_add(1u32);
									if v130 {
										if ((v222 < 156u32)) {
											v185 = v222;
											continue 'l21;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					}
					'b35: {
						if v130 {
							v230 = 0u32;
							'l34: loop {
								'b47: {
									v231 = v138.wrapping_add(332u64);
									v232 = (((v231 as u64)) as *const u32).read_unaligned();
									v235 = v232.wrapping_sub(31u32).wrapping_sub(99u32).wrapping_add(v230);
									v236 = (fp as u64).wrapping_add(21760);
									v237 = (fp as u64).wrapping_add(27136);
									i1c48e47bb0dfd42e(cx, fp.wrapping_add(24576), v129, v138, v235, v236.wrapping_sub(v237));
									v240 = i9dca1f2c3efc2d4f(cx, fp.wrapping_add(24576), v129, splat64(v236 as u64));
									v241 = (l64(v240)[first(&v129) & 15] as u64);
									v242 = i7d569c552c034827(cx, fp.wrapping_add(24576), v129, v142, v236, v241);
									v244 = 1200u32.wrapping_add(16u32.wrapping_mul(v230));
									v246 = v135.wrapping_add(((v244 as u64)));
									if ((v242 == 4294967295u32)) {
										v287 = 0u32;
										break 'b47;
									} else {
										v287 = v242;
										break 'b47;
									}
								}
								'b53: {
									(((v246 as u64)) as *mut u32).write_unaligned(v287);
									if v130 {
										v290 = 0u32;
										'l52: loop {
											v291 = v244.wrapping_add(4u32);
											v295 = v135.wrapping_add(((v291.wrapping_add(4u32.wrapping_mul(v290)) as u64)));
											v297 = (((v138.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
											v298 = (((v231 as u64)) as *const u32).read_unaligned();
											v300 = 336u32.wrapping_add(4u32.wrapping_mul(v297));
											v302 = v300.wrapping_add(4u32.wrapping_mul(v298));
											v308 = (((v138.wrapping_add(((v300.wrapping_add(4u32.wrapping_mul(v298.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v310 = v302.wrapping_add(v308).wrapping_add(3u32);
											v312 = (v310 & ((!3u32)));
											v319 = (((v138.wrapping_add(((v312.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v230).wrapping_add(v290))) as u64))) as u64)) as *const u32).read_unaligned();
											(((v295 as u64)) as *mut u32).write_unaligned(v319);
											if v130 {
												v324 = v290.wrapping_add(1u32);
												if v130 {
													if ((v324 < 3u32)) {
														v290 = v324;
														continue 'l52;
													} else {
														break 'b53;
													}
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										}
									} else {
										break 'b53;
									}
								}
								if v130 {
									v332 = v230.wrapping_add(1u32);
									if v130 {
										if ((v332 < 99u32)) {
											v230 = v332;
											continue 'l34;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
						} else {
							break 'b35;
						}
					}
					(((v135.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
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

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i702e968d33d085ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i7133b8dc8b2b8d1f(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i69bb0c54529c180e(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i69bb0c54529c180e(cx, fp.wrapping_add(26112), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = v24;
			break 'b3;
		}
	}
	return v36;
}

/// `pl_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7076aa33b4836ff5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	v2 = k;
	v23 = add_r(a1, splat(0u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v23, 1, v2, splat64(0u64 as u64));
	v27 = add_r(a1, splat(8u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v27, 1, v2, splat64(0u64 as u64));
	v31 = add_r(a1, splat(408u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v31, 1, v2, splat64(0u64 as u64));
	v35 = add_r(a1, splat(16u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v35, 1, v2, splat(0u32 as u32));
	v39 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v39, 1, v2, splat(0u32 as u32));
	v43 = add_r(a1, splat(416u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v2, splat(0u32 as u32));
	v47 = add_r(a1, splat(420u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v47, 1, v2, splat(0u32 as u32));
	v52 = 0u32;
	'l1: loop {
		v54 = add_r(add_r(a1, splat(24u32 as u32)), splat(v52 as u32));
		v56 = add64(splat64(a0 as u64), cat_w(v54, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v54); stj_u8(v2, splat(((v52 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v60 = add_r(add_r(a1, splat(88u32 as u32)), splat(v52 as u32));
		{ let i = words1(v60); stj_u8(v2, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v64 = add_r(a1, splat(152u32 as u32));
		v65 = 4u32.wrapping_mul(v52);
		v66 = add_r(v64, splat(v65 as u32));
		{ let i = words1(v66); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = add_r(add_r(a1, splat(424u32 as u32)), splat(v65 as u32));
		{ let i = words1(v71); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v76 = add_r(add_r(a1, splat(680u32 as u32)), splat(v65 as u32));
		{ let i = words1(v76); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v80 = add_r(a1, splat(936u32 as u32));
		v81 = 8u32.wrapping_mul(v52);
		v82 = add_r(v80, splat(v81 as u32));
		{ let i = words1(v82); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v87 = add_r(add_r(a1, splat(1448u32 as u32)), splat(v65 as u32));
		{ let i = words1(v87); stj_u32(v2, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v91 = any(&v2);
		if v91 {
			v93 = v52.wrapping_add(1u32);
			if v91 {
				if ((v93 < 64u32)) {
					v52 = v93;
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

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70d2b6166081f5fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = i69bb0c54529c180e(cx, fp.wrapping_add(9216), v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i69bb0c54529c180e(cx, fp.wrapping_add(15872), v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = i69bb0c54529c180e(cx, fp.wrapping_add(9216), v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `wv_hole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70de3a4529b147e5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v36: u32;
	let mut v39: u32;
	v1 = k;
	v9 = add64(a0, splat64(324u64 as u64));
	v10 = lda_u32(v9, v1);
	v11 = lda_u32(v9, v1);
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v11, a1), splat(0u32 as u32))));
	(v17, v18) = (v1, 0u32);
	'l1: loop {
		v19 = any(&v17);
		if v19 {
			v22 = clt_r(splat(v18 as u32), v10);
			v23 = and_r(v17, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = add64(a0, cat_w(add_r(v15, splat(4u32.wrapping_mul(v18) as u32)), R([vdupq_n_u32(0); 1])));
					if ((v18 == 0u32)) {
						v36 = 4294967295u32;
						break 'b8;
					} else {
						v36 = 0u32;
						break 'b8;
					}
				}
				sta_u32(v30, v23, splat(v36 as u32));
				if v24 {
					v39 = v18.wrapping_add(1u32);
					(v17, v18) = (v23, v39);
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

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7133b8dc8b2b8d1f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool, a4: u64) {
	let mut v5: R<1>;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v64: u32;
	let mut v87: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v113: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v136: u32;
	let mut v139: u32;
	v5 = k;
	v29 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v32 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v33 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v32);
	v34 = v33.wrapping_add(432u64);
	if a3 {
		'b7: {
			v37 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v38 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v37);
			v39 = v38.wrapping_add(344u64);
			v40 = (((a2 as u64)) as *const u32).read_unaligned();
			v42 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v64 = v42;
				break 'b7;
			} else {
				v64 = v44;
				break 'b7;
			}
		}
		v65 = (fp as u64).wrapping_add(19968);
		v66 = a4.wrapping_add(v65);
		v67 = v66.wrapping_add(0u64);
		v68 = v29.wrapping_add(0u64);
		core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
		(((v66.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v66.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v34);
		(((v66.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v39);
		(((v66.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
		(((v66.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v66.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v40);
		(((v66.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v64);
		return ;
	} else {
		'b8: {
			v47 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (((v47 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(13316);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (fp as u64).wrapping_add(13320);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (((v47 as u64)) as *const u32).read_unaligned();
			v55 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v54);
			v56 = (((v47 as u64)) as *const u32).read_unaligned();
			v57 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v5, a0, v56);
			v59 = (((v57.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v59 == 810440018u32)) {
				v87 = 344u32;
				break 'b8;
			} else {
				v87 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v89 = v55.wrapping_add(((v87 as u64)));
			v90 = (((v47 as u64)) as *const u32).read_unaligned();
			v91 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v91)) {
				(v94, v95, v96) = (v90, 0u32, 0u32);
				'l11: loop {
					v97 = (fp as u64).wrapping_add(14592);
					v98 = (fp as u64).wrapping_add(35840);
					i89cc533816c5fea5(cx, fp.wrapping_add(27136), v5, a0, v94, v97.wrapping_sub(v98));
					v102 = (((v97.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v104 = (((v97.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v106 = (((v97.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v107 = v104.wrapping_sub(v102);
					v108 = i5b7e25f3344996a1(cx, fp.wrapping_add(27136), v5, v97);
					v110 = v95.wrapping_add(v107.wrapping_add(v108));
					v111 = any(&v5);
					if v111 {
						v136 = v96.wrapping_add(1u32);
						if v111 {
							v139 = (((v50 as u64)) as *const u32).read_unaligned();
							if ((v136 < v139)) {
								(v94, v95, v96) = (v106, v110, v136);
								continue 'l11;
							} else {
								v113 = v110;
								break 'b12;
							}
						} else {
							v113 = v110;
							break 'b12;
						}
					} else {
						v113 = v110;
						break 'b12;
					}
				}
			} else {
				v113 = 0u32;
				break 'b12;
			}
		}
		v114 = (fp as u64).wrapping_add(19968);
		v115 = a4.wrapping_add(v114);
		v116 = v115.wrapping_add(0u64);
		v117 = v29.wrapping_add(0u64);
		core::ptr::copy((v117 as u64) as *const u8, (v116 as u64) as *mut u8, 176);
		(((v115.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v115.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v34);
		(((v115.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v89);
		(((v115.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v49);
		(((v115.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v51);
		(((v115.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v53);
		(((v115.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v113);
		return ;
	}
}

/// `plan_lines_list_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71dbfc527d46c4ac(cx: Cx) {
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
	i5605c83aa960d822(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

